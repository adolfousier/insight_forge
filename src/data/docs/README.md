# FANA Intelligent FAQ Generator Documentation

## Overview

The FANA Intelligent FAQ Generator has been updated with significant improvements to the URL scraper and FAQ generator. These updates focus on efficient API usage and rate limit management, implementing token counting, content truncation, and rate limiting to ensure smooth operation within the Groq API's constraints.

## Key Features

### Token Counting and Content Truncation

The `tiktoken-rs` library is used to accurately count tokens before sending requests to the Groq API. This ensures that we:

- Predict token usage for each request.
- Truncate content to fit within token limits.
- Avoid exceeding API rate limits.

```rust
use tiktoken_rs::p50k_base;

const MAX_TOKENS_PER_REQUEST: usize = 4000;

fn truncate_content_by_tokens(content: &str, max_tokens: usize, bpe: &tiktoken_rs::CoreBPE) -> String {
    let tokens = bpe.encode_ordinary(content);
    let truncated_tokens = tokens.into_iter().take(max_tokens).collect::<Vec<_>>();
    bpe.decode(truncated_tokens).unwrap()
}
```

### Rate Limiting

A custom rate limiter using Tokio's `Semaphore` ensures that we do not exceed the API's token limit.

```rust
use std::sync::Arc;
use tokio::sync::Semaphore;

const MAX_TOKENS_PER_MINUTE: usize = 5000;

pub struct GroqClient {
    client: Client,
    api_key: String,
    rate_limiter: Arc<Semaphore>,
}

impl GroqClient {
    pub fn new(api_key: String) -> Self {
        Self {
            client: Client::new(),
            api_key,
            rate_limiter: Arc::new(Semaphore::new(MAX_TOKENS_PER_MINUTE)),
        }
    }
}
```

### Asynchronous Processing

We process scraped content files asynchronously while respecting rate limits, allowing efficient handling of multiple files.

```rust
stream::iter(entries)
    .map(|entry| {
        let groq_client = groq_client.clone();
        async move {
            // Process file and generate FAQ
        }
    })
    .buffer_unordered(1)
    .collect::<Vec<Result<()>>>()
    .await;
```

## Detailed Workflow

1. **URL Scraping**: The program scrapes URLs listed in `scrape_urls.txt` and saves the content to individual files in the `scraped_content` directory.

2. **FAQ Generation**:
   - Read content from each file.
   - Count tokens using the `tiktoken-rs` library.
   - Truncate content if it exceeds the maximum token limit.
   - Acquire a rate limit permit before sending the request.
   - Generate FAQ using the Groq API.
   - Save the generated FAQ to a new file.

3. **Rate Limiting**: Before each API request, tokens are acquired from the rate limiter:

```rust
let _permit = self.rate_limiter.acquire_many(total_tokens as u32).await.unwrap();
```

## Importance of API Usage Control

1. **Avoiding Rate Limit Errors**: Prevents "429 Too Many Requests" errors and processing delays.
2. **Efficient Resource Usage**: Reduces costs and processing time by truncating content and counting tokens.
3. **Improved Reliability**: Ensures the application is less prone to interruptions.
4. **Scalability**: Handles larger data volumes without running into API constraints.
5. **API Provider Compliance**: Maintains good standing with the API provider for continued service access.

## Running the Code

### Prerequisites

- [Rust](https://www.rust-lang.org/tools/install)
- [Cargo](https://doc.rust-lang.org/cargo/getting-started/installation.html)

### Setup

1. **Clone the Repository**:
    ```bash
    git clone https://github.com/your-repo/fana-intelligent-faq-generator.git
    cd fana-intelligent-faq-generator
    ```

2. **Install Dependencies**:
    ```bash
    cargo build
    ```

### Usage

1. **Scrape URLs**:
    - Go to [XML Sitemaps](https://www.xml-sitemaps.com/).
    - Input the GitBook website you want to scrape data from.
    - Take all the URLs generated from the sitemap and save them to `scrape_urls.txt`, one per line.
    - Copy `scrape_urls.txt` to the `src/data` folder.

2. **Run the Scraper and FAQ Generator**:
    ```bash
    cargo run
    ```

### Example Code

Here is an example of how to use the token counting and truncation function in your Rust code:

```rust
use tiktoken_rs::p50k_base;

const MAX_TOKENS_PER_REQUEST: usize = 4000;

fn truncate_content_by_tokens(content: &str, max_tokens: usize, bpe: &tiktoken_rs::CoreBPE) -> String {
    let tokens = bpe.encode_ordinary(content);
    let truncated_tokens = tokens.into_iter().take(max_tokens).collect::<Vec<_>>();
    bpe.decode(truncated_tokens).unwrap()
}
```

## Conclusion

The updates to the FANA Intelligent FAQ Generator enhance its efficiency and reliability, making it better suited for handling large data volumes while complying with API constraints. These improvements ensure optimal performance, scalability, and resource usage.
