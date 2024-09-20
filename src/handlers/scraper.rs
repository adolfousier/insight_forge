// scraper.rs
use anyhow::Result;
use lazy_static::lazy_static;
use regex::Regex;
use reqwest::Client;
use scraper::{Html, Selector};

lazy_static! {
    static ref SCRIPT_RE: Regex = Regex::new(r#"(?is)<script.*?</script>"#).unwrap();
    static ref STYLE_RE: Regex = Regex::new(r#"(?is)<style.*?</style>"#).unwrap();
    static ref COMMENT_RE: Regex = Regex::new(r#"<!--[\s\S]*?-->"#).unwrap();
    static ref WHITESPACE_RE: Regex = Regex::new(r#"\s+"#).unwrap();
    static ref PARTNERS_RE: Regex =
        Regex::new(r#"(?is)<section[^>]*class=['"]([^'"]*g_partners[^'"]*)['"]\s*>.*?</section>"#)
            .unwrap();
    static ref FOOTER_RE: Regex = Regex::new(r#"(?is)<footer.*?</footer>"#).unwrap();
    static ref TRUSTED_PARTNERS_RE: Regex =
        Regex::new(r#"(?is)Trusted by global partners[\s\S]*?(<h|\z)"#).unwrap();
    static ref DISCLAIMER_RE: Regex =
        Regex::new(r#"(?is)<div[^>]*class=['"]content dsclmr['"].*?</div>"#).unwrap();
    static ref DARK_FOOTER_RE: Regex =
        Regex::new(r#"(?is)<div[^>]*class=['"]footer dark['"].*?</div>"#).unwrap();
}

pub fn clean_html(html: &str) -> String {
    let mut cleaned = html.to_string();
    cleaned = SCRIPT_RE.replace_all(&cleaned, "").to_string();
    cleaned = STYLE_RE.replace_all(&cleaned, "").to_string();
    cleaned = COMMENT_RE.replace_all(&cleaned, "").to_string();
    cleaned = PARTNERS_RE.replace_all(&cleaned, "").to_string();
    cleaned = FOOTER_RE.replace_all(&cleaned, "").to_string();
    cleaned = TRUSTED_PARTNERS_RE.replace_all(&cleaned, "$1").to_string();
    cleaned = DISCLAIMER_RE.replace_all(&cleaned, "").to_string();
    cleaned = DARK_FOOTER_RE.replace_all(&cleaned, "").to_string();
    cleaned = WHITESPACE_RE.replace_all(cleaned.trim(), " ").to_string();
    cleaned
}

fn extract_content(html: &str) -> String {
    let document = Html::parse_document(html);

    let content_selectors = vec![
        Selector::parse("main").unwrap(),
        Selector::parse("article").unwrap(),
        Selector::parse(".content").unwrap(),
        Selector::parse("#content").unwrap(),
        Selector::parse(".main-content").unwrap(),
        Selector::parse(".page-content").unwrap(),
        Selector::parse("#main").unwrap(),
    ];

    let mut content = String::new();

    for selector in content_selectors {
        for element in document.select(&selector) {
            content.push_str(&element.html());
            content.push('\n');
        }
    }

    if content.is_empty() {
        let body_selector = Selector::parse("body").unwrap();
        if let Some(body) = document.select(&body_selector).next() {
            content = body.html();
        }
    }

    if content.is_empty() {
        html.to_string()
    } else {
        content
    }
}

pub async fn scrape_url(url: &str, client: &Client) -> Result<(String, String)> {
    let response = client.get(url).send().await?.text().await?;
    let extracted_content = extract_content(&response);
    let cleaned_html = clean_html(&extracted_content);
    Ok((response, cleaned_html))
}
