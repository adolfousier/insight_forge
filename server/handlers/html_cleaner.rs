// clean_html.rs
use scraper::{Html, Selector};

pub fn clean_html(html: &str) -> String {
    let document = Html::parse_document(html);

    // Try to find the main content
    let selectors = [
        "article#main-content",
        "main",
        ".main-content",
        "#content",
        ".content",
        "body", // fallback to body if no specific content container is found
    ];

    for selector in selectors.iter() {
        if let Ok(sel) = Selector::parse(selector) {
            if let Some(element) = document.select(&sel).next() {
                return element.inner_html();
            }
        }
    }

    // If no main content found, return a message
    "No main content found. The page structure might be different than expected.".to_string()
}
