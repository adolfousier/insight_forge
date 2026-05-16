use anyhow::{Context, Result};
use log::{debug, error, info};
use reqwest::Client;
use serde_json::json;
use std::sync::Arc;
use tiktoken_rs::p50k_base;
use tokio::sync::Semaphore;
use tokio::time::Duration;
use tokio::time::Instant;

const MAX_TOKENS_PER_MINUTE: usize = 200000;
const MAX_TOKENS_PER_REQUEST: usize = 32000;

#[derive(Clone)]
pub struct GroqClient {
    client: Client,
    groq_api_key: String,
    rate_limiter: Arc<Semaphore>,
    last_request_time: Instant,
    faq_count: usize,
}

impl GroqClient {
    pub fn new(groq_api_key: String, faq_count: usize) -> Self {
        info!("Creating new GroqClient with FAQ count: {}", faq_count);
        Self {
            client: Client::new(),
            groq_api_key,
            rate_limiter: Arc::new(Semaphore::new(MAX_TOKENS_PER_MINUTE)),
            last_request_time: Instant::now(),
            faq_count,
        }
    }

    pub async fn generate_faq_groq(&mut self, content: &str, url: &str) -> Result<String> {
        info!("Generating FAQ for URL: {}", url);
        let start_time = Instant::now();

        let bpe = p50k_base().unwrap();
        debug!("Tokenizer initialized successfully");

        let truncated_content =
            truncate_content_by_tokens(content, MAX_TOKENS_PER_REQUEST / 2, &bpe);
        debug!("Content truncated to fit within token limits");

        let payload = json!({
            "model": "openai/gpt-oss-20b",
            "messages": [
                {
                    "role": "system",
                    "content": format!("You are an advanced markdownV2 FAQ generator that generates {} questions and {} answers in Markdownv2 format exclusively, mirroring the content given structure in the responses which is in markdownv2 and preserving the exact same structure of the content given. \
                    Make sure all urls that are on each page are included in your response and relevant to the content. \
                    Your responses should be in markdownv2 for the vector database, do not summarize your response it should be VERBATIM with content given, when there are coding and other format please preserve them. \
                    You have to make sure the Q&A are accurate with the given content, backchecking each response, you cannot come up with answers that aren't explicit in the content given and 100% accurate. \
                    Make sure you will add below at the bottom, after all the {} questions FAQs generated in Markdownv2, the relevant parts, that you took from the content given, to generate the response to back check and make sure it's 100% accurate and with the necessary context. \
                    On a last note, make sure to avoid questions and answers about css elements and htmls elements, callers, styling code and other elements should be strinctly ignored. You should focus on the text content, maintain structure and urls.", self.faq_count, self.faq_count, self.faq_count)
                },
                {
                    "role": "user",
                    "content": format!("Generate {} FAQ's in MarkdownV2 format, to each page, with proper context from the content given. \
                        Make sure it's well formatted in markdownv2, without the html/css elements that may be included in the content, be careful with that we don't need it included in the FAQS. Ensure to format correctly specially code, bolds, italics, bullet points which is why it has to be in markdownv2 as the content given. \
                        Ensure also that you will avoid use css/html elements mixed in the content. \
                        Ensure all your responses are accurate with the content and that it covers the whole file context, backcheck your responsest:\n\n{}", self.faq_count, truncated_content)
                }
            ],
            "temperature": 0,
            "max_tokens": MAX_TOKENS_PER_REQUEST,
            "top_p": 1,
            "stop": null,
            "stream": false,
        });

        let total_tokens = bpe.encode_ordinary(&payload.to_string()).len();
        info!("URL: {}, Total tokens for request: {}", url, total_tokens);

        if total_tokens > MAX_TOKENS_PER_REQUEST {
            error!(
                "Content exceeds maximum allowed tokens: {} > {}",
                total_tokens, MAX_TOKENS_PER_REQUEST
            );
            anyhow::bail!(
                "Content exceeds maximum allowed tokens per request: {}",
                MAX_TOKENS_PER_REQUEST
            );
        }

        // Wait if less than two minutes have passed since the last request
        let elapsed = self.last_request_time.elapsed();
        if elapsed < Duration::from_secs(2) {
            let wait_time = Duration::from_secs(2) - elapsed;
            info!(
                "Rate limiting: Waiting for {} seconds before next request",
                wait_time.as_secs()
            );
            tokio::time::sleep(wait_time).await;
        }

        // Acquire tokens from the rate limiter
        debug!("Acquiring {} tokens from rate limiter", total_tokens);
        let permit = self
            .rate_limiter
            .acquire_many(total_tokens as u32)
            .await
            .unwrap();
        debug!("Tokens acquired successfully");

        info!("Sending FAQ request to Groq API for URL: {}", url);
        if self.groq_api_key.is_empty() {
            error!("Groq API key is empty");
            anyhow::bail!("Groq API key is empty or not properly set");
        }

        let response = self
            .client
            .post("https://api.groq.com/openai/v1/chat/completions")
            .header("Content-Type", "application/json")
            .header(
                "Authorization",
                format!("Bearer {}", self.groq_api_key.trim()),
            )
            .json(&payload)
            .send()
            .await
            .context("Failed to send request to Groq API")?;

        self.last_request_time = Instant::now();

        let status = response.status();
        info!("Groq API response status: {}", status);

        let body = response
            .text()
            .await
            .context("Failed to get response body")?;

        if !status.is_success() {
            error!("Groq API error: Status {}, Response: {}", status, body);
            anyhow::bail!(
                "Groq API returned non-success status code: {}. Response: {}",
                status,
                body
            );
        }

        let json: serde_json::Value =
            serde_json::from_str(&body).context("Failed to parse JSON response")?;
        debug!("Successfully parsed JSON response");

        let result = json["choices"]
            .get(0)
            .and_then(|choice| choice["message"]["content"].as_str())
            .map(String::from)
            .context("Failed to extract content from Groq API response");

        match &result {
            Ok(_) => {
                let elapsed = start_time.elapsed();
                info!(
                    "Successfully generated FAQ for URL: {} in {:?}",
                    url, elapsed
                );
            }
            Err(e) => {
                error!("Failed to extract content from Groq API response: {}", e);
            }
        }

        // Release rate limiter permit explicitly
        drop(permit);

        result
    }
}

fn truncate_content_by_tokens(
    content: &str,
    max_tokens: usize,
    bpe: &tiktoken_rs::CoreBPE,
) -> String {
    let tokens = bpe.encode_ordinary(content);
    let original_token_count = tokens.len();
    let truncated_tokens = tokens.into_iter().take(max_tokens).collect::<Vec<_>>();
    let truncated_token_count = truncated_tokens.len();

    if truncated_token_count < original_token_count {
        info!(
            "Content truncated from {} to {} tokens",
            original_token_count, truncated_token_count
        );
    }

    bpe.decode(truncated_tokens).unwrap()
}
