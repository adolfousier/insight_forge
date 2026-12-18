// handlers::scraper.rs

use crate::handlers::file_utils;
use crate::handlers::pdf;
use crate::handlers::pdf_reading_blocks::{
    failed_page_block, figure_reading_block, page_marker, page_reading_block,
    text_layer_authoritative, text_only_reading_block, without_flattened_table_layers,
    without_page_marker, without_reading_labels,
};
use crate::handlers::pdf_vision::PdfVisionProcessor;
use crate::handlers::vision_client::VisionClient;
use crate::services::pdf::pdf_page_figures::{page_figures_to_read, render_figure};
use crate::services::pdf::pdf_page_graphics::figure_caption;
use crate::services::pdf::pdf_page_reading::PageReading;
use crate::services::pdf::pdf_text_sandbox::{
    DEFAULT_TIMEOUT, PageFit, PdfReading, PdfTextSandbox, fit_pages,
};
use crate::utils::environment_settings::{EnvironmentSettings, PdfExtractionMode};
use crate::utils::html_content_cleaner::{ContentCleanerConfig, clean_content};
use crate::utils::html_to_md;
use anyhow::{Context, Result};
use headless_chrome::{Browser, LaunchOptionsBuilder};
use log::{error, info, warn};
use regex::Regex;
use reqwest;
use roxmltree::{Document, NodeType};
use scraper::ElementRef;
use scraper::{Html, Selector};
use std::ffi::OsStr;
use std::future::Future;
use std::path::Path;
use std::pin::Pin;
use tokio::time::{Duration, sleep};
use url::Url;

// Type alias for the boxed future
type BoxFuture<'a, T> = Pin<Box<dyn Future<Output = T> + Send + 'a>>;

// INFO: Main entry point for scraping URLs, returns all three versions of content plus page and
// vision page counts (pages sent through the vision path; the rest were text-only)
pub async fn scrape_url(
    url: &str,
    markdown_dir: &Path,
) -> Result<(String, String, String, usize, usize)> {
    let settings = EnvironmentSettings::new();
    let parsed_url = Url::parse(url).context("Failed to parse URL")?;
    let path = parsed_url.path();

    if path.ends_with(".pdf") {
        let document_name = file_utils::url_to_filename(url);
        let (extracted_text, page_count, vision_page_count) =
            scrape_pdf_with_name(url, &document_name, &settings, markdown_dir).await?;

        // INFO: Clean for plain text version
        let clean_config = ContentCleanerConfig {
            remove_urls: true,
            preserve_newlines: true,
            max_consecutive_newlines: 2,
            normalize_unicode: true,
            min_text_length: 5,
            ..ContentCleanerConfig::default()
        };
        // INFO: The reading labels are instructions to the assessment model.
        // Every value returned here is written to disk and fetched by a reader,
        // so the document goes out without them. A table page goes out with the
        // visual reading only: its text layer is the same table flattened, and
        // the correct one is the visual reading (#10).
        let document =
            without_reading_labels(&without_flattened_table_layers(&extracted_text)).into_owned();
        let cleaned_content = clean_content(&document, &clean_config);

        // INFO: For PDF with vision extraction, use the extracted text as markdown
        let markdown_content = document.clone();

        Ok((
            document,
            cleaned_content,
            markdown_content,
            page_count,
            vision_page_count,
        ))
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

        // HTML pages count as 1 page, and no vision is involved
        Ok((main_content, cleaned_content, markdown_content, 1, 0))
    }
}

