// scraper.rs
// scraper.rs
use anyhow::Result;
use lazy_static::lazy_static;
use regex::Regex;
use reqwest::Client;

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

pub async fn scrape_url(url: &str, client: &Client) -> Result<(String, String)> {
    let response = client.get(url).send().await?.text().await?;
    let cleaned_html = clean_html(&response);
    Ok((response, cleaned_html))
}
