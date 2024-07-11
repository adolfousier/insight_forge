// main.rs
mod chat_groq;
mod file_utils;
mod scraper;
mod faq_writer;
mod html_to_md;

use anyhow::{Context, Result};
use std::env;
use std::path::Path;
use std::fs;

#[tokio::main]
async fn main() -> Result<()> {
    dotenv::dotenv().ok();
    let groq_api_key = env::var("GROQ_API_KEY").context("GROQ_API_KEY not set")?;
    let client = reqwest::Client::new();

    // Create data directory if it doesn't exist
    fs::create_dir_all("./src/data").context("Failed to create data directory")?;

    let urls = file_utils::read_urls_from_file("./src/data/scrape_urls.txt")?;

    // Create scraped_content directory if it doesn't exist
    fs::create_dir_all("./src/data/scraped_content").context("Failed to create scraped_content directory")?;

    for (index, url) in urls.iter().enumerate() {
        let filename = file_utils::url_to_filename(url);
        let file_path = Path::new("./src/data/scraped_content").join(format!("{}.md", filename));

        if !file_path.exists() {
            println!("Scraping URL {}: {}", index + 1, url);
            let html_content = scraper::scrape_url(url, &client).await?;
            let markdown_content = html_to_md::convert_html_to_markdown(&html_content);
            file_utils::save_content_to_file(&markdown_content, &filename)?;
            println!("Saved content for URL {} to {}.md", index + 1, filename);
        } else {
            println!("File already exists for URL {}: {}", index + 1, url);
        }
    }

    // Step 2: Generate FAQs from scraped content
    let mut groq_client = chat_groq::GroqClient::new(groq_api_key);
    let content_dir = Path::new("./src/data/scraped_content");
    let mut entries: Vec<_> = fs::read_dir(content_dir)?
        .filter_map(Result::ok)
        .filter(|entry| {
            entry.path().extension().and_then(|s| s.to_str()) == Some("md")
        })
        .collect();
    entries.sort_by_key(|entry| entry.file_name());

    // Create faq directory if it doesn't exist
    fs::create_dir_all("./src/data/faq").context("Failed to create faq directory")?;

    for entry in entries {
        let path = entry.path();
        let faq_filename = format!("faq_{}", path.file_stem().unwrap().to_str().unwrap());
        let faq_path = Path::new("./src/data/faq").join(format!("{}.md", faq_filename));

        if !faq_path.exists() {
            println!("Generating FAQ for {:?}", path);
            let content = fs::read_to_string(&path)?;
            let url = file_utils::filename_to_url(&path.file_stem().unwrap().to_str().unwrap());
            match groq_client.generate_faq_groq(&content, &url).await {
                Ok(faq) => {
                    faq_writer::save_faq_to_file(&faq, &faq_filename)?;
                    println!("Saved FAQ for {} to {}.md", faq_filename, faq_filename);
                },
                Err(e) => {
                    eprintln!("Error generating FAQ for {:?}: {}", path, e);
                }
            }
        } else {
            println!("FAQ already exists for {:?}", path);
        }
    }

    Ok(())
}