// INFO: Auto-discover sitemap URL from a root domain
// Tries /sitemap.xml, then parses /robots.txt for Sitemap: directives
pub async fn discover_sitemap_url(root_url: &str) -> Option<String> {
    let client = reqwest::Client::new();
    let parsed = Url::parse(root_url).ok()?;
    let base = format!("{}://{}", parsed.scheme(), parsed.host_str()?);

    // Try 1: /sitemap.xml
    let sitemap_xml = format!("{}/sitemap.xml", base);
    info!(" Checking for sitemap at: {}", sitemap_xml);
    if let Ok(resp) = client.get(&sitemap_xml).send().await
        && resp.status().is_success()
    {
        let content = resp.text().await.unwrap_or_default();
        if content.contains("<urlset") || content.contains("<sitemapindex") {
            info!(" Found sitemap at: {}", sitemap_xml);
            return Some(sitemap_xml);
        }
    }

    // Try 2: /robots.txt -> parse Sitemap: directives
    let robots_url = format!("{}/robots.txt", base);
    info!(" Checking robots.txt at: {}", robots_url);
    if let Ok(resp) = client.get(&robots_url).send().await
        && resp.status().is_success()
    {
        let content = resp.text().await.unwrap_or_default();
        for line in content.lines() {
            let trimmed = line.trim();
            if trimmed.to_lowercase().starts_with("sitemap:") {
                let sitemap_url = trimmed[8..].trim().to_string();
                info!(" Found sitemap in robots.txt: {}", sitemap_url);
                return Some(sitemap_url);
            }
        }
    }

    // Try 3: Common alternative sitemap names
    let alternatives = [
        "/sitemap_index.xml",
        "/sitemap-index.xml",
        "/wp-sitemap.xml",
        "/sitemap/sitemap.xml",
    ];
    for alt in &alternatives {
        let alt_url = format!("{}{}", base, alt);
        if let Ok(resp) = client.get(&alt_url).send().await
            && resp.status().is_success()
        {
            let content = resp.text().await.unwrap_or_default();
            if content.contains("<urlset") || content.contains("<sitemapindex") {
                info!(" Found sitemap at: {}", alt_url);
                return Some(alt_url);
            }
        }
    }

    info!(" No sitemap found for {}", root_url);
    None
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

        let content = response
            .text()
            .await
            .context("Failed to read sitemap content")?;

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
        if node.has_tag_name("loc")
            && node
                .first_child()
                .is_some_and(|n| n.node_type() == NodeType::Text)
            && let Some(sitemap_url) = node.text()
        {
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
                }
                Err(e) => {
                    eprintln!("  - Error processing nested sitemap {}: {}", sitemap_url, e);
                }
            }

            // Add a small delay to avoid overloading the server
            sleep(Duration::from_millis(500)).await;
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
        if node.has_tag_name("loc")
            && node
                .first_child()
                .is_some_and(|n| n.node_type() == NodeType::Text)
            && let Some(url) = node.text()
        {
            // Optional: Filter URLs based on criteria
            if !url.ends_with(".xml") && !url.ends_with(".jpg") && !url.ends_with(".png") {
                urls.push(url.to_string());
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
    if let Some(class_attr) = element.value().attr("class")
        && unwanted_classes.iter().any(|&c| class_attr.contains(c))
    {
        return true;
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
        if let Ok(sel) = Selector::parse(selector)
            && let Some(element) = document.select(&sel).next()
        {
            let content = element.html();
            if content.trim().len() > 100 {
                return Ok(content);
            }
        }
    }

    // INFO: If no specific container found, try to extract from body
    // but remove obvious non-content elements first
    if let Ok(body_sel) = Selector::parse("body")
        && let Some(body) = document.select(&body_sel).next()
    {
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

    Err(anyhow::anyhow!("No suitable main content found"))
}

// INFO: Fetches raw HTML content using headless_chrome
async fn fetch_html_content(url: &str) -> Result<String> {
    info!(" Setting up headless Chrome browser");

    // Set up browser launch options with stealth configuration
    let options = LaunchOptionsBuilder::default()
        .headless(true)
        .enable_gpu(false)
        .disable_default_args(false)
        .args(vec![
            OsStr::new("--no-sandbox"),
            OsStr::new("--disable-dev-shm-usage"),
            OsStr::new("--disable-extensions"),
            OsStr::new("--disable-setuid-sandbox"),
            OsStr::new("--disable-blink-features=AutomationControlled"),
            OsStr::new("--disable-infobars"),
            OsStr::new("--window-size=1920,1080"),
            OsStr::new("--headless=new"),
            OsStr::new("--user-agent=Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/124.0.0.0 Safari/537.36")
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
            }
            Err(_) => {
                retry_count += 1;
                error!(
                    " Failed to launch Chrome browser (attempt {}/{}):",
                    retry_count, max_retries
                );

                if retry_count >= max_retries {
                    error!(" Max retries reached. Giving up on Chrome browser launch.");
                    return Err(anyhow::anyhow!(
                        "Failed to launch Chrome browser after {} attempts",
                        max_retries
                    ));
                }

                // Wait before retrying
                info!(" Waiting 2 seconds before retry...");
                sleep(Duration::from_secs(2)).await;
            }
        }
    };

    // Create a new tab
    info!(" Creating new tab");
    let tab = browser
        .new_tab()
        .map_err(|e| anyhow::anyhow!("Failed to create new tab: {}", e))?;

    // Navigate to the URL with retry logic
    let mut nav_retries = 0;
    let max_nav_retries = 3;
    loop {
        info!(
            " Navigating to URL: {} (attempt {}/{})",
            url,
            nav_retries + 1,
            max_nav_retries
        );
        match tab.navigate_to(url) {
            Ok(_) => {
                // Wait for page to load completely
                info!(" Waiting for page to load");
                if let Err(e) = tab.wait_until_navigated() {
                    nav_retries += 1;
                    if nav_retries >= max_nav_retries {
                        return Err(anyhow::anyhow!(
                            "Failed to wait for navigation after {} attempts: {}",
                            max_nav_retries,
                            e
                        ));
                    }
                    warn!(" Navigation wait failed, retrying... ({})", e);
                    sleep(Duration::from_secs(2)).await;
                    continue;
                }
                break;
            }
            Err(e) => {
                nav_retries += 1;
                if nav_retries >= max_nav_retries {
                    return Err(anyhow::anyhow!(
                        "Failed to navigate to URL after {} attempts: {}",
                        max_nav_retries,
                        e
                    ));
                }
                warn!(" Navigation failed, retrying in 2s... ({})", e);
                sleep(Duration::from_secs(2)).await;
            }
        }
    }

    // Scroll to bottom to trigger any lazy-loaded content
    info!(" Scrolling to bottom of page");
    tab.evaluate("window.scrollTo(0, document.body.scrollHeight);", true)
        .map_err(|e| anyhow::anyhow!("Failed to scroll page: {}", e))?;

    // Wait for dynamic content to load
    info!(" Waiting for dynamic content to load");
    sleep(Duration::from_millis(1500)).await;

    // Capture the final page source
    info!(" Capturing page source");
    let page_source = tab
        .get_content()
        .map_err(|e| anyhow::anyhow!("Failed to get page content: {}", e))?;

    info!(" Successfully captured page source");
    Ok(page_source)
}

/// Which way a PDF is read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PdfPath {
    /// `VISION_EXTRACTION_ENABLED=false`: the raw text layer, exactly as it has
    /// always been read.
    RawText,
    /// Every page rendered and read by vision.
    Vision,
    /// The text layer first, vision only for a page that carries visual content.
    Hybrid,
}

