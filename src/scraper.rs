// scraper.rs
use anyhow::Result;
use reqwest::Client;
use scraper::{Html, Selector};

pub async fn scrape_url(url: &str, client: &Client) -> Result<String> {
    let response = client.get(url).send().await?.text().await?;
    let document = Html::parse_document(&response);
    let body_selector = Selector::parse("body").unwrap();
    
    if let Some(body_element) = document.select(&body_selector).next() {
        Ok(body_element.text().collect::<Vec<_>>().join(" "))
    } else {
        anyhow::bail!("Could not find body element")
    }
}
