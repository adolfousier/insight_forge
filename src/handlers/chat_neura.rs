// chat_neura.rs

// Fix for chat_neura.rs

use anyhow::{Context, Result};
use reqwest::Client;
use serde_json::json;
use std::sync::Arc;
use tokio::sync::Semaphore;
use tiktoken_rs::p50k_base;
use tokio::time::{Instant, Duration};
use crate::utils::environment_settings::EnvironmentSettings;

const MAX_TOKENS_PER_MINUTE: usize = 200000;
const MAX_TOKENS_PER_REQUEST: usize = 32000;

#[derive(Clone)]
pub struct NeuraClient {
    client: Client,
    neura_completions_url: String,
    api_key: String,
    rate_limiter: Arc<Semaphore>,
    last_request_time: Instant,
    faq_count: usize,
}

impl NeuraClient {
    /// Create a new NeuraClient with the given API key and default FAQ count.
    pub fn new(api_key: String) -> Result<Self> {
        let settings = EnvironmentSettings::new();
        let neura_completions_url = settings.neura_chat_completions_api_url.clone();

        Ok(Self {
            client: Client::new(),
            neura_completions_url,
            api_key,
            rate_limiter: Arc::new(Semaphore::new(MAX_TOKENS_PER_MINUTE)),
            last_request_time: Instant::now(),
            faq_count: 10, // Default FAQ count
        })
    }

    /// Set the FAQ count for this client.
    pub fn with_faq_count(mut self, count: usize) -> Self {
        self.faq_count = count;
        self
    }

    /// Generates FAQs from the given content by sending a request to the Neura JSON endpoint.
    /// The payload is constructed to match the expected CompletionsRequest structure.
    pub async fn generate_faq_neura(&mut self, content: &str, url: &str) -> Result<String> {
        // Use the tiktoken_rs tokenizer (here, p50k_base) to truncate content if needed.
        let bpe = p50k_base().unwrap();
        let truncated_content = truncate_content_by_tokens(content, MAX_TOKENS_PER_REQUEST / 2, &bpe);

        // Build your instruction messages.
        let system_message = format!(
            "You are an advanced markdownV2 FAQ generator that produces {} questions and {} answers in MarkdownV2 format exclusively. \
            Mirror the content structure exactly and ensure that all URLs are preserved. \
            Do not include any HTML/CSS elements—focus on the textual content and proper markdown formatting. \
            After generating the FAQ, append at the bottom the relevant excerpts from the provided content for verification.",
            self.faq_count, self.faq_count
        );

        let user_message = format!(
            "Generate {} FAQs in MarkdownV2 format based on the following content from {}:\n\n{}",
            self.faq_count, url, truncated_content
        );

        // Since your completions route expects a single string for messages (with additional metadata),
        // here we combine the system and user prompts into one JSON string.
        let messages_payload = json!({
            "system": system_message,
            "user": user_message,
        })
        .to_string();

        // Build the overall payload matching the CompletionsRequest struct.
        let payload = json!({
            "messages": messages_payload,
            "session_id": null,
            "user_id": null,
            "file_data": null,
            "stream": false,
            "reasoning_format": "hidden",
        });

        // Calculate token usage.
        let total_tokens = bpe.encode_ordinary(&payload.to_string()).len();
        println!("Neura API URL: {}", self.neura_completions_url);
        println!("Total tokens for request: {}", total_tokens);

        if total_tokens > MAX_TOKENS_PER_REQUEST {
            anyhow::bail!("Content exceeds maximum allowed tokens per request: {}", MAX_TOKENS_PER_REQUEST);
        }

        // Enforce a delay so that at least two minutes pass between requests.
        let elapsed = self.last_request_time.elapsed();
        if elapsed < Duration::from_secs(2) {
            tokio::time::sleep(Duration::from_secs(2) - elapsed).await;
        }

        // Acquire tokens from the rate limiter.
        let _permit = self.rate_limiter.acquire_many(total_tokens as u32).await.unwrap();

        // Send the POST request to your Neura endpoint.
        let response = self
            .client
            .post(&self.neura_completions_url)
            .header("Content-Type", "application/json")
            .header("Authorization", format!("Bearer {}", self.api_key))
            .json(&payload)
            .send()
            .await
            .context("Failed to send request to Neura API")?;

        // Update the last request time.
        self.last_request_time = Instant::now();

        let status = response.status();
        let body = response.text().await.context("Failed to get response body")?;

        if !status.is_success() {
            anyhow::bail!(
                "Neura API returned non-success status code: {}. Response: {}",
                status,
                body
            );
        }

        // Parse the JSON response and extract the FAQ content.
        let json: serde_json::Value = serde_json::from_str(&body)
            .context("Failed to parse JSON response from Neura API")?;

        json["response"]
            .as_str()
            .map(String::from)
            .context("Failed to extract response content from Neura API")
    }
}

/// Helper function to truncate the content based on token count.
fn truncate_content_by_tokens(content: &str, max_tokens: usize, bpe: &tiktoken_rs::CoreBPE) -> String {
    let tokens = bpe.encode_ordinary(content);
    let truncated_tokens = tokens.into_iter().take(max_tokens).collect::<Vec<_>>();
    bpe.decode(truncated_tokens).unwrap()
}