// chat_groq.rs 
use anyhow::{Context, Result};
use reqwest::Client;
use serde_json::json;
use std::sync::Arc;
use tokio::sync::Semaphore;
use tiktoken_rs::p50k_base;
use tokio::time::Instant;
use tokio::time::Duration;


const MAX_TOKENS_PER_MINUTE: usize = 5000;
const MAX_TOKENS_PER_REQUEST: usize = 4000;


#[derive(Clone)]
pub struct GroqClient {
    client: Client,
    api_key: String,
    rate_limiter: Arc<Semaphore>,
    last_request_time: Instant,
}

impl GroqClient {
    pub fn new(api_key: String) -> Self {
        Self {
            client: Client::new(),
            api_key,
            rate_limiter: Arc::new(Semaphore::new(MAX_TOKENS_PER_MINUTE)),
            last_request_time: Instant::now(),
        }
    }

    pub async fn generate_faq_groq(&mut self, content: &str, url: &str) -> Result<String> {
        let bpe = p50k_base().unwrap();
        let truncated_content = truncate_content_by_tokens(content, MAX_TOKENS_PER_REQUEST / 2, &bpe);
        
        let payload = json!({
            "model": "mixtral-8x7b-32768",
            "messages": [
                {
                    "role": "system",
                    "content": "You are an advanced markdownV2 FAQ generator that generates 10 FAQ with all answers in Markdownv2 format, preserving structure of the content given. 
                    Your responses should be in markdownv2 for the vector database, when there are coding and other format please preserve them. 
                    You have to make sure the Q&A are accurate with the given content, you cannot come up with QA that doesn't exist or aren't 100% accurate. 
                    Make sure you will add below at the bottom, after all the 10 FAQs generated, the relevant parts that you took from the context to generate the response to back check and make sure it's 100% accurate."
                },
                {
                    "role": "user",
                    "content": format!("Generate 10 FAQ's in MarkdownV2 format, to each page, with proper context from the content given. Make sure it's well formatted in markdownv2 specially with code, but also that all responses are accurate with the content and that it covers the whole file context, backcheck your responses to make sure it's accurate with the following content:\n\n{}", truncated_content)
                }
            ],
            "temperature": 0,
            "max_tokens": MAX_TOKENS_PER_REQUEST,
            "top_p": 1,
            "stop": null,
            "stream": false,
        });

        let total_tokens = bpe.encode_ordinary(&payload.to_string()).len();
        println!("URL: {}", url);
        println!("Total tokens for request: {}", total_tokens);

        if total_tokens > MAX_TOKENS_PER_REQUEST {
            anyhow::bail!("Content exceeds maximum allowed tokens per request: {}", MAX_TOKENS_PER_REQUEST);
        }

        // Wait if less than two minutes have passed since the last request
        let elapsed = self.last_request_time.elapsed();
        if elapsed < Duration::from_secs(120) {
            tokio::time::sleep(Duration::from_secs(120) - elapsed).await;
        }

        // Acquire tokens from the rate limiter
        let _permit = self.rate_limiter.acquire_many(total_tokens as u32).await.unwrap();

        let response = self.client
            .post("https://api.groq.com/openai/v1/chat/completions")
            .header("Content-Type", "application/json")
            .header("Authorization", format!("Bearer {}", self.api_key.trim()))
            .json(&payload)
            .send()
            .await
            .context("Failed to send request to Groq API")?;

        self.last_request_time = Instant::now();

        let status = response.status();
        let body = response.text().await.context("Failed to get response body")?;

        if !status.is_success() {
            anyhow::bail!("Groq API returned non-success status code: {}. Response: {}", status, body);
        }

        let json: serde_json::Value = serde_json::from_str(&body).context("Failed to parse JSON response")?;

        json["choices"].get(0)
            .and_then(|choice| choice["message"]["content"].as_str())
            .map(String::from)
            .context("Failed to extract content from Groq API response")
    }
}

fn truncate_content_by_tokens(content: &str, max_tokens: usize, bpe: &tiktoken_rs::CoreBPE) -> String {
    let tokens = bpe.encode_ordinary(content);
    let truncated_tokens = tokens.into_iter().take(max_tokens).collect::<Vec<_>>();
    bpe.decode(truncated_tokens).unwrap()
}
