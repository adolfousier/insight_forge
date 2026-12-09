// handlers/vision_client.rs

use crate::utils::environment_settings::EnvironmentSettings;
use crate::utils::thinking_tag_remover::remove_thinking_tags;
use crate::utils::vision_cache::{
    cleanup_expired_vision_cache, get_cached_vision_result, store_vision_result,
};
use crate::utils::vision_stats::VisionStats;
use anyhow::{Context, Result};
use log::{error, info, warn};
use reqwest;
use serde_json::{Value, json};
use std::time::{Duration, Instant};

const REQUEST_TIMEOUT_SECS: u64 = 300;

pub struct VisionClient {
    client: reqwest::Client,
    settings: EnvironmentSettings,
    pub stats: VisionStats,
    current_document: Option<String>,
}

impl VisionClient {
    pub fn new(settings: EnvironmentSettings) -> Self {
        let client = reqwest::Client::builder()
            .timeout(Duration::from_secs(REQUEST_TIMEOUT_SECS))
            .build()
            .unwrap_or_else(|_| reqwest::Client::new());
        // Cleanup expired cache on startup
        if let Err(e) = cleanup_expired_vision_cache(settings.vision_pdf_to_img_ttl) {
            error!("Failed to cleanup expired vision cache: {}", e);
        }
        Self {
            client,
            settings,
            stats: VisionStats::new(),
            current_document: None,
        }
    }

    pub fn set_current_document(&mut self, document_name: String) {
        self.current_document = Some(document_name);
    }

    pub async fn send_image_to_vision_api(
        &mut self,
        image_base64: String,
        page_num: usize,
        total_pages: usize,
        instruction: Option<&str>,
    ) -> Result<String> {
        let page_start = Instant::now();
        info!(
            "Sending page {}/{} to OpenAI-compatible API for vision",
            page_num, total_pages
        );

        // Check cache first if we have a current document
        if let Some(ref document_name) = self.current_document {
            if let Some(cached_result) = get_cached_vision_result(
                document_name,
                page_num,
                self.settings.vision_pdf_to_img_ttl,
            ) {
                let page_duration = page_start.elapsed();
                self.stats
                    .record_page_result(page_num, page_duration, &cached_result);
                return Ok(cached_result);
            }
        }

        // Get document name for page marker (trim trailing dots)
        let document_name = self
            .current_document
            .as_deref()
            .unwrap_or("Document")
            .trim_end_matches('.');

        // Try primary model with retries
        let mut last_error = None;
        for attempt in 1..=3 {
            match self
                .try_vision_api_with_model(
                    &image_base64,
                    page_num,
                    &self.settings.openai_compatible_model,
                    attempt,
                    instruction,
                )
                .await
            {
                Ok(result) => {
                    // Append page marker to result
                    let result_with_marker = format!(
                        "{}\n\n--PAGE {}/{} - {}--",
                        result,
                        page_num,
                        total_pages,
                        document_name.to_uppercase()
                    );

                    // Store result in cache
                    if let Some(ref doc_name) = self.current_document {
                        if let Err(e) = store_vision_result(doc_name, page_num, &result_with_marker)
                        {
                            error!("Failed to cache vision result: {}", e);
                        }
                    }
                    let page_duration = page_start.elapsed();
                    self.stats
                        .record_page_result(page_num, page_duration, &result_with_marker);
                    return Ok(result_with_marker);
                }
                Err(e) => {
                    warn!(
                        "Primary model attempt {}/3 failed for page {}: {}",
                        attempt, page_num, e
                    );
                    last_error = Some(e);
                    if attempt < 3 {
                        info!(
                            "Page {} - Waiting 5s before primary model retry {}/3...",
                            page_num,
                            attempt + 1
                        );
                        tokio::time::sleep(tokio::time::Duration::from_millis(5000)).await;
                    }
                }
            }
        }

        // If primary model failed 3 times, try fallback model with 3 retries
        info!(
            "Primary model failed 3 times for page {}/{}, trying fallback model: {}",
            page_num, total_pages, self.settings.openai_compatible_model_fallback
        );

        let mut fallback_last_error = None;
        for fallback_attempt in 1..=3 {
            match self
                .try_vision_api_with_model(
                    &image_base64,
                    page_num,
                    &self.settings.openai_compatible_model_fallback,
                    fallback_attempt,
                    instruction,
                )
                .await
            {
                Ok(result) => {
                    // Append page marker to result
                    let result_with_marker = format!(
                        "{}\n\n--PAGE {}/{} - {}--",
                        result,
                        page_num,
                        total_pages,
                        document_name.to_uppercase()
                    );

                    // Store fallback result in cache
                    if let Some(ref doc_name) = self.current_document {
                        if let Err(e) = store_vision_result(doc_name, page_num, &result_with_marker)
                        {
                            error!("Failed to cache fallback vision result: {}", e);
                        }
                    }
                    let page_duration = page_start.elapsed();
                    self.stats
                        .record_page_result(page_num, page_duration, &result_with_marker);
                    return Ok(result_with_marker);
                }
                Err(e) => {
                    warn!(
                        "Fallback model attempt {}/3 failed for page {}: {}",
                        fallback_attempt, page_num, e
                    );
                    fallback_last_error = Some(e);
                    if fallback_attempt < 3 {
                        info!(
                            "Page {} - Waiting 5s before fallback model retry {}/3...",
                            page_num,
                            fallback_attempt + 1
                        );
                        tokio::time::sleep(tokio::time::Duration::from_millis(5000)).await;
                    }
                }
            }
        }

        // All attempts failed
        let page_duration = page_start.elapsed();
        let error_msg = format!(
            "All 6 attempts failed. Primary (3x): {:?}, Fallback (3x): {:?}",
            last_error, fallback_last_error
        );
        error!("Page {} failed after all retries: {}", page_num, error_msg);
        self.stats
            .record_page_result(page_num, page_duration, &error_msg);
        Err(anyhow::anyhow!(error_msg))
    }

