// scraper.rs
use crate::handlers::html_cleaner::clean_html;
use anyhow::Result;
use reqwest::Client;

pub async fn scrape_url(url: &str, client: &Client) -> Result<(String, String)> {
    let response = client.get(url).send().await?.text().await?;
    let cleaned_html = clean_html(&response);
    Ok((response, cleaned_html))
}