/// The one place a PDF's path is decided, so that it can be pinned by tests
/// without building an [`EnvironmentSettings`], which needs the whole
/// environment to exist.
///
/// The order is the flag guarantee: vision extraction switched off keeps the
/// raw-text path whatever the mode says, and an unset or unrecognised
/// `PDF_EXTRACTION_MODE` is `Vision`, the path that has always run.
fn pdf_path(vision_enabled: bool, mode: PdfExtractionMode) -> PdfPath {
    if !vision_enabled {
        return PdfPath::RawText;
    }
    if mode.is_hybrid() {
        PdfPath::Hybrid
    } else {
        PdfPath::Vision
    }
}

// INFO: Handles PDF content extraction and cleaning, returns (content, page_count, vision_page_count)
async fn scrape_pdf_with_name(
    url: &str,
    document_name: &str,
    settings: &EnvironmentSettings,
    markdown_dir: &Path,
) -> Result<(String, usize, usize)> {
    let pdf_content = if url.starts_with("file://") {
        // Handle local file URLs
        let file_path = url.strip_prefix("file://").unwrap();
        let decoded_path = urlencoding::decode(file_path).context("Failed to decode file path")?;
        std::fs::read(&*decoded_path).context("Failed to read local PDF file")?
    } else {
        // Handle remote URLs
        let response = reqwest::get(url).await.context("Failed to fetch PDF")?;
        response
            .bytes()
            .await
            .context("Failed to read PDF content")?
            .to_vec()
    };

    match pdf_path(
        settings.vision_extraction_enabled,
        settings.pdf_extraction_mode,
    ) {
        PdfPath::Vision => process_pdf_with_vision(&pdf_content, document_name, settings).await,
        PdfPath::Hybrid => {
            process_pdf_hybrid(&pdf_content, document_name, settings, markdown_dir).await
        }
        PdfPath::RawText => {
            let text = pdf::extract_text_from_pdf(&pdf_content)?;
            // For non-vision extraction, estimate page count from PDF
            let page_count = pdf::get_pdf_page_count(&pdf_content).unwrap_or(1);
            // No vision runs on this path: every page is text-only
            Ok((text, page_count, 0))
        }
    }
}

