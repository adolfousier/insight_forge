// scraper.rs
use anyhow::Result;
use reqwest::Url; 
use reqwest::Client;
use regex::Regex;
use lazy_static::lazy_static;
use headless_chrome::{Browser, LaunchOptionsBuilder};
use headless_chrome::{Browser, LaunchOptionsBuilder};
use std::time::Duration;

lazy_static! {
    static ref SCRIPT_RE: Regex = Regex::new(r"(?is)<script.*?</script>").unwrap();
    static ref STYLE_RE: Regex = Regex::new(r"(?is)<style.*?</style>").unwrap();
    static ref HEAD_RE: Regex = Regex::new(r"(?is)<head.*?</head>").unwrap();
    static ref INLINE_STYLE_RE: Regex = Regex::new(r#"\s*style\s*=\s*"[^"]*""#).unwrap();
    static ref CLASS_RE: Regex = Regex::new(r#"\s*class\s*=\s*"[^"]*""#).unwrap();
    static ref ID_RE: Regex = Regex::new(r#"\s*id\s*=\s*"[^"]*""#).unwrap();
    static ref DATA_ATTR_RE: Regex = Regex::new(r#"\s*data-[^\s>]+\s*=\s*"[^"]*""#).unwrap();
    static ref COMMENT_RE: Regex = Regex::new(r"<!--[\s\S]*?-->").unwrap();
    static ref WHITESPACE_RE: Regex = Regex::new(r"\s+").unwrap();
    static ref EMPTY_TAG_RE: Regex = Regex::new(r"<[^>]+>\s*</[^>]+>").unwrap();
}

fn clean_html(html: &str) -> String {
    let mut cleaned = html.to_string();

    // Remove script tags and their content
    cleaned = SCRIPT_RE.replace_all(&cleaned, "").to_string();

    // Remove style tags and their content
    cleaned = STYLE_RE.replace_all(&cleaned, "").to_string();

    // Remove head tag and its content
    cleaned = HEAD_RE.replace_all(&cleaned, "").to_string();

    // Remove inline styles
    cleaned = INLINE_STYLE_RE.replace_all(&cleaned, "").to_string();

    // Remove class attributes
    cleaned = CLASS_RE.replace_all(&cleaned, "").to_string();

    // Remove id attributes
    cleaned = ID_RE.replace_all(&cleaned, "").to_string();

    // Remove data-* attributes
    cleaned = DATA_ATTR_RE.replace_all(&cleaned, "").to_string();

    // Remove comments
    cleaned = COMMENT_RE.replace_all(&cleaned, "").to_string();

    // Remove empty tags
    cleaned = EMPTY_TAG_RE.replace_all(&cleaned, "").to_string();

    // Remove extra whitespace
    cleaned = WHITESPACE_RE.replace_all(&cleaned.trim(), " ").to_string();

    cleaned
}

pub async fn scrape_url(url: &str, _client: &Client) -> Result<(String, String)> {
    let browser = Browser::new(
        LaunchOptionsBuilder::default()
            .headless(true)
            .build()
            .map_err(|e| anyhow!("Failed to create browser: {}", e))?
    )?;

    let tab = browser.wait_for_initial_tab()?;

    tab.navigate_to(url)?;
    tab.wait_for_element("body")?;  // Wait for the body to ensure page is loaded
    
    // Wait a bit more to allow for any dynamic content to load
    std::thread::sleep(Duration::from_secs(5));

    let html = tab.get_content()?;
    let cleaned_html = clean_html(&html);

    Ok((html, cleaned_html))
}
