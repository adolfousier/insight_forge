use reqwest::header::{HeaderMap, HeaderValue, AUTHORIZATION, CONTENT_TYPE};
use serde_json::json;
use log::{error, debug};
use chrono::Utc;
use base64::engine::general_purpose::STANDARD;
use base64::Engine;
use crate::utils::environment_settings::EnvironmentSettings;

pub async fn track_interaction(
    request_id: &str,
    user_id: Option<&str>,
    session_id: Option<&str>,
    input: &str,
    output: &str,
    raw_response: Option<&str>,
    processing_time_ms: u128,
    is_error: bool,
    model_name: Option<&str>,
    tokens_used: Option<u32>,
    trace_name: Option<&str>,  // New parameter for configurable trace name
) -> Result<(), Box<dyn std::error::Error>> {
    let environment_settings = EnvironmentSettings::new();
    let client = reqwest::Client::new();
    let mut headers = HeaderMap::new();
    
    let auth_string = format!(
        "{}:{}", 
        environment_settings.langfuse_public_key,
        environment_settings.langfuse_secret_key
    );
    let auth_header = format!("Basic {}", STANDARD.encode(auth_string));
    
    headers.insert(
        AUTHORIZATION,
        HeaderValue::from_str(&auth_header)?,
    );
    headers.insert(CONTENT_TYPE, HeaderValue::from_static("application/json"));

    let now = Utc::now();
    let event_id = format!("{}-event", request_id);
    
    // Use the provided trace name or fall back to the default
    let trace_name = trace_name.unwrap_or("neura_rda_user_interaction");

    let metadata: serde_json::Value = json!({
        "processing_time_ms": processing_time_ms,
        "status": if is_error { "error" } else { "success" },
        "model": model_name.unwrap_or("unknown"),
        "tokens": tokens_used,
        "raw_response": raw_response,
        "timestamp_utc": now.to_rfc3339(),
    });    

    let batch_payload = json!({
        "batch": [{
            "id": event_id,
            "timestamp": now.to_rfc3339(),
            "type": "trace-create",
            "body": {
                "id": request_id,
                "timestamp": now.to_rfc3339(),
                "name": trace_name,  // Using the configurable trace name
                "userId": user_id.unwrap_or_default(),
                "sessionId": session_id.unwrap_or_default(),
                "input": input,
                "output": output,
                "metadata": metadata,
                "observations": [
                    {
                        "type": "generation",
                        "id": format!("{}-generation", request_id),
                        "startTime": now.checked_sub_signed(chrono::Duration::milliseconds(processing_time_ms as i64))
                            .unwrap_or(now)
                            .to_rfc3339(),
                        "endTime": now.to_rfc3339(),
                        "model": model_name.unwrap_or("unknown"),
                        "input": input,
                        "output": output,
                        "metadata": {
                            "request_id": request_id,
                            "latency_ms": processing_time_ms,
                            "tokens": tokens_used,
                            "raw_response": raw_response
                        }
                    }
                ]
            }
        }]
    });

    let langfuse_url = format!(
        "{}/api/public/ingestion", 
        environment_settings.langfuse_base_url.trim_end_matches('/')
    );
    debug!("Langfuse URL: {}", langfuse_url);
    debug!("Sending trace payload: {}", serde_json::to_string_pretty(&batch_payload)?);
    
    let response = client
        .post(&langfuse_url)
        .headers(headers)
        .json(&batch_payload)
        .send()
        .await?;

    match response.status() {
        status if status.is_success() => {
            debug!("Successfully sent trace to Langfuse for request_id: {}", request_id);
            Ok(())
        },
        status if status.as_u16() == 207 => {
            let error_text = response.text().await?;
            error!("Langfuse partial success with errors: {}", error_text);
            Err(format!("Langfuse partial success with errors: {}", error_text).into())
        },
        _ => {
            let error_text = response.text().await?;
            error!("Langfuse API error: {}", error_text);
            Err(format!("Langfuse API error: {}", error_text).into())
        }
    }
}