/// Per-page clockwise rotation for the vision renders, from the same sandboxed
/// text-matrix signal the hybrid path uses. Indexed by page number - 1.
///
/// A document the sandbox cannot read, or a page it cannot measure, keeps 0:
/// the render reaches vision as it always did, sideways if it was drawn so.
async fn page_rotations(pdf_content: &[u8], total_pages: usize) -> Vec<u16> {
    let mut rotations = vec![0u16; total_pages];
    let sandbox = match PdfTextSandbox::for_this_process(DEFAULT_TIMEOUT) {
        Ok(sandbox) => sandbox,
        Err(e) => {
            warn!(
                "[PDF Vision] Could not spawn extraction for page orientation: {}",
                e
            );
            return rotations;
        }
    };
    match sandbox.extract(pdf_content).await {
        PdfReading::Read(pages) => {
            for page in pages {
                let index = page.page_number as usize;
                if index >= 1 && index <= total_pages {
                    rotations[index - 1] = page.rotation;
                }
            }
        }
        PdfReading::Unavailable(reason) => {
            warn!(
                "[PDF Vision] No text layer for page orientation, renders kept as-is: {}",
                reason
            );
        }
    }
    rotations
}

// INFO: Process PDF using vision extraction, returns (content, page_count, vision_page_count);
// every page goes through vision on this path
async fn process_pdf_with_vision(
    pdf_content: &[u8],
    document_name: &str,
    settings: &EnvironmentSettings,
) -> Result<(String, usize, usize)> {
    info!("🔍 Processing PDF with vision extraction");

    // Convert PDF pages to images with storage, with fallback handling
    let images = match PdfVisionProcessor::convert_pdf_pages_to_images_with_storage(
        pdf_content,
        document_name,
        settings,
    ) {
        Ok(images) => images,
        Err(e) => {
            warn!(
                "Primary PDF processing failed: {}. Attempting fallback method.",
                e
            );

            // Try command-line tools as fallback
            match PdfVisionProcessor::convert_pdf_with_fallback(
                pdf_content,
                document_name,
                settings,
            ) {
                Ok(fallback_images) => {
                    info!("Successfully switched to command-line tools for PDF processing");
                    fallback_images
                }
                Err(fallback_error) => {
                    error!(
                        "Both pdf2image and command-line fallback failed. pdf2image: {}. fallback: {}",
                        e, fallback_error
                    );
                    return Err(anyhow::anyhow!(
                        "Failed to process PDF with both methods: pdf2image failed with '{}', command-line fallback failed with '{}'",
                        e,
                        fallback_error
                    ));
                }
            }
        }
    };

    if images.is_empty() {
        return Err(anyhow::anyhow!("No pages found in PDF"));
    }

    // Create vision client and start document tracking
    let mut vision_client = VisionClient::new(settings.clone());
    vision_client.set_current_document(document_name.to_string());
    vision_client
        .stats
        .start_document(document_name.to_string(), images.len());

    let mut page_results = Vec::new();
    let total_pages = images.len();

    // A page drawn at a quarter turn renders sideways even with /Rotate 0. The
    // same text-matrix signal the hybrid path uses says which way; a document
    // the sandbox cannot read keeps its renders as they are.
    let rotations = page_rotations(pdf_content, total_pages).await;

    // Process each page
    for (i, image_data) in images.iter().enumerate() {
        let page_num = i + 1;

        // Turn a sideways render upright before the model reads it.
        let image_data = PdfVisionProcessor::upright_page_image(
            image_data,
            rotations.get(i).copied().unwrap_or(0),
            page_num,
        );

        // Encode image to base64
        let image_base64 = PdfVisionProcessor::encode_image_to_base64(&image_data);
        PdfVisionProcessor::log_pdf_page_info(page_num, image_data.len());

        // Send to vision API with total page count for context
        match vision_client
            .send_image_to_vision_api(image_base64, page_num, total_pages)
            .await
        {
            Ok(result) => {
                page_results.push(result);
            }
            Err(e) => {
                error!("Failed to process page {}/{}: {}", page_num, total_pages, e);
                // Push error message as placeholder and continue processing
                page_results.push(failed_page_block(page_num, total_pages, document_name));
            }
        }

        // Add small delay to avoid overwhelming the API
        if i < images.len() - 1 {
            tokio::time::sleep(Duration::from_millis(500)).await;
        }
    }

    // Finish document tracking
    vision_client.stats.finish_document();

    // Combine results
    let combined_result = vision_client.combine_vision_results(page_results);

    // Print final summary
    vision_client.stats.print_final_summary();

    // Vision mode sends every page through the vision path
    Ok((combined_result, total_pages, total_pages))
}

