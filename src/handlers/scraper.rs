// handlers::scraper.rs

use crate::handlers::pdf;
use crate::utils::html_content_cleaner::{clean_content, ContentCleanerConfig};
use crate::utils::html_to_md;
use anyhow::{Context, Result};
use regex::Regex;
use reqwest;
use scraper::ElementRef;
use scraper::{Html, Selector};
use thirtyfour::prelude::*;
use tokio::time::{sleep, Duration};
use url::Url;

// INFO: Main entry point for scraping URLs, returns all three versions of content
pub async fn scrape_url(url: &str) -> Result<(String, String, String)> {
    let parsed_url = Url::parse(url).context("Failed to parse URL")?;
    let path = parsed_url.path();

    if path.ends_with(".pdf") {
        let extracted_text = scrape_pdf(url).await?;

        // INFO: Clean for plain text version
        let clean_config = ContentCleanerConfig {
            remove_urls: true,
            preserve_newlines: true,
            max_consecutive_newlines: 2,
            normalize_unicode: true,
            min_text_length: 5,
            ..ContentCleanerConfig::default()
        };
        let cleaned_content = clean_content(&extracted_text, &clean_config);

        // INFO: For PDF, markdown will be the same as cleaned content
        let markdown_content = cleaned_content.clone();

        Ok((extracted_text, cleaned_content, markdown_content))
    } else {
        // INFO: Get the raw HTML first
        let html_content = fetch_html_content(url).await?;

        // INFO: Extract main content
        let main_content = extract_main_content(&html_content)?;

        // INFO: Create two versions of filtered content:
        // 1. For markdown - preserve HTML structure but remove unwanted sections
        let markdown_base = remove_unwanted_sections_for_markdown(&main_content)?;
        // 2. For plain text - more aggressive cleaning
        let text_base = remove_unwanted_sections(&main_content)?;

        // INFO: Clean the text version
        let clean_config = ContentCleanerConfig {
            remove_urls: true,
            preserve_newlines: true,
            max_consecutive_newlines: 2,
            normalize_unicode: true,
            min_text_length: 5,
            ..ContentCleanerConfig::default()
        };

        let cleaned_content = clean_content(&text_base, &clean_config);
        let markdown_content = html_to_md::convert_html_to_markdown(&markdown_base);

        Ok((main_content, cleaned_content, markdown_content))
    }
}

// INFO: Less aggressive cleaning for markdown version
fn remove_unwanted_sections_for_markdown(html: &str) -> Result<String> {
    let document = Html::parse_document(html);
    let mut content = html.to_string();

    // INFO: First remove all iframes and their content
    content = Regex::new(r"<iframe[\s\S]*?</iframe>")
        .unwrap()
        .replace_all(&content, "")
        .to_string();

    // INFO: Remove complete contact sections including headers
    let section_patterns = [
        // Headers and contact forms
        r"###\s*CONTACTO.*?###[\s\S]*?Mensagem:\s*\n",
        r"###\s*CONTACT.*?###[\s\S]*?Mensagem:\s*\n",
        // Response messages blocks
        r"Obrigado por entrar em contato\.[\s\S]*?mais tarde\.",
        // Complete address blocks
        r"﻿Escritório Principal[\s\S]*?###\s*\n",
        r"###\s*Rua[\s\S]*?###\s*\n",
        r"###\s*Contact:[\s\S]*?###\s*\n",
        r"###\s*[^\n]*@[^\n]*###\s*\n",
        // Social media section
        r"######\s*Follow us[\s\S]*?###\s*\n",
        // Footer section
        r"©\s*\d{4}[\s\S]*?Share by:",
        // Image sections
        r"\[?<img[^>]*>[^\n]*\]?[^\n]*\n",
        // Social media links
        r"\[\]\([^)]*(?:linkedin|facebook|twitter|instagram|youtube|whatsapp)[^)]*\)[^\n]*\n",
        // Dividers and misc
        r"\n---\n",
        r"\n×\n",
        r"Share by:\s*\n",
    ];

    for pattern in section_patterns.iter() {
        content = Regex::new(pattern)
            .unwrap()
            .replace_all(&content, "\n")
            .to_string();
    }

    // INFO: Clean up form fields that might remain
    let field_patterns = [
        r"Nome:\s*\n",
        r"E-mail:\s*\n",
        r"País\s*\n",
        r"Cidade e País:\s*\n",
        r"Telefone:\s*\n",
        r"Mensagem:\s*\n",
    ];

    for pattern in field_patterns.iter() {
        content = Regex::new(pattern)
            .unwrap()
            .replace_all(&content, "")
            .to_string();
    }

    // INFO: Remove privacy and terms section
    content = Regex::new(r"\[Privacidade e Termos\].*\n")
        .unwrap()
        .replace_all(&content, "")
        .to_string();

    // INFO: Clean up any remaining small fragments
    content = content
        .replace("FORMULÁRIO DE CONTACTO", "")
        .replace("CONTACT FORM", "")
        .replace("Contact Form", "");

    // INFO: Clean up multiple consecutive newlines and spaces
    content = Regex::new(r"\n{3,}")
        .unwrap()
        .replace_all(&content, "\n\n")
        .to_string();
    content = Regex::new(r" {2,}")
        .unwrap()
        .replace_all(&content, " ")
        .to_string();

    // INFO: Remove empty headers
    content = Regex::new(r"###\s*###")
        .unwrap()
        .replace_all(&content, "")
        .to_string();

    // INFO: Final cleanup of empty lines at start/end
    content = content.trim().to_string();

    Ok(content)
}

