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
    faq_count: usize,
}

impl GroqClient {
    pub fn new(api_key: String, faq_count: usize) -> Self {
        Self {
            client: Client::new(),
            api_key,
            rate_limiter: Arc::new(Semaphore::new(MAX_TOKENS_PER_MINUTE)),
            last_request_time: Instant::now(),
            faq_count,
        }
    }

    pub async fn generate_faq_groq(&mut self, content: &str, url: &str) -> Result<String> {
        let bpe = p50k_base().unwrap();
        let truncated_content = truncate_content_by_tokens(content, MAX_TOKENS_PER_REQUEST / 2, &bpe);
        
        let payload = json!({
            "model": "llama-3.1-8b-instant",
            "messages": [
                {
                    "role": "system",
                    "content": format!("You are an advanced markdownV2 FAQ generator that generates {} questions and {} answers in Markdownv2 format exclusively, mirroring the content given structure in the responses which is in markdownv2 and preserving the exact same structure of the content given. 
                    Make sure all urls that are on each page are included in your response and relevant to the content. 
                    Your responses should be in markdownv2 for the vector database, do not summarize your response it should be VERBATIM with content given, when there are coding and other format please preserve them. 
                    You have to make sure the Q&A are accurate with the given content, backchecking each response, you cannot come up with answers that aren't explicit in the content given and 100% accurate. 
                    Make sure you will add below at the bottom, after all the {} FAQs generated in Markdownv2, the relevant parts, that you took from the content given, to generate the response to back check and make sure it's 100% accurate and with the necessary context.
                    On a last note, make sure to avoid questions and answers about css elements and htmls like functions, callers, styling code and other elements should be strinctly ignored. You should focus on the text content, maintain structure and urls. Also avoid answers related to the css elements of the page such as header, background, primary color, classes, or logo.", self.faq_count, self.faq_count, self.faq_count)
                },
                {
                    "role": "user",
                    "content": format!("Generate {} FAQ's in MarkdownV2 format, to each page, with proper context from the content given. 
                        Make sure it's well formatted in markdownv2, without the html/css elements at the top and bottom of the document, be careful with that we don't need it included in the FAQS. Ensure to format correctly specially code, bolds, italics, bullet points which is why it has to be in markdownv2 as the content given.
                        Ensure also that you will avoid use css/html elements mixed in the content. 
                        All responses are accurate with the content and that it covers the whole file context, backcheck your responsest:\n\n{}", self.faq_count, truncated_content)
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

        // Extract timing information
        if let Some(usage) = json["usage"].as_object() {
            let prompt_tokens = usage.get("prompt_tokens").and_then(serde_json::Value::as_u64).unwrap_or(0);
            let completion_tokens = usage.get("completion_tokens").and_then(serde_json::Value::as_u64).unwrap_or(0);
            let total_tokens = usage.get("total_tokens").and_then(serde_json::Value::as_u64).unwrap_or(0);
            
            let prompt_time = usage.get("prompt_time").and_then(serde_json::Value::as_f64).unwrap_or(0.0);
            let completion_time = usage.get("completion_time").and_then(serde_json::Value::as_f64).unwrap_or(0.0);
            let total_time = usage.get("total_time").and_then(serde_json::Value::as_f64).unwrap_or(0.0);
            
            info!("Token usage - Prompt tokens: {}, Completion tokens: {}, Total tokens: {}", 
                prompt_tokens, completion_tokens, total_tokens);
            info!("Response times - Prompt time: {:.6} seconds, Completion time: {:.6} seconds, Total time: {:.6} seconds", 
                prompt_time, completion_time, total_time);
        }

        let elapsed_time = start_time.elapsed();
        info!("Total FAQ generation time: {:.6} seconds", elapsed_time.as_secs_f64());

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
