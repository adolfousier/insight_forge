// api/scrape/urls/route.rs

use crate::handlers::chat_groq;
use crate::handlers::faq_writer;
use crate::handlers::file_utils;
use crate::handlers::scraper;
use crate::utils::environment_settings;
use actix_web::{web, HttpResponse, Responder};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::Path;
use std::time::{Duration, Instant};
use anyhow::Result;

use crate::api::observability::langfuse::trace::route::track_interaction;

#[derive(Deserialize, Debug)]
pub struct ScrapeRequest {
    dir_name: String,
    faq_enabled: bool,
    faq_size: Option<usize>,
    urls: Vec<String>,
}

#[derive(Serialize, Debug)]
pub struct ScrapeResponse {
    status: String,
    total_urls: usize,
    scraped_count: usize,
    skipped_count: usize,
    scraping_time: String,
    result_paths: ScrapeResultPaths,
    faq_generated: bool,
}

#[derive(Serialize, Debug)]
pub struct ScrapeResultPaths {
    content_base_path: String,
    markdown_dir: String,
    cleaned_dir: String,
    full_dir: String,
    faq_dir: Option<String>,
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

pub async fn scrape_urls(request: web::Json<ScrapeRequest>) -> impl Responder {
    let ScrapeRequest { dir_name, faq_enabled, faq_size, urls: raw_urls } = request.into_inner();
    
    // Track the initiation of the scrape process
    if let Err(e) = track_interaction(
        "scrape_urls_initiated",
        None,
        None,
        &format!("{:?}", raw_urls),
        "Starting scrape process",
        None,
        0,
        true,
        None,
        None,
        Some("scrape_url_starting_scrape_process"),
    ).await {
        log::error!("Failed to track initiation: {}", e);
    }
    
    // Determine the number of FAQs to generate.
    let faq_count = if faq_enabled {
        faq_size.unwrap_or(5)
    } else {
        0
    };
    
    // Create base directories.
    let content_base_path = Path::new("./src/data/scraped_content").join(&dir_name);
    let markdown_dir = content_base_path.join("markdown");
    let cleaned_dir = content_base_path.join("cleaned");
    let full_dir = content_base_path.join("full");
    
    // Create required directories declaration
    let required_dirs = vec![
        &content_base_path,
        &markdown_dir,
        &cleaned_dir,
        &full_dir,
    ];

    // Track directory creation
    if let Err(e) = track_interaction(
        "directory_creation_started",
        None,
        None,
        &format!("{:?}", required_dirs),
        "Creating directories",
        None,
        0,
        true,
        None,
        None,
        Some("scrape_url_directory_creation_started"),
    ).await {
        log::error!("Failed to track directory creation: {}", e);
    }

    // Create required directories
    for dir in &required_dirs {
        if let Err(e) = fs::create_dir_all(dir) {
            return HttpResponse::InternalServerError()
                .json(format!("Failed to create directory: {}", e));
        }
    }
    
    // Track successful directory creation
    if let Err(e) = track_interaction(
        "directories_created",
        None,
        None,
        &format!("{:?}", required_dirs),
        "Directories created successfully",
        None,
        0,
        true,
        None,
        None,
        Some("scrape_url_successful_directory_creation"),
    ).await {
        log::error!("Failed to track successful directory creation: {}", e);
    }
    
    // Create FAQ directory only if enabled.
    let faq_dir = content_base_path.join("faq");
    if faq_enabled {
        if let Err(e) = fs::create_dir_all(&faq_dir) {
            return HttpResponse::InternalServerError()
                .json(format!("Failed to create FAQ directory: {}", e));
        }
    }
    
    // Process URLs, extracting from a sitemap if necessary.
    let mut urls_to_scrape = Vec::new();
    for url in &raw_urls {
        if url.trim().starts_with("sitemap:") {
            let sitemap_url = url.trim()[8..].to_string(); // Remove the "sitemap:" prefix
            match scraper::extract_urls_from_sitemap(&sitemap_url).await {
                Ok(sitemap_urls) => {
                    urls_to_scrape.extend(sitemap_urls);
                }
                Err(e) => {
                    return HttpResponse::BadRequest().json(format!(
                        "Error extracting URLs from sitemap {}: {}",
                        sitemap_url, e
                    ));
                }
            }
        } else {
            urls_to_scrape.push(url.to_string());
        }
    }
    
    // Start timing the scraping process.
    let scraping_start = Instant::now();
    
    // Track the start of URL processing
    if let Err(e) = track_interaction(
        "url_processing_started",
        None,
        None,
        &format!("{:?}", urls_to_scrape),
        "Starting URL processing",
        None,
        0,
        true,
        None,
        None,
        Some("scrape_url_starting_url_processing"),
    ).await {
        log::error!("Failed to track URL processing start: {}", e);
    }
    
    // Scrape each URL.
    let mut scraped_count = 0;
    let mut skipped_count = 0;
    let mut scrape_errors = Vec::new();
    for url in &urls_to_scrape {
        let filename = file_utils::url_to_filename(url);
        let full_path = full_dir.join(format!("{}_full.md", filename));
        let cleaned_path = cleaned_dir.join(format!("{}_cleaned.md", filename));
        let markdown_path = markdown_dir.join(format!("{}.md", filename));

        if !full_path.exists() || !cleaned_path.exists() || !markdown_path.exists() {
            match scraper::scrape_url(url).await {
                Ok((full_content, cleaned_content, markdown_content)) => {
                    if let Err(e) = fs::write(&full_path, &full_content) {
                        scrape_errors.push(format!("Failed to write full content for {}: {}", url, e));
                        continue;
                    }
                    if let Err(e) = fs::write(&cleaned_path, &cleaned_content) {
                        scrape_errors.push(format!("Failed to write cleaned content for {}: {}", url, e));
                        continue;
                    }
                    if let Err(e) = fs::write(&markdown_path, &markdown_content) {
                        scrape_errors.push(format!("Failed to write markdown content for {}: {}", url, e));
                        continue;
                    }
                    scraped_count += 1;
                }
                Err(e) => {
                    scrape_errors.push(format!("Failed to scrape {}: {}", url, e));
                }
            }
        } else {
            skipped_count += 1;
        }
    }
    
    // Track the completion of URL scraping
    if let Err(e) = track_interaction(
        "url_scraping_completed",
        None,
        None,
        &format!("{:?}", urls_to_scrape),
        &format!("Scraped: {}, Skipped: {}, Errors: {}", scraped_count, skipped_count, scrape_errors.len()),
        None,
        scraping_start.elapsed().as_millis() as u128,
        scrape_errors.is_empty(),
        None,
        None,
        Some("scrape_url_completion_of_urls_scraping"),
    ).await {
        log::error!("Failed to track URL scraping completion: {}", e);
    }
    
    // Calculate the total scraping time.
    let scraping_duration = scraping_start.elapsed();
    let formatted_duration = format_duration(scraping_duration);
    
    // Generate FAQs if enabled.
    let mut faq_generated = false;
    if faq_enabled && faq_count > 0 {
        // Track the start of FAQ generation
        if let Err(e) = track_interaction(
            "faq_generation_started",
            None,
            None,
            &format!("Generating {} FAQs", faq_count),
            "Starting FAQ generation",
            None,
            0,
            true,
            None,
            None,
            Some("scrape_url_starting_faq_generation"),
        ).await {
            log::error!("Failed to track FAQ generation start: {}", e);
        }
        
        // Retrieve all necessary environment variables from our EnvironmentSettings.
        let env_settings = environment_settings::EnvironmentSettings::new();
        let mut groq_client = chat_groq::GroqClient::new(env_settings.groq_api_key.clone(), faq_count);
        
        let faq_start_time = Instant::now();
        let mut faq_success_count = 0;
        let mut faq_error_count = 0;
        
        if let Ok(entries) = fs::read_dir(&markdown_dir) {
            let markdown_files: Vec<_> = entries
                .filter_map(Result::ok)
                .filter(|entry| entry.path().extension().and_then(|s| s.to_str()) == Some("md"))
                .collect();
            
            log::info!("Found {} markdown files for FAQ generation", markdown_files.len());
            
            for entry in markdown_files {
                let path = entry.path();
                let filename_without_ext = path.file_stem().unwrap().to_str().unwrap();
                let faq_filename = format!("faq_{}.md", filename_without_ext);
                let faq_path = faq_dir.join(&faq_filename);
                
                if !faq_path.exists() {
                    match fs::read_to_string(&path) {
                        Ok(content) => {
                            let url = file_utils::filename_to_url(filename_without_ext);
                            log::info!("Generating FAQ for URL: {}", url);
                            
                            match groq_client.generate_faq_groq(&content, &url).await {
                                Ok(faq) => {
                                    match faq_writer::save_faq_to_file(&faq, &faq_path) {
                                        Ok(_) => {
                                            log::info!("Successfully generated and saved FAQ for {}", url);
                                            faq_success_count += 1;
                                            faq_generated = true;
                                        },
                                        Err(e) => {
                                            log::error!("Failed to save FAQ for {}: {}", url, e);
                                            faq_error_count += 1;
                                        }
                                    }
                                },
                                Err(e) => {
                                    log::error!("Failed to generate FAQ for {}: {}", url, e);
                                    faq_error_count += 1;
                                }
                            }
                        },
                        Err(e) => {
                            log::error!("Failed to read content file {}: {}", path.display(), e);
                            faq_error_count += 1;
                        }
                    }
                } else {
                    log::info!("FAQ already exists for {}", filename_without_ext);
                    faq_generated = true;  // Count existing FAQs as generated
                }
            }
        } else {
            log::error!("Failed to read markdown directory");
        }
        
        let faq_duration = faq_start_time.elapsed();
        
        // Track the completion of FAQ generation
        if let Err(e) = track_interaction(
            "faq_generation_completed",
            None,
            None,
            &format!("Generated FAQs: {}, Errors: {}", faq_success_count, faq_error_count),
            &format!("FAQ generation completed in {}", format_duration(faq_duration)),
            None,
            faq_duration.as_millis() as u128,
            faq_error_count == 0,
            None,
            None,
            Some("scrape_url_faq_generation_completed"),
        ).await {
            log::error!("Failed to track FAQ generation completion: {}", e);
        }
    }
    
    HttpResponse::Ok().json(response)
}