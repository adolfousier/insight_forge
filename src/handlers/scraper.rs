// scraper.rs
use anyhow::Result;
use lazy_static::lazy_static;
use regex::Regex;
use reqwest::Client;
use scraper::{Html, Selector};

lazy_static! {
    static ref SCRIPT_RE: Regex = Regex::new(r"(?is)<script.*?</script>").unwrap();
    static ref STYLE_RE: Regex = Regex::new(r"(?is)<style.*?</style>").unwrap();
    static ref COMMENT_RE: Regex = Regex::new(r"<!--[\s\S]*?-->").unwrap();
    static ref WHITESPACE_RE: Regex = Regex::new(r"\s+").unwrap();
}

fn clean_html(html: &str) -> String {
    let mut cleaned = html.to_string();
    cleaned = SCRIPT_RE.replace_all(&cleaned, "").to_string();
    cleaned = STYLE_RE.replace_all(&cleaned, "").to_string();
    cleaned = COMMENT_RE.replace_all(&cleaned, "").to_string();
    cleaned = WHITESPACE_RE.replace_all(cleaned.trim(), " ").to_string();
    cleaned
}

fn extract_content(html: &str) -> String {
    let document = Html::parse_document(html);

    // Try to find main content containers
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
            content.push_str(&element.inner_html());
            content.push('\n');
        }
    }

    // If no specific content is found, extract from body but exclude header and footer
    if content.is_empty() {
        let body_selector = Selector::parse("body").unwrap();
        let header_selector = Selector::parse("header").unwrap();
        let footer_selector = Selector::parse("footer").unwrap();

        if let Some(body) = document.select(&body_selector).next() {
            content = body.inner_html();

            if let Some(header) = document.select(&header_selector).next() {
                content = content.replace(&header.html(), "");
            }

            if let Some(footer) = document.select(&footer_selector).next() {
                content = content.replace(&footer.html(), "");
            }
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