// INFO: Hybrid extraction: the text layer carries the words exactly, and every
// page routed to vision is also read whole. A readable layer wins on characters;
// a garbled one is dropped. Unset flag never reaches here.
// Returns (content, total_pages, vision_pages).
async fn process_pdf_hybrid(
    pdf_content: &[u8],
    document_name: &str,
    settings: &EnvironmentSettings,
    markdown_dir: &Path,
) -> Result<(String, usize, usize)> {
    info!("🔍 Processing PDF with hybrid extraction (text layer + vision)");

    // The page count the renderer would produce, so the sandbox's page
    // numbers can be trusted to line up with vision's page numbers. lopdf
    // refuses some real PDFs that render fine, so the count falls back to
    // pdfium and pdfinfo instead of killing the document (issue #3).
    let total_pages = pdf::get_pdf_page_count_with_fallback(pdf_content)?;

    // Text layer first, in the sandbox. A dead or mismatched layer degrades
    // to vision-only for the whole document, never to a hard error.
    let readings: Option<Vec<PageReading>> = match PdfTextSandbox::for_this_process(DEFAULT_TIMEOUT)
    {
        Ok(sandbox) => match sandbox.extract(pdf_content).await {
            PdfReading::Read(pages) => match fit_pages(pages, total_pages) {
                PageFit::Usable(readings) => {
                    info!(
                        "Text layer read: {}/{} pages carry text",
                        readings
                            .iter()
                            .filter(|page| !page.text.trim().is_empty())
                            .count(),
                        total_pages
                    );
                    Some(readings)
                }
                PageFit::CountMismatch {
                    extracted,
                    rendered,
                } => {
                    warn!(
                        "Text layer discarded: {} extracted pages against {} rendered pages, page numbers cannot be trusted to line up",
                        extracted, rendered
                    );
                    None
                }
                PageFit::AllBlank => {
                    info!(
                        "Text layer empty on all {} pages (raster-only document), vision only",
                        total_pages
                    );
                    None
                }
            },
            PdfReading::Unavailable(reason) => {
                info!("Text layer unavailable, vision only: {}", reason);
                None
            }
        },
        Err(e) => {
            warn!(
                "Text layer skipped: cannot locate this executable to re-exec: {}",
                e
            );
            None
        }
    };

    let mut vision_client = VisionClient::new(settings.clone());
    vision_client.set_current_document(document_name.to_string());
    vision_client
        .stats
        .start_document(document_name.to_string(), total_pages);

    let mut blocks: Vec<String> = Vec::new();
    let mut skipped = 0usize;
    let mut vision_pages = 0usize;

    for page_num in 1..=total_pages {
        let reading = readings.as_ref().and_then(|pages| pages.get(page_num - 1));

        // One marker per page, as the last thing on it. The vision client
        // stamps its own reply, so a page that never went to vision carried no
        // page number at all, and a page read figure by figure carried the same
        // number once per call. The page owns the marker now.
        let marker = page_marker(page_num, total_pages, document_name);

        // A page measured to hold nothing a visual reading could add is not
        // worth a vision call. The measurement arrives on the same read as
        // the text, so asking costs nothing.
        if let Some(page) = reading.filter(|page| page.graphics.carries_only_text(&page.text)) {
            skipped += 1;
            info!(
                "Page {}/{} carries only text ({} chars, {} path ops, {:.1}% image), vision skipped",
                page_num,
                total_pages,
                page.text.trim().chars().count(),
                page.graphics.path_ops,
                page.graphics.image_coverage * 100.0
            );
            blocks.push(format!(
                "{}\n\n{}",
                text_only_reading_block(page_num, &page.text),
                marker
            ));
            continue;
        }

        // Everything past the text-only gate goes through the vision path,
        // even when the call later fails: it still burned the attempt.
        vision_pages += 1;

        // Why the page goes to vision, logged on every page that does.
        if let Some(page) = reading
            && let Some(reason) = page.graphics.vision_reason(&page.text)
        {
            info!(
                "Page {}/{} goes to vision: {}",
                page_num, total_pages, reason
            );
        }

        // Only pages that go to vision are rendered, one at a time.
        let image = PdfVisionProcessor::render_page_on_demand(
            pdf_content,
            document_name,
            settings,
            page_num,
        )?;
        // A page drawn at a quarter turn renders sideways; turn it upright
        // before the model reads it. The text layer carries the draw direction.
        let image = PdfVisionProcessor::upright_page_image(
            &image,
            reading.map(|page| page.rotation).unwrap_or(0),
            page_num,
        );
        // A caption identifies a figure page even when its graphics counter
        // cannot see the drawing. Keep the render for inspection beside the
        // markdown; only the model's visual reading enters the chunkable text.
        if let Some(caption) = reading.and_then(|page| figure_caption(&page.text)) {
            PdfVisionProcessor::save_figure_image(
                markdown_dir,
                document_name,
                page_num,
                caption,
                &image,
            );
        }
        let image_base64 = PdfVisionProcessor::encode_image_to_base64(&image);
        let image_data_url = format!("data:image/jpeg;base64,{}", image_base64);

        // Every page sent to vision is read whole, with its text: the call uses
        // the configured full-transcription prompt. The text layer decides only
        // which reading wins on characters. A raster sheet hands authority to
        // vision (#8), a readable born-digital layer keeps it (#217/#218), and
        // garble from a font with no ToUnicode map is dropped (#4).
        let text_authoritative = text_layer_authoritative(
            reading.map(|page| page.text.as_str()),
            reading.map(|page| page.graphics).unwrap_or_default(),
        );

        match vision_client
            .send_image_to_vision_api(image_base64, page_num, total_pages)
            .await
        {
            Ok(reply) => {
                let text_layer = if text_authoritative {
                    reading.map(|page| page.text.as_str())
                } else {
                    None
                };
                let reply = without_page_marker(&reply);
                blocks.push(page_reading_block(page_num, text_layer, reply.trim_end()));

                // Embedded figures worth more detail than the page render
                // gives them are read on their own, at their own resolution.
                if let Some(page) = reading {
                    let crops = page_figures_to_read(&image_data_url, &page.layout);
                    let figures = crops.len();
                    for (figure_index, crop) in crops.into_iter().enumerate() {
                        let pdf_bytes = pdf_content.to_vec();
                        match tokio::task::spawn_blocking(move || {
                            render_figure(&pdf_bytes, page_num as u32, crop)
                        })
                        .await
                        {
                            Ok(Ok(figure_data_url)) => {
                                let figure_base64 = figure_data_url
                                    .strip_prefix("data:image/png;base64,")
                                    .unwrap_or(&figure_data_url)
                                    .to_string();
                                match vision_client
                                    .send_image_to_vision_api(figure_base64, page_num, total_pages)
                                    .await
                                {
                                    Ok(figure_text) => {
                                        let figure_text = without_page_marker(&figure_text);
                                        blocks.push(figure_reading_block(
                                            page_num,
                                            figure_index,
                                            figures,
                                            figure_text.trim_end(),
                                        ));
                                    }
                                    Err(e) => {
                                        warn!(
                                            "Figure {} of {} on page {} failed: {}",
                                            figure_index + 1,
                                            figures,
                                            page_num,
                                            e
                                        );
                                    }
                                }
                            }
                            Ok(Err(e)) => {
                                warn!(
                                    "Figure {} of {} on page {} could not be rendered: {}",
                                    figure_index + 1,
                                    figures,
                                    page_num,
                                    e
                                );
                            }
                            Err(e) => {
                                warn!("Figure render task for page {} panicked: {}", page_num, e);
                            }
                        }
                    }
                }
                // The page is finished, figures included: stamp it once, here.
                if let Some(last) = blocks.last_mut() {
                    last.push_str(&format!("\n\n{}", marker));
                }
            }
            Err(e) => {
                error!("Failed to process page {}/{}: {}", page_num, total_pages, e);
                blocks.push(failed_page_block(page_num, total_pages, document_name));
            }
        }

        if page_num < total_pages {
            tokio::time::sleep(Duration::from_millis(500)).await;
        }
    }

    vision_client.stats.finish_document();

    let combined = blocks.join("\n\n---\n\n");
    info!(
        "Hybrid processing completed: {} blocks, vision skipped on {}/{} pages",
        blocks.len(),
        skipped,
        total_pages
    );

    Ok((combined, total_pages, vision_pages))
}

