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
use roxmltree::{Document, NodeType};
use std::future::Future;
use std::pin::Pin;

use crate::utils::environment_settings::EnvironmentSettings;

// Type alias for the boxed future
type BoxFuture<'a, T> = Pin<Box<dyn Future<Output = T> + Send + 'a>>;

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

// INFO: Extract URLs from a sitemap XML file or sitemap index
pub async fn extract_urls_from_sitemap(sitemap_url: &str) -> Result<Vec<String>> {
    println!("[INFO] Extracting URLs from sitemap: {}", sitemap_url);
    extract_urls_from_sitemap_boxed(sitemap_url).await
}

// Boxed version to handle recursion
fn extract_urls_from_sitemap_boxed<'a>(sitemap_url: &'a str) -> BoxFuture<'a, Result<Vec<String>>> {
    Box::pin(async move {
        let client = reqwest::Client::new();
        let response = client.get(sitemap_url)
            .header("User-Agent", "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/91.0.4472.124 Safari/537.36")
            .send()
            .await
            .context("Failed to fetch sitemap")?;
        
        let content = response.text().await.context("Failed to read sitemap content")?;
        
        // INFO: Check if this is a sitemap index (which contains links to other sitemaps)
        if content.contains("<sitemapindex") {
            return extract_urls_from_sitemap_index(&content, sitemap_url).await;
        }
        
        // Regular sitemap
        extract_urls_from_sitemap_content(&content)
    })
}

// INFO: Process sitemap index files (which contain references to other sitemaps)
async fn extract_urls_from_sitemap_index(content: &str, base_url: &str) -> Result<Vec<String>> {
    let doc = Document::parse(content).context("Failed to parse sitemap index XML")?;
    let mut all_urls = Vec::new();
    let base_parsed = Url::parse(base_url).ok();
    
    // Find all sitemap locations
    for node in doc.descendants() {
        if node.has_tag_name("loc") && node.first_child().map_or(false, |n| n.node_type() == NodeType::Text) {
            if let Some(sitemap_url) = node.text() {
                let sitemap_url = if let Some(base) = &base_parsed {
                    if !sitemap_url.starts_with("http") {
                        match base.join(sitemap_url) {
                            Ok(full_url) => full_url.as_str().to_string(),
                            Err(_) => sitemap_url.to_string(),
                        }
                    } else {
                        sitemap_url.to_string()
                    }
                } else {
                    sitemap_url.to_string()
                };
                
                println!("Processing nested sitemap: {}", sitemap_url);
                match extract_urls_from_sitemap_boxed(&sitemap_url).await {
                    Ok(urls) => {
                        println!("  - Found {} URLs in nested sitemap", urls.len());
                        all_urls.extend(urls);
                    },
                    Err(e) => {
                        eprintln!("  - Error processing nested sitemap {}: {}", sitemap_url, e);
                    }
                }
                
                // Add a small delay to avoid overloading the server
                sleep(Duration::from_millis(500)).await;
            }
        }
    }
    
    Ok(all_urls)
}

// INFO: Extract URLs from a standard sitemap
fn extract_urls_from_sitemap_content(content: &str) -> Result<Vec<String>> {
    let doc = Document::parse(content).context("Failed to parse sitemap XML")?;
    let mut urls = Vec::new();
    
    // Find all URL locations
    for node in doc.descendants() {
        if node.has_tag_name("loc") && node.first_child().map_or(false, |n| n.node_type() == NodeType::Text) {
            if let Some(url) = node.text() {
                // Optional: Filter URLs based on criteria
                if !url.ends_with(".xml") && !url.ends_with(".jpg") && !url.ends_with(".png") {
                    urls.push(url.to_string());
                }
            }
        }
    }
    
    Ok(urls)
}

