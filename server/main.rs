// Insight Forge | main.rs
mod api;
mod handlers;
mod services;
mod utils;

use crate::api::init_routes;
use crate::api::security::auth::route::ApiKey;
use crate::handlers::chat_groq;
use crate::handlers::faq_writer;
use crate::handlers::file_utils;
use crate::handlers::scraper;
use crate::handlers::user_input::get_user_input;
use crate::services::pdf::pdf_text_sandbox;
use crate::utils::environment_settings::EnvironmentSettings;
use crate::utils::format_duration::format_duration;

use actix_cors::Cors;
use actix_web::http::header::HeaderName;
use actix_web::web::Data;
use actix_web::{App, HttpServer};
use anyhow::{Context, Result};
use log::{debug, error, info, warn};
use std::fs;
use std::io::{self, Write};

use std::path::Path;
use std::time::Instant;

#[tokio::main]
async fn main() -> Result<()> {
    // PDF text extraction runs in a child process, and the child is this same
    // binary re-execed with a reserved argv (see `services::pdf::pdf_text_sandbox`
    // for why it cannot run in-process). This has to be the first thing `main`
    // does: the child's stdout carries its result, and the console appender
    // `server/log4rs.yaml` installs further down writes to stdout.
    if std::env::args().nth(1).as_deref() == Some(pdf_text_sandbox::EXTRACT_ARG) {
        pdf_text_sandbox::run_extract_child();
    }
    // Two more child modes for the same boundary (#432): the pdftotext
    // fallback for a file pdf-extract dies on, and the graphics-only
    // measurement for a document whose text layer died entirely.
    if std::env::args().nth(1).as_deref() == Some(pdf_text_sandbox::EXTRACT_FALLBACK_ARG) {
        pdf_text_sandbox::run_extract_pdftotext_child();
    }
    if std::env::args().nth(1).as_deref() == Some(pdf_text_sandbox::EXTRACT_GRAPHICS_ARG) {
        pdf_text_sandbox::run_extract_graphics_child();
    }

    dotenvy::dotenv().ok();

    let log_dir = Path::new("server/data/logs");
    std::fs::create_dir_all(log_dir)?;
    log4rs::init_file("server/log4rs.yaml", Default::default())
        .map_err(|e| std::io::Error::other(e.to_string()))?;

    // Initialize our centralized environment settings.
    let env_settings = EnvironmentSettings::new();

    // Said once at startup: whether hybrid extraction is live is otherwise
    // invisible until the first PDF is read.
    info!(
        "PDF extraction mode: {:?} (vision extraction {})",
        env_settings.pdf_extraction_mode, env_settings.vision_extraction_enabled
    );

    // CLI OR API HANDLING
    if env_settings.mode == "api" {
        // Start the Actix‑web API server.
        let bind_address = format!("0.0.0.0:{}", env_settings.app_port);
        info!("Starting API server at http://{}", bind_address);

        // Extract the allowed origin from settings
        let allowed_origin = env_settings.if_ui_base_url.clone();
        info!("Primary allowed CORS origin: {}", allowed_origin);

        let openai_compatible_api_url_origin = env_settings.openai_compatible_api_url.clone();
        info!(
            "Secondary allowed CORS origin: {}",
            openai_compatible_api_url_origin
        );

        HttpServer::new(move || {
            // Clone the allowed_origin for use in the closure
            let allowed_origin = env_settings.if_ui_base_url.clone();
            let openai_compatible_api_url = env_settings.openai_compatible_api_url.clone();
            // Create a CORS middleware using the allowed_origin_fn approach
            // This is more flexible and reliable than the individual allowed_origin method
            let cors = Cors::default()
                .allowed_origin_fn(move |origin, _req_head| {
                    let origin_str = origin.as_bytes();
                    let allowed_origin_bytes = allowed_origin.as_bytes();
                    let openai_compatible_api_url_bytes = openai_compatible_api_url.as_bytes();
                    let localhost_bytes = b"http://localhost:3000";

                    // Log the incoming origin for debugging
                    if let Ok(origin_text) = std::str::from_utf8(origin_str) {
                        debug!("Received request from origin: {}", origin_text);
                    }

                    // Check if the origin matches any of our allowed origins
                    let is_allowed = origin_str == allowed_origin_bytes
                        || origin_str == openai_compatible_api_url_bytes
                        || origin_str == localhost_bytes;

                    if is_allowed {
                        debug!(
                            "CORS: Allowing origin: {:?}",
                            std::str::from_utf8(origin_str).unwrap_or("invalid UTF-8")
                        );
                    } else {
                        debug!(
                            "CORS: Blocking origin: {:?}",
                            std::str::from_utf8(origin_str).unwrap_or("invalid UTF-8")
                        );
                    }

                    is_allowed
                })
                .allowed_methods(vec!["GET", "POST", "PUT", "DELETE", "OPTIONS"])
                .allowed_headers(vec![
                    HeaderName::from_static("authorization"),
                    HeaderName::from_static("accept"),
                    HeaderName::from_static("content-type"),
                    HeaderName::from_static("x-requested-with"),
                ])
                .expose_headers(vec![
                    HeaderName::from_static("content-length"),
                    HeaderName::from_static("content-type"),
                ])
                .supports_credentials()
                .max_age(3600);

            info!("CORS configuration initialized");

            App::new()
                .app_data(Data::new(env_settings.clone()))
                .wrap(cors)
                .wrap(ApiKey)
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
        let content_base_path = Path::new("./server/data/scrape_content").join(&dir_name);
        let markdown_dir = content_base_path.join("structured_markdown");
        let cleaned_dir = content_base_path.join("raw_text_cleaned");
        let full_dir = content_base_path.join("raw_html");

        // Create required directories.
        let required_dirs = vec![&content_base_path, &markdown_dir, &cleaned_dir, &full_dir];

        for dir in &required_dirs {
            fs::create_dir_all(dir).context("Failed to create content subdirectory")?;
        }

        // Create FAQ directory only if enabled.
        let faq_dir = content_base_path.join("faq");
        if env_settings.faq_enabled {
            fs::create_dir_all(&faq_dir).context("Failed to create FAQ directory")?;
        }

        // Process URLs—auto-discover sitemap if single URL provided
        let mut urls_to_scrape = Vec::new();

        if raw_urls.len() == 1 {
            let url = raw_urls[0].trim().to_string();
            if let Some(sitemap_url) = url.strip_prefix("sitemap:") {
                info!("Processing sitemap URL: {}", sitemap_url);
                match scraper::extract_urls_from_sitemap(sitemap_url).await {
                    Ok(sitemap_urls) => {
                        info!("Extracted {} URLs from sitemap", sitemap_urls.len());
                        urls_to_scrape.extend(sitemap_urls);
                    }
                    Err(e) => error!("Error extracting URLs from sitemap {}: {}", sitemap_url, e),
                }
            } else {
                // Try to discover sitemap automatically
                info!("Checking for sitemap at: {}", url);
                if let Some(sitemap_url) = scraper::discover_sitemap_url(&url).await {
                    match scraper::extract_urls_from_sitemap(&sitemap_url).await {
                        Ok(sitemap_urls) => {
                            println!("\n🗺️ Found sitemap at: {}", sitemap_url);
                            println!("📊 Contains {} URLs.", sitemap_urls.len());
                            println!("First 5 URLs:");
                            for u in sitemap_urls.iter().take(5) {
                                println!("  - {}", u);
                            }
                            if sitemap_urls.len() > 5 {
                                println!("  ... and {} more", sitemap_urls.len() - 5);
                            }
                            print!(
                                "\nScrape all {} URLs from sitemap? (y/N): ",
                                sitemap_urls.len()
                            );
                            io::stdout().flush().unwrap();
                            let mut confirm = String::new();
                            io::stdin().read_line(&mut confirm).unwrap();

                            if confirm.trim().to_lowercase() == "y" {
                                info!(
                                    "User confirmed. Scraping all {} URLs from sitemap.",
                                    sitemap_urls.len()
                                );
                                urls_to_scrape.extend(sitemap_urls);
                            } else {
                                info!("User declined. Scraping only the single URL: {}", url);
                                urls_to_scrape.push(url);
                            }
                        }
                        Err(e) => {
                            warn!("Failed to extract URLs from discovered sitemap: {}", e);
                            urls_to_scrape.push(url);
                        }
                    }
                } else {
                    urls_to_scrape.push(url);
                }
            }
        } else {
            // Multiple URLs: process normally
            for url in raw_urls {
                if let Some(sitemap_url) = url.trim().strip_prefix("sitemap:") {
                    info!("Processing sitemap URL: {}", sitemap_url);
                    match scraper::extract_urls_from_sitemap(sitemap_url).await {
                        Ok(sitemap_urls) => {
                            info!("Extracted {} URLs from sitemap", sitemap_urls.len());
                            urls_to_scrape.extend(sitemap_urls);
                        }
                        Err(e) => {
                            error!("Error extracting URLs from sitemap {}: {}", sitemap_url, e)
                        }
                    }
                } else {
                    urls_to_scrape.push(url);
                }
            }
        }

        // Start timing the scraping process.
        let scraping_start = Instant::now();
        info!("Starting to scrape {} URLs...", urls_to_scrape.len());

        // Scrape each URL.
        let mut scraped_count = 0;
        let mut skipped_urls: Vec<String> = Vec::new();
        let mut total_pages_processed: usize = 0;
        let mut total_vision_pages: usize = 0;
        let mut failed_urls: Vec<(String, String)> = Vec::new();

        for (index, url) in urls_to_scrape.iter().enumerate() {
            let filename = file_utils::url_to_filename(url);
            let full_path = full_dir.join(format!("{}.md", filename));
            let cleaned_path = cleaned_dir.join(format!("{}.md", filename));
            let markdown_path = markdown_dir.join(format!("{}.md", filename));

            if !full_path.exists() || !cleaned_path.exists() || !markdown_path.exists() {
                info!(
                    "Scraping URL {}/{}: {}",
                    index + 1,
                    urls_to_scrape.len(),
                    url
                );

                match scraper::scrape_url(url, &markdown_dir).await {
                    Ok((
                        full_content,
                        cleaned_content,
                        markdown_content,
                        page_count,
                        vision_page_count,
                    )) => {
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
                        total_pages_processed += page_count;
                        total_vision_pages += vision_page_count;
                    }
                    Err(e) => {
                        // One unreadable URL must not eat the rest of the
                        // batch: log it with the full cause chain, collect
                        // it, and move on (issue #3).
                        error!(
                            "Failed to scrape URL {}/{} ({}): {:#}",
                            index + 1,
                            urls_to_scrape.len(),
                            url,
                            e
                        );
                        failed_urls.push((url.clone(), format!("{e:#}")));
                    }
                }
            } else {
                info!(
                    "Files already exist for URL {}/{}: {}",
                    index + 1,
                    urls_to_scrape.len(),
                    url
                );
                skipped_urls.push(url.clone());
            }
        }

        // Calculate and display the scraping time.
        let scraping_duration = scraping_start.elapsed();
        let formatted_duration = format_duration(scraping_duration);

        info!("\n----- Scraping Summary -----");
        info!("Total URLs: {}", urls_to_scrape.len());
        info!("Scraped: {}", scraped_count);
        info!("Skipped (already existed): {}", skipped_urls.len());
        info!("Failed: {}", failed_urls.len());
        info!("📄 Total pages processed: {}", total_pages_processed);
        info!("👁️ Pages via vision: {}", total_vision_pages);
        info!(
            "📝 Pages text-only (vision skipped): {}",
            total_pages_processed.saturating_sub(total_vision_pages)
        );
        info!("Total scraping time: {}", formatted_duration);
        info!("---------------------------\n");

        // A bare skip count is useless feedback: it says how many were left
        // untouched but never which. Name them here, next to the totals, so
        // the operator does not have to scroll back through the whole batch.
        for line in skipped_summary_lines(&skipped_urls, urls_to_scrape.len()) {
            info!("{}", line);
        }

        // The batch survived, but the failures must not disappear either:
        // list every lost URL with its cause, then exit nonzero so a rerun
        // can target exactly what is missing.
        if !failed_urls.is_empty() {
            error!(
                "----- Failed URLs ({} of {}) -----",
                failed_urls.len(),
                urls_to_scrape.len()
            );
            for (url, cause) in &failed_urls {
                error!("{}: {}", url, cause);
            }
            return Err(anyhow::anyhow!(
                "{} of {} URLs failed to scrape; see the failed URL list above",
                failed_urls.len(),
                urls_to_scrape.len()
            ));
        }

        // Generate FAQs only if enabled.
        if env_settings.faq_enabled {
            info!("Starting FAQ generation process...");
            let mut groq_client =
                chat_groq::GroqClient::new(env_settings.groq_api_key.clone(), faq_count);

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
                    info!("Generating FAQ for {:?}", path);
                    let content = fs::read_to_string(&path)?;
                    let url = file_utils::filename_to_url(filename_without_ext);

                    match groq_client.generate_faq_groq(&content, &url).await {
                        Ok(faq) => {
                            faq_writer::save_faq_to_file(&faq, &faq_path)?;
                            info!("Saved FAQ for {} to {:?}", filename_without_ext, faq_path);
                        }
                        Err(e) => {
                            error!("Error generating FAQ for {:?}: {}", path, e);
                        }
                    }
                } else {
                    warn!("FAQ already exists for {:?}", path);
                }
            }
        } else {
            warn!("FAQ generation is disabled. Skipping FAQ creation.");
        }

        Ok(())
    }
}

