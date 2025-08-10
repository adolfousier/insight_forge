// handlers/vision_client.rs

use anyhow::{Context, Result};
use log::{info, error};
use reqwest;
use serde_json::{json, Value};
use std::time::Instant;
use crate::utils::environment_settings::EnvironmentSettings;
use crate::utils::thinking_tag_remover::remove_thinking_tags;
use crate::utils::vision_stats::VisionStats;

pub struct VisionClient {
    client: reqwest::Client,
    settings: EnvironmentSettings,
    pub stats: VisionStats,
}

impl VisionClient {
    pub fn new(settings: EnvironmentSettings) -> Self {
        let client = reqwest::Client::new();
        Self { 
            client, 
            settings,
            stats: VisionStats::new(),
        }
    }
    
    pub async fn send_image_to_vision_api(&mut self, image_base64: String, page_num: usize) -> Result<String> {
        let page_start = Instant::now();
        info!("🔄 Sending page {} to vision API", page_num);
        
        let prompt = self.settings.vision_prompt.clone();
        
        let mut payload = json!({
            "model": self.settings.neura_router_api_model,
            "messages": [
                {
                    "role": "user",
                    "content": [
                        {
                            "type": "text",
                            "text": prompt
                        },
                        {
                            "type": "image_url",
                            "image_url": {
                                "url": format!("data:image/jpeg;base64,{}", image_base64)
                            }
                        }
                    ]
                }
            ],
            "max_tokens": 4000,
            "temperature": 0.1
        });
        
        if self.settings.neura_router_stream_enabled {
            payload["stream"] = json!(true);
        }
        
        let response = self.client
            .post(&self.settings.neura_router_api_url)
            .header("Content-Type", "application/json")
            .header("Authorization", format!("Bearer {}", self.settings.api_key))
            .json(&payload)
            .send()
            .await
            .context("Failed to send request to vision API")?;
        
        if !response.status().is_success() {
            let status = response.status();
            let error_text = response.text().await.unwrap_or_else(|_| "Unknown error".to_string());
            error!("Vision API request failed with status {}: {}", status, error_text);
            return Err(anyhow::anyhow!("Vision API request failed: {} - {}", status, error_text));
        }
        
        let response_text = response.text().await
            .context("Failed to read response from vision API")?;
        
        info!("Stream response received for page {}", page_num);
        
        let result = if self.settings.neura_router_stream_enabled {
            self.process_streaming_response(response_text, page_num)
        } else {
            self.process_vision_response(response_text, page_num)
        };
        
        let page_duration = page_start.elapsed();
        
        match &result {
            Ok(content) => {
                self.stats.record_page_result(page_num, page_duration, content);
            }
            Err(e) => {
                let error_msg = format!("API Error: {}", e);
                self.stats.record_page_result(page_num, page_duration, &error_msg);
            }
        }
        
        result
    }
    
    fn process_vision_response(&self, response: String, page_num: usize) -> Result<String> {
        let json_response: Value = serde_json::from_str(&response)
            .context("Failed to parse vision API response as JSON")?;
        
        let content = json_response
            .get("choices")
            .and_then(|choices| choices.get(0))
            .and_then(|choice| choice.get("message"))
            .and_then(|message| message.get("content"))
            .and_then(|content| content.as_str())
            .context("Failed to extract content from vision API response")?;
        
        let cleaned_content = remove_thinking_tags(content);
        let preview = cleaned_content.chars().take(200).collect::<String>();
        info!("Page {} content after cleaning: {}", page_num, preview);
        info!("Successfully processed page {} ({} characters, {} after cleaning)", page_num, content.len(), cleaned_content.len());
        Ok(cleaned_content)
    }
    
    fn process_streaming_response(&self, response: String, page_num: usize) -> Result<String> {
        let mut content = String::new();
        
        for line in response.lines() {
            if line.starts_with("data: ") {
                let data = &line[6..]; // Remove "data: " prefix
                
                if data == "[DONE]" {
                    break;
                }
                
                if let Ok(json_chunk) = serde_json::from_str::<Value>(data) {
                    if let Some(delta_content) = json_chunk
                        .get("choices")
                        .and_then(|choices| choices.get(0))
                        .and_then(|choice| choice.get("delta"))
                        .and_then(|delta| delta.get("content"))
                        .and_then(|content| content.as_str()) {
                        content.push_str(delta_content);
                    }
                }
            }
        }
        
        if content.is_empty() {
            error!("No content extracted from streaming response for page {}", page_num);
            return Err(anyhow::anyhow!("No content found in streaming response"));
        }
        
        let cleaned_content = remove_thinking_tags(&content);
        let preview = cleaned_content.chars().take(200).collect::<String>();
        info!("Page {} streaming content after cleaning: {}", page_num, preview);
        info!("Successfully processed streaming page {} ({} characters, {} after cleaning)", page_num, content.len(), cleaned_content.len());
        Ok(cleaned_content)
    }
    
    pub fn combine_vision_results(&self, results: Vec<String>) -> String {
        let mut combined = String::new();
        
        for (i, result) in results.iter().enumerate() {
            let page_num = i + 1;
            
            combined.push_str(&format!("# Page {}\n\n", page_num));
            combined.push_str(result.trim());
            combined.push_str("\n\n---\n\n");
        }
        
        // Remove the last separator
        if combined.ends_with("\n\n---\n\n") {
            combined.truncate(combined.len() - 7);
        }
        
        combined
    }
    
    pub fn get_stats(&self) -> &VisionStats {
        &self.stats
    }
    
    pub fn get_stats_mut(&mut self) -> &mut VisionStats {
        &mut self.stats
    }
}