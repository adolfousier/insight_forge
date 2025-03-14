mod api;
mod handlers;
mod utils;

use crate::api::security::auth::route::ApiKey;
use crate::handlers::chat_neura;
use crate::handlers::faq_writer;
use crate::handlers::file_utils;
use crate::handlers::scraper;
use crate::utils::environment_settings::EnvironmentSettings;
use crate::handlers::user_input::get_user_input; 
use crate::utils::format_duration::format_duration;
use crate::api::init_routes;

use actix_web::{App, HttpServer, HttpResponse};
use actix_web::web::Data;
use anyhow::{Context, Result};
use std::fs;

use std::path::Path;
use std::time::Instant;

#[tokio::main]
async fn main() -> Result<()> {
    dotenv::dotenv().ok();

    // Initialize our centralized environment settings.
    let env_settings = EnvironmentSettings::new();
    
    if env_settings.mode == "api" {
        // Start the Actix-web API server.
        let bind_address = format!("127.0.0.1:{}", env_settings.port);
        println!("Starting API server at http://{}", bind_address);
        
        HttpServer::new(move || {
            App::new()
                // Make environment settings available to your handlers if needed.
                .app_data(Data::new(env_settings.clone()))
                // Apply your ApiKey middleware to secure your endpoints.
                .wrap(ApiKey)
                // Register your API endpoints (including /scrape/urls) via init_routes.
                .configure(init_routes::init_routes)
        })
        .bind(bind_address)?
        .run()
        .await?;
        
        Ok(())
    } else {
        // CLI Mode: Continue with your scraping logic.
        // Get user input from the CLI.
        let (dir_name, faq_count, raw_urls) = get_user_input()?;

        // Create base directories.
        let content_base_path = Path::new("./src/data/scraped_content").join(&dir_name);
        let markdown_dir = content_base_path.join("markdown");
        let cleaned_dir = content_base_path.join("cleaned");
        let full_dir = content_base_path.join("full");

        // Create required directories.
        let required_dirs = vec![
            &content_base_path,
            &markdown_dir,
            &cleaned_dir,
            &full_dir,
        ];

        for dir in &required_dirs {
            fs::create_dir_all(dir).context("Failed to create content subdirectory")?;
        }

        // Create FAQ directory only if enabled.
        let faq_dir = content_base_path.join("faq");
        if env_settings.faq_enabled {
            fs::create_dir_all(&faq_dir).context("Failed to create FAQ directory")?;
        }

        // Process URLs—extract from sitemap if necessary.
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

        // Start timing the scraping process.
        let scraping_start = Instant::now();
        println!("Starting to scrape {} URLs...", urls_to_scrape.len());

        // Scrape each URL.
        let mut scraped_count = 0;
        let mut skipped_count = 0;

        for (index, url) in urls_to_scrape.iter().enumerate() {
            let filename = file_utils::url_to_filename(url);
            let full_path = full_dir.join(format!("{}_full.md", filename));
            let cleaned_path = cleaned_dir.join(format!("{}_cleaned.md", filename));
            let markdown_path = markdown_dir.join(format!("{}.md", filename));

            if !full_path.exists() || !cleaned_path.exists() || !markdown_path.exists() {
                println!("Scraping URL {}/{}: {}", index + 1, urls_to_scrape.len(), url);

                let (full_content, cleaned_content, markdown_content) =
                    scraper::scrape_url(url).await?;

                fs::write(&full_path, &full_content)?;
                fs::write(&cleaned_path, &cleaned_content)?;
                fs::write(&markdown_path, &markdown_content)?;

                println!(
                    "Saved content for URL {} to {:?}, {:?}, and {:?}",
                    index + 1,
                    full_path,
                    cleaned_path,
                    markdown_path
                );

                scraped_count += 1;
            } else {
                println!("Files already exist for URL {}/{}: {}", index + 1, urls_to_scrape.len(), url);
                skipped_count += 1;
            }
        }

        // Calculate and display the scraping time.
        let scraping_duration = scraping_start.elapsed();
        let formatted_duration = format_duration(scraping_duration);

        println!("\n----- Scraping Summary -----");
        println!("Total URLs: {}", urls_to_scrape.len());
        println!("Scraped: {}", scraped_count);
        println!("Skipped (already existed): {}", skipped_count);
        println!("Total scraping time: {}", formatted_duration);
        println!("---------------------------\n");

        // Generate FAQs only if enabled.
        if env_settings.faq_enabled {
            println!("Starting FAQ generation process...");
            
            // Fix the NeuraClient initialization in the main file
            let mut neura_client = match chat_neura::NeuraClient::new(env_settings.neura_api_key.clone()) {
                Ok(client) => client.with_faq_count(faq_count),
                Err(e) => return HttpResponse::InternalServerError().json(format!("Failed to create NeuraClient: {}", e)),
            };

            let entries = fs::read_dir(&markdown_dir).context("Failed to read markdown directory")?;

            for entry in entries {
                let entry = entry?;
                let path = entry.path();

                let filename_without_ext = path.file_stem()
                    .and_then(|s| s.to_str())
                    .context("Failed to get filename from path")?;

                let faq_filename = format!("faq_{}.md", filename_without_ext);
                let faq_path = faq_dir.join(faq_filename);

                if !faq_path.exists() {
                    println!("Generating FAQ for {:?}", path);
                    let content = fs::read_to_string(&path).context("Failed to read file")?;

                    let url = file_utils::filename_to_url(filename_without_ext);

                    let faq = neura_client.generate_faq_neura(&content, &url).await.context("Failed to generate FAQ")?;

                    faq_writer::save_faq_to_file(&faq, &faq_path).context("Failed to save FAQ file")?;
                    println!("Saved FAQ for {} to {:?}", filename_without_ext, faq_path);
                } else {
                    println!("FAQ already exists for {:?}", path);
                }
            }
        } else {
            println!("FAQ generation is disabled. Skipping FAQ creation.");
        }

        Ok(())
    }
}