// INFO: Less aggressive cleaning for markdown version
fn remove_unwanted_sections_for_markdown(html: &str) -> Result<String> {
    let document = Html::parse_document(html);
    let mut content = html.to_string();

    // INFO: Keep all existing successful cleaning patterns
    let unwanted_selectors = [
        // Contact forms
        "form.contact-form",
        "form.newsletter-form",
        "form[id*='contact']",
        "form[class*='contact']",
        "div[id*='contact']",
        "div[class*='contact']",
        "section[id*='contact']",
        "section[class*='contact']",
        // Footer and social
        ".footer",
        "#footer",
        "footer",
        ".social-links",
        "[class*='social-media']",
        "[id*='social-media']",
        // Other elements
        "iframe",
        ".share-buttons",
        ".cookie-notice",
        ".advertisement",
    ];

    for selector in unwanted_selectors.iter() {
        if let Ok(sel) = Selector::parse(selector) {
            for element in document.select(&sel) {
                content = content.replace(&element.html(), "");
            }
        }
    }

    // INFO: Clean script-related content
    content = Regex::new(r"(?is)<script[^>]*>.*?</script>")
        .unwrap()
        .replace_all(&content, "")
        .to_string();
    content = Regex::new(r"(?is)<style[^>]*>.*?</style>")
        .unwrap()
        .replace_all(&content, "")
        .to_string();
    content = Regex::new(r#"(?is)\s*on\w+\s*=\s*("[^"]*"|'[^']*')"#)
        .unwrap()
        .replace_all(&content, "")
        .to_string();

    // INFO: Clean markdown patterns
    let markdown_patterns = [
        r"###\s*CONTACTO\s*\|\s*CONTACT\s*FORM\s*###",
        r"###\s*Contact:\s*\+\d+.*###",
        r"###\s*\[.*@.*\]\(mailto:.*\)\s*###",
        r"###\s*Rua.*###",
        r"###\s*\d{4}-\d{3}.*###",
        r"######\s*Follow us.*######",
        r"Nome:\s*\n",
        r"E-mail:\s*\n",
        r"Cidade e País:\s*\n",
        r"País\s*\n",
        r"Telefone:\s*\n",
        r"Mensagem:\s*\n",
        r"©\s*\d{4}\s*\n",
        r"\[Privacidade e Termos\].*\n",
        r"Share by:\s*\n",
        r"×\s*\n",
    ];

    for pattern in markdown_patterns.iter() {
        content = Regex::new(pattern)
            .unwrap()
            .replace_all(&content, "")
            .to_string();
    }

    // INFO: Finally, aggressively truncate at contact form
    if let Some(idx) = content.find("### CONTACTO |") {
        content = content[..idx].trim().to_string();
    }

    // INFO: Final cleanup
    content = Regex::new(r"\n{3,}")
        .unwrap()
        .replace_all(&content, "\n\n")
        .to_string();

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
        "args": [
            "--user-agent=Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/91.0.4472.124 Safari/537.36",
            "--headless",
            "--disable-gpu",
            "--no-sandbox",
            "--disable-dev-shm-usage",
            "--disable-extensions",
            "--disable-setuid-sandbox"
        ]
    }))?;

    // INFO: Set up the WebDriver with the modified capabilities
    // Use EnvironmentSettings instead of direct env vars
    let env_settings = EnvironmentSettings::new();
    
    // Try multiple detection methods for Docker environment
    let container_name = env_settings.container_name.is_empty();
    let autonomous_browser = env_settings.autonomous_browser_container_name.is_empty();
    let cgroup_file_exists = std::path::Path::new("/proc/1/cgroup").exists();
    
    // If any Docker detection method succeeds, use the chromedriver service name
    let is_container = !container_name || !autonomous_browser || cgroup_file_exists;
    
    let webdriver_url = if is_container {
        println!("[INFO] Docker environment detected. Using chromedriver service.");
        println!("[INFO] Container name exists: {}", !container_name);
        println!("[INFO] Autonomous browser exists: {}", !autonomous_browser);
        println!("[INFO] Cgroup file exists: {}", cgroup_file_exists);
        "http://chromedriver:9515"
    } else {
        println!("[INFO] Running in local development. Using localhost.");
        "http://localhost:9515"
    };
    
    println!("[INFO] Connecting to WebDriver at: {}", webdriver_url);
    
    // Try to connect with a retry mechanism
    let mut retry_count = 0;
    let max_retries = 3;
    let mut last_error = None;
    
    let driver = loop {
        match WebDriver::new(webdriver_url, caps.clone()).await {
            Ok(d) => {
                println!("[INFO] Successfully connected to WebDriver");
                break d;
            },
            Err(e) => {
                retry_count += 1;
                println!("[ERROR] Failed to connect to WebDriver (attempt {}/{}): {}", 
                         retry_count, max_retries, e);
                last_error = Some(e);
                
                if retry_count >= max_retries {
                    println!("[ERROR] Max retries reached. Giving up on WebDriver connection.");
                    return Err(anyhow::anyhow!("Failed to create WebDriver after {} attempts: {}", 
                                              max_retries, last_error.unwrap()));
                }
                
                // Wait before retrying
                println!("[INFO] Waiting 2 seconds before retry...");
                sleep(Duration::from_secs(2)).await;
            }
        }
    };

    // Continue with the rest of the function
    // INFO: Navigate to the URL and wait for load
    println!("[INFO] Navigating to URL: {}", url);
    match driver.goto(url).await {
        Ok(_) => println!("[INFO] Successfully navigated to URL"),
        Err(e) => println!("[ERROR] Failed to navigate to URL: {}", e)
    };

    // INFO: Ensure body is loaded before proceeding
    println!("[INFO] Looking for body element");
    match driver.find(By::Css("body")).await {
        Ok(_) => println!("[INFO] Found body element successfully"),
        Err(e) => println!("[ERROR] Failed to find body element: {}", e)
    };

    // INFO: Scroll to bottom to trigger any lazy-loaded content
    println!("[INFO] Scrolling to bottom of page");
    let js = "window.scrollTo(0, document.body.scrollHeight)";
    let args = vec![];
    match driver.execute(js, args).await {
        Ok(_) => println!("[INFO] Successfully executed scroll script"),
        Err(e) => println!("[ERROR] Failed to execute scroll script: {}", e)
    };

    // INFO: Wait for dynamic content to load
    println!("[INFO] Waiting for dynamic content to load");
    sleep(Duration::from_millis(1500)).await;

    // INFO: Capture the final page source
    println!("[INFO] Capturing page source");
    let page_source = match driver.source().await {
        Ok(source) => {
            println!("[INFO] Successfully captured page source");
            source
        },
        Err(e) => {
            println!("[ERROR] Failed to capture page source: {}", e);
            return Err(anyhow::anyhow!("Failed to get page source: {}", e));
        }
    };

    // INFO: Clean up WebDriver instance
    println!("[INFO] Quitting WebDriver");
    if let Err(e) = driver.quit().await {
        println!("[ERROR] Failed to quit WebDriver: {}", e);
    } else {
        println!("[INFO] Successfully quit WebDriver");
    }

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