fn should_remove_element(element: &ElementRef) -> bool {
    let text = element.text().collect::<String>().to_lowercase();

    // INFO: Check for specific patterns that indicate unwanted content
    let unwanted_patterns = [
        "formulario de contacto",
        "contact form",
        "newsletter",
        "subscribe",
        "cookie",
        "social media",
        "share this",
    ];

    // INFO: Check HTML classes and IDs that indicate unwanted content
    let unwanted_classes = [
        "contact-form",
        "newsletter",
        "social-share",
        "cookie-notice",
        "advertisement",
    ];

    // Check if element has unwanted classes
    if let Some(class_attr) = element.value().attr("class") {
        if unwanted_classes.iter().any(|&c| class_attr.contains(c)) {
            return true;
        }
    }

    // Check if element contains unwanted text patterns
    unwanted_patterns
        .iter()
        .any(|&pattern| text.contains(pattern))
}

fn remove_unwanted_sections(html: &str) -> Result<String> {
    let document = Html::parse_document(html);
    let mut content = html.to_string();

    // INFO: Only remove specific elements that are clearly non-content
    let unwanted_selectors = [
        "form.contact-form",
        "form.newsletter-form",
        ".social-media-buttons",
        ".cookie-notice",
        ".advertisement",
        "#contact-form",
        "iframe",
        ".share-buttons",
    ];

    for selector in unwanted_selectors.iter() {
        if let Ok(sel) = Selector::parse(selector) {
            for element in document.select(&sel) {
                if should_remove_element(&element) {
                    content = content.replace(&element.html(), "");
                }
            }
        }
    }

    Ok(content)
}

fn extract_main_content(html: &str) -> Result<String> {
    let document = Html::parse_document(html);

    // INFO: Try to find the main content container
    let main_selectors = [
        "article#main-content",
        "main",
        ".main-content",
        "#content",
        ".content",
        "article",
        "[role='main']",
        "#main",
        ".article-content",
    ];

    // INFO: First try to find a specific content container
    for selector in main_selectors.iter() {
        if let Ok(sel) = Selector::parse(selector) {
            if let Some(element) = document.select(&sel).next() {
                let content = element.html();
                if content.trim().len() > 100 {
                    return Ok(content);
                }
            }
        }
    }

    // INFO: If no specific container found, try to extract from body
    // but remove obvious non-content elements first
    if let Ok(body_sel) = Selector::parse("body") {
        if let Some(body) = document.select(&body_sel).next() {
            let mut content = body.html();

            // Remove obvious non-content elements
            let elements_to_remove = ["header", "footer", "nav", ".sidebar", "#sidebar", ".widget"];

            for selector in elements_to_remove.iter() {
                if let Ok(sel) = Selector::parse(selector) {
                    for element in document.select(&sel) {
                        content = content.replace(&element.html(), "");
                    }
                }
            }

            if content.trim().len() > 100 {
                return Ok(content);
            }
        }
    }

    Err(anyhow::anyhow!("No suitable main content found"))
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
