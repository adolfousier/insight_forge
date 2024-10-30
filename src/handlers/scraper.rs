// handlers::scraper.rs

use crate::handlers::pdf;
use crate::utils::html_content_cleaner::{clean_content, ContentCleanerConfig};
use crate::utils::html_to_md;
use anyhow::{Context, Result};
use reqwest;
use scraper::{Html, Selector};
use thirtyfour::prelude::*;
use tokio::time::{sleep, Duration};
use url::Url;

// INFO: Main entry point for scraping URLs, returns all three versions of content
pub async fn scrape_url(url: &str) -> Result<(String, String, String)> {
    let parsed_url = Url::parse(url).context("Failed to parse URL")?;
    let path = parsed_url.path();

    if path.ends_with(".pdf") {
        // INFO: Handle PDF files differently since they need special processing
        let extracted_text = scrape_pdf(url).await?;
        let config = ContentCleanerConfig::default();
        let cleaned_content = clean_content(&extracted_text, &config);
        let markdown_content = html_to_md::convert_html_to_markdown(&extracted_text);

        Ok((extracted_text, cleaned_content, markdown_content))
    } else {
        // INFO: Handle HTML content with full processing pipeline
        let html_content = fetch_html_content(url).await?;
        let main_content = extract_main_content(&html_content)?;

        // INFO: Create three different versions of the content
        let config = ContentCleanerConfig::default();
        let cleaned_content = clean_content(&main_content, &config);
        let markdown_content = html_to_md::convert_html_to_markdown(&main_content);

        Ok((main_content, cleaned_content, markdown_content))
    }
}

// INFO: Fetches raw HTML content using Chrome WebDriver
async fn fetch_html_content(url: &str) -> Result<String> {
    // INFO: Set up ChromeCapabilities with the user agent
    let mut caps = DesiredCapabilities::chrome();
    caps.set_base_capability("goog:chromeOptions", serde_json::json!({
        "args": ["--user-agent=Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/91.0.4472.124 Safari/537.36"]
    }))?;

    // INFO: Set up the WebDriver with the modified capabilities
    let driver = WebDriver::new("http://localhost:9515", caps)
        .await
        .context("Failed to create WebDriver")?;

    // INFO: Navigate to the URL and wait for load
    driver
        .goto(url)
        .await
        .context("Failed to navigate to URL")?;

    // INFO: Ensure body is loaded before proceeding
    driver
        .find(By::Css("body"))
        .await
        .context("Failed to find body element")?;

    // INFO: Scroll to bottom to trigger any lazy-loaded content
    let js = "window.scrollTo(0, document.body.scrollHeight)";
    let args = vec![];
    driver
        .execute(js, args)
        .await
        .context("Failed to execute script")?;

    // INFO: Wait for dynamic content to load
    sleep(Duration::from_millis(1500)).await;

    // INFO: Capture the final page source
    let page_source = driver.source().await.context("Failed to get page source")?;

    // INFO: Clean up WebDriver instance
    driver.quit().await.context("Failed to quit WebDriver")?;

    Ok(page_source)
}

// INFO: Extracts main content from HTML using various selector strategies
fn extract_main_content(html: &str) -> Result<String> {
    let document = Html::parse_document(html);

    // INFO: Prioritized list of selectors to find main content
    let selectors = [
        "article#main-content",
        "main",
        ".main-content",
        "#content",
        ".content",
        "article",
        "[role='main']",
        "#main",
        ".article-content",
        "body", // INFO: fallback to body if no specific content container is found
    ];

    // INFO: Try each selector in order until we find content
    for selector in selectors.iter() {
        if let Ok(sel) = Selector::parse(selector) {
            if let Some(element) = document.select(&sel).next() {
                return Ok(element.inner_html());
            }
        }
    }

    Err(anyhow::anyhow!("No main content found"))
}

// INFO: Handles PDF content extraction and cleaning
async fn scrape_pdf(url: &str) -> Result<String> {
    // INFO: Fetch and extract PDF content
    let response = reqwest::get(url).await.context("Failed to fetch PDF")?;
    let pdf_content = response
        .bytes()
        .await
        .context("Failed to read PDF content")?;

    pdf::extract_text_from_pdf(&pdf_content)
}
