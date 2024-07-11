// scraper.rs
use anyhow::Result;
use reqwest::Client;

pub async fn scrape_url(url: &str, client: &Client) -> Result<String> {
    let response = client.get(url).send().await?.text().await?;
    Ok(response)
}