/// Builds the skipped-file block for the scraping summary.
///
/// Returns no lines when nothing was skipped, so a clean batch stays quiet.
/// Otherwise the header carries both counts and every skipped URL is named.
fn skipped_summary_lines(skipped: &[String], total: usize) -> Vec<String> {
    if skipped.is_empty() {
        return Vec::new();
    }
    let mut lines = vec![format!(
        "----- Skipped URLs, already existed ({} of {}) -----",
        skipped.len(),
        total
    )];
    lines.extend(skipped.iter().cloned());
    lines
}

#[cfg(test)]
mod tests {
    use super::skipped_summary_lines;

    const BASE: &str = "file:///Users/adolfousierstudio/Downloads/reg-libraries/A/";

    fn skipped(names: &[&str]) -> Vec<String> {
        names.iter().map(|n| format!("{BASE}{n}")).collect()
    }

    #[test]
    fn a_clean_batch_prints_no_skipped_block() {
        assert!(skipped_summary_lines(&[], 28).is_empty());
    }

    #[test]
    fn every_skipped_url_is_named_in_order() {
        let urls = skipped(&["BS_8298-2.pdf", "BS_8298-3.pdf", "BS_8298-4.pdf"]);
        let lines = skipped_summary_lines(&urls, 28);

        assert_eq!(lines.len(), 4, "one header plus one line per skipped url");
        assert_eq!(&lines[1..], urls.as_slice());
    }

    #[test]
    fn the_header_carries_both_counts() {
        let urls = skipped(&["BS_8298-2.pdf", "BS_8298-3.pdf", "BS_8298-4.pdf"]);
        let lines = skipped_summary_lines(&urls, 28);

        assert_eq!(
            lines[0],
            "----- Skipped URLs, already existed (3 of 28) -----"
        );
    }

    #[test]
    fn a_single_skip_is_still_named() {
        let urls = skipped(&["BS_8298-2.pdf"]);
        let lines = skipped_summary_lines(&urls, 1);

        assert_eq!(lines.len(), 2);
        assert!(lines[0].contains("(1 of 1)"));
        assert_eq!(lines[1], urls[0]);
    }
}
