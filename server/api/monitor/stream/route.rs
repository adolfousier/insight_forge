use actix_web::{web, HttpResponse, Responder, Error, HttpRequest, http::header};
use futures::{Stream, StreamExt};
use std::pin::Pin;
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::{mpsc, Mutex};
use tokio::time::interval;
use once_cell::sync::Lazy;
use std::collections::VecDeque;
use serde::{Serialize, Deserialize};

// Define a global log buffer to store recent log messages
static LOG_BUFFER: Lazy<Arc<Mutex<VecDeque<LogEntry>>>> = Lazy::new(|| {
    Arc::new(Mutex::new(VecDeque::with_capacity(1000))) // Store up to 1000 log entries
});

// Define a structure for log entries
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct LogEntry {
    timestamp: String,
    level: String,
    message: String,
    request_id: Option<String>,
}

// Function to add a log entry to the buffer
pub async fn add_log_entry(level: &str, message: &str, request_id: Option<&str>) {
    let timestamp = chrono::Utc::now().to_rfc3339();
    let entry = LogEntry {
        timestamp,
        level: level.to_string(),
        message: message.to_string(),
        request_id: request_id.map(|s| s.to_string()),
    };
    
    let mut buffer = LOG_BUFFER.lock().await;
    buffer.push_back(entry);
    
    // If buffer exceeds capacity, remove oldest entries
    while buffer.len() > 1000 {
        buffer.pop_front();
    }
}

// Stream endpoint handler
pub async fn stream_logs(req: HttpRequest, query: web::Query<StreamQuery>) -> Result<HttpResponse, Error> {
    // Create a channel for sending log entries
    let (tx, rx) = mpsc::channel(100);
    let rx_stream = tokio_stream::wrappers::ReceiverStream::new(rx);
    
    // Clone the request_id filter if provided
    let request_id_filter = query.request_id.clone();
    
    // Spawn a task to send log entries to the client
    tokio::spawn(async move {
        let mut interval = interval(Duration::from_seconds(1));
        let log_buffer = LOG_BUFFER.clone();
        
        // Keep track of the last index we sent
        let mut last_sent_index = 0;
        
        loop {
            interval.tick().await;
            
            // Get the current buffer
            let buffer = log_buffer.lock().await;
            
            // Filter logs by request_id if specified
            let filtered_logs: Vec<LogEntry> = buffer
                .iter()
                .skip(last_sent_index)
                .filter(|entry| {
                    if let Some(ref filter) = request_id_filter {
                        if let Some(ref id) = entry.request_id {
                            return id == filter;
                        }
                        return false;
                    }
                    true
                })
                .cloned()
                .collect();
            
            // Update the last sent index
            last_sent_index = buffer.len();
            
            // Send each log entry
            for entry in filtered_logs {
                let json = serde_json::to_string(&entry).unwrap_or_else(|_| String::from("{\"error\":\"Failed to serialize log entry\"}"));
                let message = format!("data: {}\n\n", json);
                
                if tx.send(Ok::<_, Error>(web::Bytes::from(message))).await.is_err() {
                    // Client disconnected
                    return;
                }
            }
            
            // Send a heartbeat to keep the connection alive
            if tx.send(Ok::<_, Error>(web::Bytes::from(":\n\n"))).await.is_err() {
                // Client disconnected
                return;
            }
        }
    });
    
    // Return the response with the stream
    Ok(HttpResponse::Ok()
        .insert_header((header::CONTENT_TYPE, "text/event-stream"))
        .insert_header((header::CACHE_CONTROL, "no-cache"))
        .insert_header((header::CONNECTION, "keep-alive"))
        .streaming(rx_stream))
}

// Query parameters for filtering logs
#[derive(Deserialize)]
pub struct StreamQuery {
    request_id: Option<String>,
}

// Function to replace println! calls with our logging function
// This can be used to modify existing code to use our logging system
pub fn log_info(message: &str, request_id: Option<&str>) {
    println!("{}", message); // Still print to console
    tokio::spawn(add_log_entry("INFO", message, request_id));
}

pub fn log_error(message: &str, request_id: Option<&str>) {
    println!("{}", message); // Still print to console
    tokio::spawn(add_log_entry("ERROR", message, request_id));
}