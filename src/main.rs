// main.rs
mod handlers;
mod utils;

use crate::handlers::chat_groq;
use crate::handlers::faq_writer;
use crate::handlers::file_utils;
use crate::handlers::scraper;

use anyhow::{Context, Result};
use std::env;
use std::fs;
use std::io::{self, BufRead};
use std::path::Path;
use std::time::{Duration, Instant};

fn get_user_input() -> Result<(String, usize, Vec<String>)> {
    println!("Enter name for the content directory:");
    let mut dir_name = String::new();
    io::stdin().read_line(&mut dir_name)?;
    let dir_name = dir_name.trim().to_string();

    println!("How many FAQs do you want per page?");
    let mut input = String::new();
    io::stdin().read_line(&mut input)?;
    let faq_count: usize = input.trim().parse()?;

    println!("Please paste the URLs to scrape (1 per line) or a sitemap URL.");
    println!("If providing a sitemap URL, prefix it with 'sitemap:' (e.g., 'sitemap:https://example.com/sitemap.xml')");
    println!("Enter a blank line to finish:");
    
    let mut urls = Vec::new();
    for line in io::stdin().lock().lines() {
        let line = line?;
        if line.trim().is_empty() {
            break;
        }
        urls.push(line);
    }

    Ok((dir_name, faq_count, urls))
}

fn format_duration(duration: Duration) -> String {
    let total_seconds = duration.as_secs();
    let hours = total_seconds / 3600;
    let minutes = (total_seconds % 3600) / 60;
    let seconds = total_seconds % 60;
    
    if hours > 0 {
        format!("{}h {}m {}s", hours, minutes, seconds)
    } else if minutes > 0 {
        format!("{}m {}s", minutes, seconds)
    } else {
        format!("{}s", seconds)
    }
}

#[tokio::main]
async fn main() -> Result<()> {
    dotenv::dotenv().ok();
    let groq_api_key = env::var("GROQ_API_KEY").context("GROQ_API_KEY not set")?;

    // Get user input
    let (dir_name, faq_count, raw_urls) = get_user_input()?;

    // Create base directories
    let content_base_path = Path::new("./src/data/scraped_content").join(&dir_name);
    let markdown_dir = content_base_path.join("markdown");
    let raw_text_dir = content_base_path.join("raw_text");
    let raw_dir = content_base_path.join("raw");
    let faq_dir = content_base_path.join("faq");

    for dir in &[
        &content_base_path,
        &markdown_dir,
        &raw_text_dir,
        &raw_dir,
        &faq_dir,
    ] {
        fs::create_dir_all(dir).context("Failed to create content subdirectory")?;
    }

    // Process URLs - extract from sitemap if necessary
    let mut urls_to_scrape = Vec::new();
    
    for url in raw_urls {
        if url.trim().starts_with("sitemap:") {
            let sitemap_url = url.trim()[8..].to_string(); // Remove the "sitemap:" prefix
            println!("Processing sitemap URL: {}", sitemap_url);
            
            match scraper::extract_urls_from_sitemap(&sitemap_url).await {
                Ok(sitemap_urls) => {
                    println!("Extracted {} URLs from sitemap", sitemap_urls.len());
                    urls_to_scrape.extend(sitemap_urls);
                }
                Err(e) => {
                    eprintln!("Error extracting URLs from sitemap {}: {}", sitemap_url, e);
                }
            }
        } else {
            urls_to_scrape.push(url);
        }
    }

    // Start timing the scraping process
    let scraping_start = Instant::now();
    println!("Starting to scrape {} URLs...", urls_to_scrape.len());

    // Scrape each URL
    let mut scraped_count = 0;
    let mut skipped_count = 0;

    for (index, url) in urls_to_scrape.iter().enumerate() {
        let filename = file_utils::url_to_filename(url);
        let raw_path = raw_dir.join(format!("{}_raw.md", filename));
        let raw_text_path = raw_text_dir.join(format!("{}_raw_text.md", filename));
        let markdown_path = markdown_dir.join(format!("{}.md", filename));

        if !raw_path.exists() || !raw_text_path.exists() || !markdown_path.exists() {
            println!("Scraping URL {}/{}: {}", index + 1, urls_to_scrape.len(), url);

            let (raw_content, raw_text_content, markdown_content) =
                scraper::scrape_url(url).await?;

            fs::write(&raw_path, &raw_content)?;
            fs::write(&raw_text_path, &raw_text_content)?;
            fs::write(&markdown_path, &markdown_content)?;

            println!(
                "Saved content for URL {} to {:?}, {:?}, and {:?}",
                index + 1,
                raw_path,
                raw_text_path,
                markdown_path
            );
            
            scraped_count += 1;
        } else {
            println!("Files already exist for URL {}/{}: {}", index + 1, urls_to_scrape.len(), url);
            skipped_count += 1;
        }
    }

    // Calculate and display scraping time
    let scraping_duration = scraping_start.elapsed();
    let formatted_duration = format_duration(scraping_duration);
    
    println!("\n----- Scraping Summary -----");
    println!("Total URLs: {}", urls_to_scrape.len());
    println!("Scraped: {}", scraped_count);
    println!("Skipped (already existed): {}", skipped_count);
    println!("Total scraping time: {}", formatted_duration);
    println!("---------------------------\n");

    // Generate FAQs from scraped content
    println!("Starting FAQ generation process...");
    let mut groq_client = chat_groq::GroqClient::new(groq_api_key, faq_count);

    let entries: Vec<_> = fs::read_dir(&markdown_dir)?
        .filter_map(Result::ok)
        .filter(|entry| entry.path().extension().and_then(|s| s.to_str()) == Some("md"))
        .collect();

    for entry in entries {
        let path = entry.path();
        let filename_without_ext = path.file_stem().unwrap().to_str().unwrap();
        let faq_filename = format!("faq_{}.md", filename_without_ext);
        let faq_path = faq_dir.join(&faq_filename);

        if !faq_path.exists() {
            println!("Generating FAQ for {:?}", path);
            let content = fs::read_to_string(&path)?;
            let url = file_utils::filename_to_url(filename_without_ext);

            match groq_client.generate_faq_groq(&content, &url).await {
                Ok(faq) => {
                    faq_writer::save_faq_to_file(&faq, &faq_path)?;
                    println!("Saved FAQ for {} to {:?}", filename_without_ext, faq_path);
                }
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