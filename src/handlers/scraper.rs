// scraper.rs
use crate::handlers::html_cleaner::clean_html;
use anyhow::{Context, Result};
use tesseract::{Lang, Tesseract};
use thirtyfour::prelude::*;
use tokio::time::{sleep, Duration};

pub async fn scrape_url(url: &str) -> Result<String> {
    // Set up ChromeCapabilities with the user agent
    let mut caps = DesiredCapabilities::chrome();
    caps.set_base_capability("goog:chromeOptions", serde_json::json!({
        "args": ["--user-agent=Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/91.0.4472.124 Safari/537.36"]
    }))?;

    // Set up the WebDriver with the modified capabilities
    let driver = WebDriver::new("http://localhost:9515", caps)
        .await
        .context("Failed to create WebDriver")?;

    // Navigate to the URL
    driver
        .goto(url)
        .await
        .context("Failed to navigate to URL")?;

    // Wait for the content to load (adjust the selector as needed)
    driver
        .find(By::Css("body"))
        .await
        .context("Failed to find body element")?;

    // Scroll to the bottom of the page
    let js = "window.scrollTo(0, document.body.scrollHeight)";
    let args = vec![];
    driver
        .execute(js, args)
        .await
        .context("Failed to execute script")?;

    // Wait for the content to load after scrolling
    sleep(Duration::from_millis(1500)).await;

    // Take a screenshot of the page
    let screenshot = driver
        .screenshot(ScreenshotFormat::Png)
        .await
        .context("Failed to take screenshot")?;

    // Save the screenshot to a file
    let mut file = std::fs::File::create("screenshot.png").context("Failed to create file")?;
    file.write_all(&screenshot)
        .context("Failed to write to file")?;

    // Perform OCR on the screenshot
    let mut tesseract = Tesseract::new(Some("./src/data/tesseract/"), Some("eng"))
        .context("Failed to create Tesseract instance")?;

    let text = tesseract
        .lang(Some("eng"))
        .image("screenshot.png")
        .run()
        .context("Failed to perform OCR")?;

    // Get the page source
    let page_source = driver.source().await.context("Failed to get page source")?;

    // Close the browser
    driver.quit().await.context("Failed to quit WebDriver")?;

    // Process the HTML and OCR text
    let cleaned_html = clean_html(&page_source);
    let ocr_text = text.trim().to_string();

    Ok(format!("{} {}", cleaned_html, ocr_text))
}