    /// A per-call instruction wins over the configured prompt. Hybrid mode
    /// passes the page instruction when the page has a text layer; vision
    /// mode passes None and gets exactly the configured prompt.
    fn prompt_for(instruction: Option<&str>, base: &str) -> String {
        instruction
            .map(str::to_string)
            .unwrap_or_else(|| base.to_string())
    }

    async fn try_vision_api_with_model(
        &self,
        image_base64: &str,
        page_num: usize,
        model: &str,
        attempt: u32,
        instruction: Option<&str>,
    ) -> Result<String> {
        let request_start = Instant::now();
        let image_size_kb = image_base64.len() / 1024;

        info!(
            "[REQUEST] Page {} - Sending to {} (attempt {}/3, image: {}KB, timeout: {}s)",
            page_num, model, attempt, image_size_kb, REQUEST_TIMEOUT_SECS
        );

        let prompt = Self::prompt_for(instruction, &self.settings.vision_prompt);

        let mut payload = json!({
            "model": model,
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
            "max_tokens": self.settings.openai_compatible_max_tokens,
            "temperature": 0.1
        });

        if self.settings.openai_compatible_stream_enabled {
            payload["stream"] = json!(true);
        }

        let response = match self
            .client
            .post(&self.settings.openai_compatible_api_url)
            .header("Content-Type", "application/json")
            .header("Authorization", format!("Bearer {}", self.settings.api_key))
            .json(&payload)
            .send()
            .await
        {
            Ok(resp) => resp,
            Err(e) => {
                let elapsed = request_start.elapsed().as_secs_f64();
                if e.is_timeout() {
                    error!(
                        "[TIMEOUT] Page {} - Request timed out after {:.1}s (attempt {}/3, model: {})",
                        page_num, elapsed, attempt, model
                    );
                    return Err(anyhow::anyhow!(
                        "Request timeout after {}s",
                        REQUEST_TIMEOUT_SECS
                    ));
                }
                error!(
                    "[FAILED] Page {} - Request failed after {:.1}s (attempt {}/3, model: {}): {}",
                    page_num, elapsed, attempt, model, e
                );
                return Err(anyhow::anyhow!("Failed to send request: {}", e));
            }
        };

        let status = response.status();
        let elapsed_send = request_start.elapsed().as_secs_f64();
        info!(
            "[RESPONSE] Page {} - Status {} after {:.1}s (attempt {}/3)",
            page_num, status, elapsed_send, attempt
        );

        if !status.is_success() {
            let error_text = response
                .text()
                .await
                .unwrap_or_else(|_| "Unknown error".to_string());
            error!(
                "[API_ERROR] Page {} - Status {} (attempt {}/3, model: {}): {}",
                page_num,
                status,
                attempt,
                model,
                &error_text[..std::cmp::min(200, error_text.len())]
            );
            return Err(anyhow::anyhow!(
                "Vision API failed: {} - {}",
                status,
                error_text
            ));
        }

        let response_text = response
            .text()
            .await
            .context("Failed to read response body")?;

        let elapsed_total = request_start.elapsed().as_secs_f64();
        info!(
            "[SUCCESS] Page {} - Response received in {:.1}s (attempt {}/3, {} chars)",
            page_num,
            elapsed_total,
            attempt,
            response_text.len()
        );

        if self.settings.openai_compatible_stream_enabled {
            self.process_streaming_response(response_text, page_num)
        } else {
            self.process_vision_response(response_text, page_num)
        }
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
        info!(
            "Successfully processed page {} ({} characters, {} after cleaning)",
            page_num,
            content.len(),
            cleaned_content.len()
        );
        Ok(cleaned_content)
    }