#[cfg(test)]
mod pdf_extraction_mode_tests {
    // The scraper's half of the flag guarantee: with `PDF_EXTRACTION_MODE` unset
    // the branch is the one that has always run, and nothing but the value
    // `hybrid` reaches the hybrid branch.
    use super::{PdfPath, pdf_path};
    use crate::utils::environment_settings::PdfExtractionMode;

    #[test]
    fn an_unset_mode_keeps_the_vision_branch() {
        assert_eq!(
            pdf_path(true, PdfExtractionMode::parse(None)),
            PdfPath::Vision
        );
    }

    #[test]
    fn nothing_but_hybrid_reaches_the_hybrid_branch() {
        for raw in [
            None,
            Some("vision"),
            Some("hybird"),
            Some("true"),
            Some("1"),
            Some(""),
        ] {
            assert_eq!(
                pdf_path(true, PdfExtractionMode::parse(raw)),
                PdfPath::Vision,
                "{raw:?} must not reach hybrid"
            );
        }
        assert_eq!(
            pdf_path(true, PdfExtractionMode::parse(Some("hybrid"))),
            PdfPath::Hybrid
        );
    }

    #[test]
    fn vision_switched_off_keeps_the_raw_text_branch_whatever_the_mode() {
        for raw in [None, Some("vision"), Some("hybrid")] {
            assert_eq!(
                pdf_path(false, PdfExtractionMode::parse(raw)),
                PdfPath::RawText,
                "{raw:?} must not leave the raw-text path"
            );
        }
    }
}
