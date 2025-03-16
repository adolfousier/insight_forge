use actix_web::{web, HttpResponse, Error, HttpRequest, http::header};
use futures::stream::{self, Stream};
use std::time::Duration;
use tokio::time::sleep;
use tokio::fs::File;
use tokio::io::{AsyncBufReadExt, BufReader, AsyncSeekExt};
use std::io::SeekFrom;
use serde::{Serialize, Deserialize};
use log::{error, info};
use std::path::Path;
use std::pin::Pin;
use futures::StreamExt;

// Define a structure for log entries
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct LogEntry {
    timestamp: String,
    level: String,
    message: String,
    request_id: Option<String>,
}

// Create a type alias for our stream
type MessageStream = Pin<Box<dyn Stream<Item = Result<web::Bytes, Error>> + Send>>;

// Query parameters for filtering logs
#[derive(Deserialize)]
pub struct StreamQuery {
    request_id: Option<String>,
}

// Stream endpoint handler for file-based logs
pub async fn stream_logs(_req: HttpRequest, query: web::Query<StreamQuery>) -> Result<HttpResponse, Error> {
    let request_id_filter = query.request_id.clone();
    
    // Define the log file path - this should match your log4rs configuration
    let log_path = Path::new("server/data/logs").join("app.log");
    
    // Create a stream that will provide the data
    let stream = stream::unfold(
        (0u64, true, request_id_filter, log_path),
        move |(mut last_position, first_read, request_id_filter, log_path)| async move {
            let mut messages = Vec::new();
            let log_path_str = log_path.to_string_lossy().to_string();
            
            // If this is the first iteration, send an initial message
            if first_read {
                // Send initial message
                messages.push(format!("data: {{\"timestamp\":\"{}\",\"level\":\"INFO\",\"message\":\"Log streaming started. Watching {}\",\"request_id\":null}}\n\n", 
                    chrono::Utc::now().to_rfc3339(),
                    log_path_str
                ));
            }
            
            // Wait for the log file to exist
            if !log_path.exists() {
                info!("Waiting for log file to be created at {}", log_path_str);
                
                // Send a waiting message
                messages.push(format!("data: {{\"timestamp\":\"{}\",\"level\":\"INFO\",\"message\":\"Waiting for log file to be created...\",\"request_id\":null}}\n\n", 
                    chrono::Utc::now().to_rfc3339()
                ));
                
                // Send a heartbeat
                messages.push(":\n\n".to_string());
                
                // Wait before checking again
                sleep(Duration::from_secs(2)).await;
                
                return Some((messages, (last_position, first_read, request_id_filter, log_path)));
            }
            
            // Try to open and read the file
            match File::open(&log_path).await {
                Ok(file) => {
                    // Get file metadata first
                    match file.metadata().await {
                        Ok(metadata) => {
                            let file_size = metadata.len();
                            
                            // If this is the first read and the file is large, start from the end
                            if first_read && file_size > 10240 { // 10KB
                                last_position = file_size;
                                
                                // Send a message about skipping existing content
                                messages.push(format!("data: {{\"timestamp\":\"{}\",\"level\":\"INFO\",\"message\":\"Skipping existing log content ({}KB). Streaming new logs only.\",\"request_id\":null}}\n\n", 
                                    chrono::Utc::now().to_rfc3339(),
                                    file_size / 1024
                                ));
                            }
                            
                            // If the file has been truncated, reset position
                            if file_size < last_position {
                                last_position = 0;
                            }
                            
                            // Create a buffered reader
                            let mut reader = BufReader::new(file);
                            
                            // Seek to the last position
                            if last_position > 0 {
                                if let Err(e) = reader.seek(SeekFrom::Start(last_position)).await {
                                    messages.push(format!("data: {{\"timestamp\":\"{}\",\"level\":\"ERROR\",\"message\":\"Failed to seek in file: {}\",\"request_id\":null}}\n\n", 
                                        chrono::Utc::now().to_rfc3339(),
                                        e
                                    ));
                                }
                            }
                            
                            // Read new lines
                            let mut line = String::new();
                            while let Ok(bytes_read) = reader.read_line(&mut line).await {
                                if bytes_read == 0 {
                                    break; // End of file
                                }
                                
                                // Process the line
                                if !line.trim().is_empty() {
                                    // Parse the log line
                                    let log_entry = parse_log_line(&line);
                                    
                                    // Filter by request_id if specified
                                    let should_send = if let Some(ref filter) = request_id_filter.as_ref() {
                                        if let Some(ref id) = log_entry.request_id {
                                            id == *filter
                                        } else {
                                            false
                                        }
                                    } else {
                                        true
                                    };
                                    
                                    if should_send {
                                        // Serialize and send the log entry
                                        if let Ok(json) = serde_json::to_string(&log_entry) {
                                            messages.push(format!("data: {}\n\n", json));
                                        } else {
                                            messages.push("data: {\"error\":\"Failed to serialize log entry\"}\n\n".to_string());
                                        }
                                    }
                                }
                                
                                line.clear();
                            }
                            
                            // Update the last position using the stream position
                            match reader.stream_position().await {
                                Ok(position) => {
                                    last_position = position;
                                },
                                Err(e) => {
                                    messages.push(format!("data: {{\"timestamp\":\"{}\",\"level\":\"ERROR\",\"message\":\"Failed to get stream position: {}\",\"request_id\":null}}\n\n", 
                                        chrono::Utc::now().to_rfc3339(),
                                        e
                                    ));
                                }
                            }
                        },
                        Err(e) => {
                            let error_message = format!("Failed to get file metadata: {}", e);
                            error!("{}", error_message);
                            messages.push(format!("data: {{\"timestamp\":\"{}\",\"level\":\"ERROR\",\"message\":\"{}\",\"request_id\":null}}\n\n", 
                                chrono::Utc::now().to_rfc3339(),
                                error_message
                            ));
                        }
                    }
                    
                    // Always send a heartbeat to keep the connection alive
                    messages.push(":\n\n".to_string());
                    
                    // Wait before checking for new content
                    sleep(Duration::from_millis(500)).await;
                    
                    // Continue the stream with updated state
                    Some((messages, (last_position, false, request_id_filter, log_path)))
                },
                Err(e) => {
                    let error_message = format!("Failed to open log file: {}", e);
                    error!("{}", error_message);
                    messages.push(format!("data: {{\"timestamp\":\"{}\",\"level\":\"ERROR\",\"message\":\"{}\",\"request_id\":null}}\n\n", 
                        chrono::Utc::now().to_rfc3339(),
                        error_message
                    ));
                    
                    // Always send a heartbeat to keep the connection alive
                    messages.push(":\n\n".to_string());
                    
                    // Wait before checking for new content
                    sleep(Duration::from_millis(500)).await;
                    
                    // We always continue the stream, even after errors
                    Some((messages, (last_position, first_read, request_id_filter, log_path)))
                }
            }
        }
    )
    .flat_map(|messages| {
        stream::iter(messages.into_iter().map(|msg| Ok(web::Bytes::from(msg)) as Result<web::Bytes, Error>))
    });
    
    // Box the stream
    let boxed_stream: MessageStream = Box::pin(stream);
    
    // Return the response with the stream
    Ok(HttpResponse::Ok()
        .insert_header((header::CONTENT_TYPE, "text/event-stream"))
        .insert_header((header::CACHE_CONTROL, "no-cache"))
        .insert_header((header::CONNECTION, "keep-alive"))
        .streaming(boxed_stream))
}

// Helper function to parse a log line into a LogEntry
fn parse_log_line(line: &str) -> LogEntry {
    // Default values
    let mut timestamp = chrono::Utc::now().to_rfc3339();
    let mut level = "INFO".to_string();
    let mut message = line.trim().to_string();
    let mut request_id = None;
    
    // Try to parse the log line format: "{d} - {l} - {t} - {m}{n}"
    // Example: "2023-05-01T12:34:56Z - INFO - thread_name - Log message"
    let parts: Vec<&str> = line.splitn(4, " - ").collect();
    
    if parts.len() >= 4 {
        // Parse timestamp
        timestamp = parts[0].trim().to_string();
        
        // Parse level
        level = parts[1].trim().to_string();
        
        // Parse message
        message = parts[3].trim().to_string();
        
        // Try to extract request_id from the message if it contains one
        if let Some(id_start) = message.find("neura-insight-forge-") {
            if let Some(id_end) = message[id_start..].find(" ") {
                request_id = Some(message[id_start..(id_start + id_end)].to_string());
            } else {
                // If no space after the ID (it's at the end of the message)
                request_id = Some(message[id_start..].to_string());
            }
        }
    }
    
    LogEntry {
        timestamp,
        level,
        message,
        request_id,
    }
}