    fn process_streaming_response(&self, response: String, page_num: usize) -> Result<String> {
        let mut content = String::new();
        let mut reasoning = String::new();
        let mut reasoning_chunks = 0usize;

        for line in response.lines() {
            if line.starts_with("data: ") {
                let data = &line[6..]; // Remove "data: " prefix

                if data == "[DONE]" {
                    break;
                }

                if let Ok(json_chunk) = serde_json::from_str::<Value>(data) {
                    let delta = json_chunk
                        .get("choices")
                        .and_then(|choices| choices.get(0))
                        .and_then(|choice| choice.get("delta"));

                    if let Some(delta_content) = delta
                        .and_then(|d| d.get("content"))
                        .and_then(|c| c.as_str())
                    {
                        content.push_str(delta_content);
                    }

                    if let Some(delta_reasoning) = delta
                        .and_then(|d| d.get("reasoning"))
                        .and_then(|r| r.as_str())
                    {
                        if !delta_reasoning.is_empty() {
                            reasoning_chunks += 1;
                            reasoning.push_str(delta_reasoning);
                        }
                    }
                }
            }
        }

        if content.is_empty() {
            if !reasoning.is_empty() {
                warn!(
                    "Page {} produced no content but {} reasoning chunks ({} chars). \
                     Likely a blank page or reasoning-only stream; returning reasoning text.",
                    page_num,
                    reasoning_chunks,
                    reasoning.len()
                );
                return Ok(reasoning);
            }
            error!(
                "No content extracted from streaming response for page {}",
                page_num
            );
            return Err(anyhow::anyhow!("No content found in streaming response"));
        }

        // Check if content is actually an error message from the API (not document content)
        // Only check the first 100 chars to avoid false positives from document text
        let content_start = content.chars().take(100).collect::<String>().to_lowercase();
        if content_start.starts_with("error:")
            || content_start.contains("failed to process request")
            || (content_start.contains("openrouter") && content_start.contains("failed"))
            || (content_start.contains("groq") && content_start.contains("failed"))
        {
            error!(
                "API returned error in streaming response for page {}: {}",
                page_num,
                &content[..std::cmp::min(200, content.len())]
            );
            return Err(anyhow::anyhow!("API error in response: {}", content));
        }

        let cleaned_content = remove_thinking_tags(&content);
        let preview = cleaned_content.chars().take(200).collect::<String>();
        info!(
            "Page {} streaming content after cleaning: {}",
            page_num, preview
        );
        info!(
            "Successfully processed streaming page {} ({} characters, {} after cleaning)",
            page_num,
            content.len(),
            cleaned_content.len()
        );
        Ok(cleaned_content)
    }

    pub fn combine_vision_results(&self, results: Vec<String>) -> String {
        Self::combine(results)
    }

    // Free of `self` so the no-flag output format can be pinned by a test
    // without building an `EnvironmentSettings`, which needs the whole
    // environment to exist.
    fn combine(results: Vec<String>) -> String {
        let mut combined = String::new();

        for (i, result) in results.iter().enumerate() {
            let page_num = i + 1;

            combined.push_str(&format!("--- Page {} ---\n\n", page_num));
            combined.push_str(result.trim());
            combined.push_str("\n\n---\n\n");
        }

        // Remove the last separator
        if combined.ends_with("\n\n---\n\n") {
            combined.truncate(combined.len() - 7);
        }

        combined
    }
}

#[cfg(test)]
mod prompt_override_tests {
    use super::VisionClient;

    // A per-call instruction must win over the configured prompt. This is
    // what hybrid mode depends on: pages with a text layer carry their own
    // instructions, pages without fall back to the configured prompt.
    #[test]
    fn instruction_replaces_the_configured_prompt() {
        let prompt = VisionClient::prompt_for(
            Some("Read page 3. Use the text layer as the source of truth."),
            "Extract all text from this image.",
        );
        assert_eq!(
            prompt,
            "Read page 3. Use the text layer as the source of truth."
        );
    }

    // Vision mode passes None. The prompt must stay byte-identical to the
    // configured one, no trimming, no wrapping.
    #[test]
    fn none_keeps_the_configured_prompt_byte_identical() {
        let base = "Extract all text from this image.";
        let prompt = VisionClient::prompt_for(None, base);
        assert_eq!(prompt, base);
    }

    // NO VISUAL CONTENT is valid page content, never an instruction. An
    // instruction equal to the marker still wins, because the caller decides
    // what an instruction is; the client does not second-guess it.
    #[test]
    fn marker_as_instruction_is_passed_through_unchanged() {
        let prompt = VisionClient::prompt_for(
            Some(crate::handlers::pdf_reading_blocks::NO_VISUAL_CONTENT),
            "base",
        );
        assert_eq!(
            prompt,
            crate::handlers::pdf_reading_blocks::NO_VISUAL_CONTENT
        );
    }

    // The no-flag guarantee, on output: vision mode's combination format is
    // the one that has always run. `--- Page N ---` separators intact, one
    // trailing separator trimmed. Hybrid never calls this; it joins blocks.
    #[test]
    fn vision_mode_combination_format_is_unchanged() {
        let combined = VisionClient::combine(vec!["first page".into(), "second".into()]);
        assert_eq!(
            combined,
            "--- Page 1 ---\n\nfirst page\n\n---\n\n--- Page 2 ---\n\nsecond"
        );
    }
}
