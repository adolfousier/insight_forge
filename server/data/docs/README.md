```markdown
# neura Intelligent FAQ Generator Documentation

## Overview

The neura Intelligent FAQ Generator has been updated with significant improvements to the URL scraper and FAQ generator. These updates focus on efficient API usage, rate limit management, full HTML scraping, and Markdown conversion. The system now implements token counting, content truncation, rate limiting, and HTML-to-Markdown conversion to ensure smooth operation within the Groq API's constraints while preserving rich content from scraped websites.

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

### Full HTML Scraping and Markdown Conversion

The system now scrapes the entire HTML content of each page and converts it to Markdown format, preserving URLs, code formatting, and other structural elements.

## Detailed Workflow

1. **URL Scraping**: 
   - The program scrapes URLs listed in `scrape_urls.txt`.
   - It captures the full HTML content of each page.
   - The HTML content is converted to Markdown format.
   - The Markdown content is saved to individual files in the `scraped_content` directory.

2. **FAQ Generation**:
   - Read Markdown content from each file.
   - Count tokens using the `tiktoken-rs` library.
   - Truncate content if it exceeds the maximum token limit.
   - Acquire a rate limit permit before sending the request.
   - Generate FAQ using the Groq API.
   - Save the generated FAQ to a new file.

3. **Rate Limiting**: Before each API request, tokens are acquired from the rate limiter:

```rust
let _permit = self.rate_limiter.acquire_many(total_tokens as u32).await.unwrap();
```

## HTML Scraping and Markdown Conversion

### Key Components

1. **Full HTML Scraping**: The scraper now captures the entire HTML of each page.

2. **HTML to Markdown Conversion**: Utilizes the `html2md` library to convert scraped HTML content into Markdown format.

3. **Preservation of Formatting**: The conversion process maintains URLs, code blocks, and basic text formatting from the original HTML.

### Implementation Details

1. **Updated Scraper**:
   The `scrape_url` function in `scraper.rs` now returns the full HTML content:

   ```rust
   pub async fn scrape_url(url: &str, client: &Client) -> Result<String> {
       let response = client.get(url).send().await?.text().await?;
       Ok(response)
   }
   ```

2. **HTML to Markdown Conversion**:
   A new module `html_to_md.rs` handles the conversion:

   ```rust
   use html2md::parse_html;

   pub fn convert_html_to_markdown(html: &str) -> String {
       parse_html(html)
   }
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
    git clone https://github.com/your-repo/neura-intelligent-faq-generator.git
    cd neura-intelligent-faq-generator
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
    - Copy `scrape_urls.txt` to the `server/data` folder.

2. **Run the Scraper and FAQ Generator**:
    ```bash
    cargo run
    ```

## Conclusion

The updates to the neura Intelligent FAQ Generator enhance its efficiency, reliability, and content preservation capabilities. The addition of full HTML scraping and Markdown conversion allows for richer content processing while still complying with API constraints. These improvements ensure optimal performance, scalability, and resource usage, making the system better suited for handling large data volumes and generating high-quality FAQs.

## Considerations

- Complex HTML structures or specific code formatting might require additional fine-tuning of the conversion process.
- Always respect websites' terms of service and robots.txt files when scraping content.
- Consider implementing delays between requests to avoid overwhelming target servers.

## Changelog

### v0.3.2 (August 10th, 2025)

**Major PDF Processing Enhancement**
- **Fixed Critical PDF Vision Processing Bug**: Resolved "unable to extract encryption status" error that was preventing PDF-to-image conversion for non-encrypted PDFs
- **Implemented Robust PDF Processing Fallback System**: 
  - Primary: `pdf2image` crate for fast PDF-to-image conversion
  - Fallback: Command-line tools (`pdftoppm` from poppler-utils or ImageMagick `convert`) for when pdf2image fails
- **Enhanced Error Handling**: Added comprehensive error messages and validation using `lopdf` for PDF structure verification
- **High-Resolution Image Conversion**: Configured fallback tools to generate 200 DPI images for superior vision processing quality
- **Automatic Tool Detection**: System automatically detects and uses available PDF processing tools
- **Preserved Vision Processing Pipeline**: Maintains full image-to-text conversion for thousands of images per document
- **Added Dependencies**: 
  - `tempfile = "3.13.0"` for secure temporary file handling during fallback processing

**Technical Improvements**:
- Enhanced `PdfVisionProcessor::convert_pdf_with_fallback()` with command-line PDF conversion
- Updated error propagation in `process_pdf_with_vision()` to properly handle both primary and fallback failures
- Added `collect_generated_images()` helper for processing command-line generated image files
- Maintained existing caching and storage mechanisms for processed images

**Impact**: This update ensures reliable PDF processing for vision extraction, preventing failures on standard PDF documents and enabling processing of thousands of images per document for comprehensive content analysis.

```

This updated documentation now covers all aspects of the neura Intelligent FAQ Generator, including the new HTML scraping and Markdown conversion features, while maintaining the information about token counting, rate limiting, and other important aspects of the system.

