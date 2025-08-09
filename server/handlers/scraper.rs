// handlers::scraper.rs

use crate::handlers::pdf;
use crate::utils::html_content_cleaner::{clean_content, ContentCleanerConfig};
use crate::utils::html_to_md;
use anyhow::{Context, Result};
use regex::Regex;
use reqwest;
use scraper::ElementRef;
use scraper::{Html, Selector};
use headless_chrome::{Browser, LaunchOptionsBuilder};
use tokio::time::{sleep, Duration};
use url::Url;
use roxmltree::{Document, NodeType};
use std::future::Future;
use std::pin::Pin;
use std::ffi::OsStr;
use log::{error, info};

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

        // INFO: For PDF, create proper markdown formatting
        let markdown_content = format_pdf_as_markdown(&cleaned_content);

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
    info!(" Extracting URLs from sitemap: {}", sitemap_url);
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
                
                info!("Processing nested sitemap: {}", sitemap_url);
                match extract_urls_from_sitemap_boxed(&sitemap_url).await {
                    Ok(urls) => {
                        info!("  - Found {} URLs in nested sitemap", urls.len());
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

// INFO: Fetches raw HTML content using headless_chrome
async fn fetch_html_content(url: &str) -> Result<String> {
    info!(" Setting up headless Chrome browser");
    
    // Set up browser launch options
    let options = LaunchOptionsBuilder::default()
        .headless(true)
        .enable_gpu(false)
        .disable_default_args(false)
        .args(vec![
            OsStr::new("--no-sandbox"),
            OsStr::new("--disable-dev-shm-usage"),
            OsStr::new("--disable-extensions"),
            OsStr::new("--disable-setuid-sandbox"),
            OsStr::new("--user-agent=Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/91.0.4472.124 Safari/537.36")
        ])
        .build()
        .map_err(|e| anyhow::anyhow!("Failed to build Chrome launch options: {}", e))?;
    
    // Launch the browser with retry mechanism
    let mut retry_count = 0;
    let max_retries = 3;

    let browser = loop {
        match Browser::new(options.clone()) {
            Ok(b) => {
                info!(" Successfully launched Chrome browser");
                break b;
            },
            Err(_) => {
                retry_count += 1;
                error!(" Failed to launch Chrome browser (attempt {}/{}):", 
                         retry_count, max_retries);

                
                if retry_count >= max_retries {
                    error!(" Max retries reached. Giving up on Chrome browser launch.");
                    return Err(anyhow::anyhow!("Failed to launch Chrome browser after {} attempts", 
                                              max_retries));
                }
                
                // Wait before retrying
                info!(" Waiting 2 seconds before retry...");
                sleep(Duration::from_secs(2)).await;
            }
        }
    };

    // Create a new tab
    info!(" Creating new tab");
    let tab = browser.new_tab()
        .map_err(|e| anyhow::anyhow!("Failed to create new tab: {}", e))?;

    // Navigate to the URL
    info!(" Navigating to URL: {}", url);
    tab.navigate_to(url)
        .map_err(|e| anyhow::anyhow!("Failed to navigate to URL: {}", e))?;

    // Wait for page to load completely
    info!(" Waiting for page to load");
    tab.wait_until_navigated()
        .map_err(|e| anyhow::anyhow!("Failed to wait for navigation: {}", e))?;

    // Scroll to bottom to trigger any lazy-loaded content
    info!(" Scrolling to bottom of page");
    tab.evaluate(
        "window.scrollTo(0, document.body.scrollHeight);", 
        true
    ).map_err(|e| anyhow::anyhow!("Failed to scroll page: {}", e))?;

    // Wait for dynamic content to load
    info!(" Waiting for dynamic content to load");
    sleep(Duration::from_millis(1500)).await;

    // Capture the final page source
    info!(" Capturing page source");
    let page_source = tab.get_content()
        .map_err(|e| anyhow::anyhow!("Failed to get page content: {}", e))?;

    info!(" Successfully captured page source");
    Ok(page_source)
}

// INFO: Format PDF text content as proper markdown
fn format_pdf_as_markdown(text: &str) -> String {
    let lines: Vec<&str> = text.lines().collect();
    let mut result = Vec::new();
    
    for line in lines.iter() {
        let trimmed = line.trim();
        
        if trimmed.is_empty() {
            result.push("".to_string());
            continue;
        }
        
        // Main document title (all caps, long)
        if trimmed.len() > 20 && trimmed.chars().all(|c| c.is_uppercase() || c.is_whitespace() || c.is_numeric() || "&:,.-".contains(c)) {
            result.push(format!("\n# {}\n", trimmed));
            continue;
        }
        
        // Section headers (starts with number and colon)
        if let Some(caps) = Regex::new(r"^(\d+[.:])\s+(.+)$").unwrap().captures(trimmed) {
            result.push(format!("\n## {} {}\n", caps[1].trim(), caps[2].trim()));
            continue;
        }
        
        // Appendix headers
        if trimmed.starts_with("APPENDIX") {
            result.push(format!("\n## {}\n", trimmed));
            continue;
        }
        
        // Table headers
        if trimmed.starts_with("Table ") {
            result.push(format!("\n### {}\n", trimmed));
            continue;
        }
        
        // Regulation headers
        if trimmed.starts_with("Regulation ") {
            result.push(format!("\n### {}\n", trimmed));
            continue;
        }
        
        // Requirements (B1, B2, etc.)
        if Regex::new(r"^Requirement B\d+:").unwrap().is_match(trimmed) {
            result.push(format!("\n## {}\n", trimmed));
            continue;
        }
        
        // Convert bullet points
        if trimmed.starts_with("•") {
            result.push(format!("- {}", trimmed.trim_start_matches('•').trim()));
            continue;
        }
        
        // Regular paragraph
        result.push(trimmed.to_string());
    }
    
    // Join and clean up
    let mut final_text = result.join("\n");
    
    // Clean up excessive newlines
    final_text = Regex::new(r"\n{3,}").unwrap().replace_all(&final_text, "\n\n").to_string();
    
    final_text.trim().to_string()
}

// INFO: Handles PDF content extraction and cleaning
async fn scrape_pdf(url: &str) -> Result<String> {
    let pdf_content = if url.starts_with("file://") {
        // Handle local file URLs
        let file_path = url.strip_prefix("file://").unwrap();
        let decoded_path = urlencoding::decode(file_path)
            .context("Failed to decode file path")?;
        std::fs::read(&*decoded_path)
            .context("Failed to read local PDF file")?
    } else {
        // Handle remote URLs
        let response = reqwest::get(url).await.context("Failed to fetch PDF")?;
        response
            .bytes()
            .await
            .context("Failed to read PDF content")?
            .to_vec()
    };

    pdf::extract_text_from_pdf(&pdf_content)
}