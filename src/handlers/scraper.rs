// handlers::scraper.rs

use crate::handlers::html_cleaner::clean_html;
use crate::handlers::pdf;

use anyhow::{Context, Result};
use reqwest;
use thirtyfour::prelude::*;
use tokio::time::{sleep, Duration};
use url::Url;

pub async fn scrape_url(url: &str) -> Result<String> {
    let parsed_url = Url::parse(url).context("Failed to parse URL")?;
    let path = parsed_url.path();

    if path.ends_with(".pdf") {
        return scrape_pdf(url).await;
    }

    // INFO: Set up ChromeCapabilities with the user agent
    let mut caps = DesiredCapabilities::chrome();
    caps.set_base_capability("goog:chromeOptions", serde_json::json!({
        "args": ["--user-agent=Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/91.0.4472.124 Safari/537.36"]
    }))?;

    // INFO: Set up the WebDriver with the modified capabilities
    let driver = WebDriver::new("http://localhost:9515", caps)
        .await
        .context("Failed to create WebDriver")?;

    // INFO: Navigate to the URL
    driver
        .goto(url)
        .await
        .context("Failed to navigate to URL")?;

    // INFO: Wait for the content to load (adjust the selector as needed)
    driver
        .find(By::Css("body"))
        .await
        .context("Failed to find body element")?;

    // INFO: Scroll to the bottom of the page
    let js = "window.scrollTo(0, document.body.scrollHeight)";
    let args = vec![];
    driver
        .execute(js, args)
        .await
        .context("Failed to execute script")?;

    // INFO: Wait for the content to load after scrolling
    sleep(Duration::from_millis(1500)).await;

    // INFO: Get the page source
    let page_source = driver.source().await.context("Failed to get page source")?;

    // INFO: Close the browser
    driver.quit().await.context("Failed to quit WebDriver")?;

    // INFO: Process the HTML
    let cleaned_html = clean_html(&page_source);
    Ok(cleaned_html)
}

// INFO: SCRAPE PDF DATA
async fn scrape_pdf(url: &str) -> Result<String> {
    let response = reqwest::get(url).await.context("Failed to fetch PDF")?;
    let pdf_content = response
        .bytes()
        .await
        .context("Failed to read PDF content")?;
    let extracted_text = pdf::extract_text_from_pdf(&pdf_content)?;
    Ok(extracted_text)
}
