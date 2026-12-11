//api/scrape/urls/route.rs

use crate::handlers::chat_groq;
use crate::handlers::faq_writer;
use crate::handlers::file_utils;
use crate::handlers::scraper;
use crate::utils::environment_settings;
use actix_web::{HttpResponse, Responder, web};
use anyhow::Result;
use log::{error, info};
use once_cell::sync::Lazy;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::Path;
use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio::sync::Semaphore;
use uuid::Uuid;

// Instead of trying to import REQUEST_QUEUE from another module,
// import it directly from where it's defined in the root
// If it's not imported properly, check your project structure to find the correct location

use crate::api::observability::langfuse::trace::route::{InteractionParams, track_interaction};
use crate::utils::url_validator;

static REQUEST_QUEUE: Lazy<Arc<Semaphore>> = Lazy::new(|| {
    // Limit concurrent scraping requests to 100
    Arc::new(Semaphore::new(100))
});

/// Maximum number of URLs per request to prevent memory exhaustion
const MAX_URLS_PER_REQUEST: usize = 500;

#[derive(Deserialize, Debug)]
pub struct ScrapeRequest {
    dir_name: String,
    faq_enabled: bool,
    faq_count: Option<usize>,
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
    scraped_content: Vec<ScrapedContent>,
    faq_generated: bool,
}

#[derive(Serialize, Debug)]
pub struct ScrapeResultPaths {
    content_base_path: String,
    markdown: String,
    raw_text_cleaned: String,
    raw_html: String,
    faq_generated: Option<String>,
}

#[derive(Serialize, Debug)]
pub struct ScrapedContent {
    url: String,
    filename: String,
    markdown: String,
    raw_text_cleaned: String,
    raw_html: String,
    faq_generated: Option<String>,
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
    // Generate a unique request ID with the required prefix
    // Fixed the UUID generation by using Uuid::new_from_random() or another appropriate method
    let request_id = format!("insight-forge-{}", Uuid::from_u128(rand::random()));

    // Acquire a permit from the semaphore to limit concurrent requests
    let permit = REQUEST_QUEUE.acquire().await.unwrap();
    info!(" Processing request with ID: {}", request_id);

    let ScrapeRequest {
        dir_name,
        faq_enabled,
        faq_count,
        urls: raw_urls,
    } = request.into_inner();

    // Validate URL count to prevent memory exhaustion
    if raw_urls.is_empty() {
        return HttpResponse::BadRequest().json("No URLs provided");
    }
    if raw_urls.len() > MAX_URLS_PER_REQUEST {
        return HttpResponse::BadRequest().json(format!(
            "Too many URLs: {} (max {})",
            raw_urls.len(),
            MAX_URLS_PER_REQUEST
        ));
    }

    // Validate each URL for SSRF protection
    for url in &raw_urls {
        let trimmed = url.trim();
        // Skip sitemap-prefixed URLs, validate the rest
        if !trimmed.starts_with("sitemap:")
            && let Err(e) = url_validator::validate_url(trimmed)
        {
            return HttpResponse::BadRequest()
                .json(format!("Unsafe URL rejected: {} - {}", trimmed, e));
        }
    }

    // Track the initiation of the scrape process
    if let Err(e) = track_interaction(InteractionParams {
        request_id: &request_id,
        user_id: None,
        session_id: None,
        input: &format!("{:?}", raw_urls),
        output: "Starting scrape process",
        raw_response: None,
        processing_time_ms: 0,
        is_error: true,
        model_name: None,
        tokens_used: None,
        trace_name: Some("scrape_url_starting_scrape_process"),
    })
    .await
    {
        error!(" Failed to track initiation: {}", e);
    }

    // Determine the number of FAQs to generate.
    let faq_count_value = if faq_enabled {
        faq_count.unwrap_or(5)
    } else {
        0
    };

    // Create base directories.
    let content_base_path = Path::new("./server/data/scrape_content").join(&dir_name);
    let markdown_dir = content_base_path.join("markdown");
    let cleaned_dir = content_base_path.join("raw_text_cleaned");
    let full_dir = content_base_path.join("raw_html");

    // Create FAQ directory if enabled
    let faq_dir = content_base_path.join("faq");

    // Create required directories declaration - include faq_dir if needed
    let mut required_dirs = vec![&content_base_path, &markdown_dir, &cleaned_dir, &full_dir];

    if faq_enabled {
        required_dirs.push(&faq_dir);
    }

    // Track directory creation
    if let Err(e) = track_interaction(InteractionParams {
        request_id: &request_id,
        user_id: None,
        session_id: None,
        input: &format!("{:?}", required_dirs),
        output: "Creating directories",
        raw_response: None,
        processing_time_ms: 0,
        is_error: true,
        model_name: None,
        tokens_used: None,
        trace_name: Some("scrape_url_directory_creation_started"),
    })
    .await
    {
        error!(" Failed to track directory creation: {}", e);
    }

    // Create required directories
    for dir in &required_dirs {
        if let Err(e) = fs::create_dir_all(dir) {
            return HttpResponse::InternalServerError()
                .json(format!("Failed to create directory: {}", e));
        }
    }

    // Track successful directory creation
    if let Err(e) = track_interaction(InteractionParams {
        request_id: &request_id,
        user_id: None,
        session_id: None,
        input: &format!("{:?}", required_dirs),
        output: "Directories created successfully",
        raw_response: None,
        processing_time_ms: 0,
        is_error: true,
        model_name: None,
        tokens_used: None,
        trace_name: Some("scrape_url_successful_directory_creation"),
    })
    .await
    {
        error!(" Failed to track successful directory creation: {}", e);
    }

    // Process URLs, extracting from a sitemap if necessary.
    let mut urls_to_scrape = Vec::new();
    for url in &raw_urls {
        let trimmed_url = url.trim();

        // Check if it's explicitly marked as a sitemap with the prefix
        if let Some(sitemap_url) = trimmed_url.strip_prefix("sitemap:") {
            match scraper::extract_urls_from_sitemap(sitemap_url).await {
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
        }
        // Check if the URL ends with sitemap.xml
        else if trimmed_url.ends_with("sitemap.xml") || trimmed_url.contains("sitemap") {
            match scraper::extract_urls_from_sitemap(trimmed_url).await {
                Ok(sitemap_urls) => {
                    urls_to_scrape.extend(sitemap_urls);
                }
                Err(e) => {
                    return HttpResponse::BadRequest().json(format!(
                        "Error extracting URLs from potential sitemap {}: {}",
                        trimmed_url, e
                    ));
                }
            }
        } else {
            urls_to_scrape.push(trimmed_url.to_string());
        }
    }

    // Start timing the scraping process.
    let scraping_start = Instant::now();

    // Track the start of URL processing
    if let Err(e) = track_interaction(InteractionParams {
        request_id: &request_id,
        user_id: None,
        session_id: None,
        input: &format!("{:?}", urls_to_scrape),
        output: "Starting URL processing",
        raw_response: None,
        processing_time_ms: 0,
        is_error: true,
        model_name: None,
        tokens_used: None,
        trace_name: Some("scrape_url_starting_url_processing"),
    })
    .await
    {
        error!(" Failed to track URL processing start: {}", e);
    }

    // Scrape each URL.
    let mut scraped_count = 0;
    let mut skipped_count = 0;
    let mut scrape_errors = Vec::new();
    for url in &urls_to_scrape {
        let filename = file_utils::url_to_filename(url);
        let full_path = full_dir.join(format!("{}.md", filename));
        let cleaned_path = cleaned_dir.join(format!("{}.md", filename));
        let markdown_path = markdown_dir.join(format!("{}.md", filename));

        if !full_path.exists() || !cleaned_path.exists() || !markdown_path.exists() {
            match scraper::scrape_url(url, &markdown_dir).await {
                Ok((raw_html, raw_text_cleaned, markdown, _page_count, _vision_pages)) => {
                    if let Err(e) = fs::write(&full_path, &raw_html) {
                        scrape_errors
                            .push(format!("Failed to write full content for {}: {}", url, e));
                        continue;
                    }
                    if let Err(e) = fs::write(&cleaned_path, &raw_text_cleaned) {
                        scrape_errors.push(format!(
                            "Failed to write cleaned content for {}: {}",
                            url, e
                        ));
                        continue;
                    }
                    if let Err(e) = fs::write(&markdown_path, &markdown) {
                        scrape_errors.push(format!(
                            "Failed to write markdown content for {}: {}",
                            url, e
                        ));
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
    if let Err(e) = track_interaction(InteractionParams {
        request_id: &request_id,
        user_id: None,
        session_id: None,
        input: &format!("{:?}", urls_to_scrape),
        output: &format!(
            "Scraped: {}, Skipped: {}, Errors: {}",
            scraped_count,
            skipped_count,
            scrape_errors.len()
        ),
        raw_response: None,
        processing_time_ms: scraping_start.elapsed().as_millis(),
        is_error: scrape_errors.is_empty(),
        model_name: None,
        tokens_used: None,
        trace_name: Some("scrape_url_completion_of_urls_scraping"),
    })
    .await
    {
        error!(" Failed to track URL scraping completion: {}", e);
    }

    // Calculate the scraping time.
    let scraping_duration = scraping_start.elapsed();
    let formatted_scraping_duration = format_duration(scraping_duration);

    // Generate FAQs if enabled.
    let mut faq_generated = false;
    if faq_enabled && faq_count_value > 0 {
        let faq_start = Instant::now();

        // Track FAQ generation start - fixed Option<usize> formatting
        if let Err(e) = track_interaction(InteractionParams {
            request_id: &request_id,
            user_id: None,
            session_id: None,
            input: &format!("FAQ count: {}", faq_count.unwrap_or(faq_count_value)),
            output: "Starting FAQ generation",
            raw_response: None,
            processing_time_ms: 0,
            is_error: true,
            model_name: None,
            tokens_used: None,
            trace_name: Some("scrape_url_starting_faq_generation"),
        })
        .await
        {
            error!(" Failed to track FAQ generation start: {}", e);
        }

        // Retrieve all necessary environment variables from our EnvironmentSettings.
        let env_settings = environment_settings::EnvironmentSettings::new();
        let mut groq_client =
            chat_groq::GroqClient::new(env_settings.groq_api_key.clone(), faq_count_value);

        // Get list of markdown files to process
        let markdown_files_result = fs::read_dir(&markdown_dir);

        match markdown_files_result {
            Ok(entries) => {
                let markdown_files: Vec<_> = entries
                    .filter_map(Result::ok)
                    .filter(|entry| entry.path().extension().and_then(|s| s.to_str()) == Some("md"))
                    .collect();

                let total_files = markdown_files.len();
                let mut processed_files = 0;

                for entry in markdown_files {
                    let path = entry.path();

                    // In the FAQ generation section:
                    let filename_without_ext =
                        path.file_stem().unwrap_or_default().to_string_lossy();

                    let faq_filename = format!("faq_{}.md", filename_without_ext);
                    let faq_path = faq_dir.join(&faq_filename);

                    if !faq_path.exists() {
                        match fs::read_to_string(&path) {
                            Ok(content) => {
                                let url = file_utils::filename_to_url(&filename_without_ext);
                                match groq_client.generate_faq_groq(&content, &url).await {
                                    Ok(faq) => {
                                        if faq_writer::save_faq_to_file(&faq, &faq_path).is_ok() {
                                            faq_generated = true;
                                            processed_files += 1;

                                            // Track successful FAQ generation for this file
                                            if let Err(e) = track_interaction(InteractionParams {
                                                request_id: &request_id,
                                                user_id: None,
                                                session_id: None,
                                                input: &format!("File: {}", filename_without_ext),
                                                output: "FAQ generated successfully",
                                                raw_response: None,
                                                processing_time_ms: 0,
                                                is_error: true,
                                                model_name: None,
                                                tokens_used: None,
                                                trace_name: Some("scrape_url_faq_file_generated"),
                                            })
                                            .await
                                            {
                                                error!(
                                                    " Failed to track FAQ file generation: {}",
                                                    e
                                                );
                                            }
                                        } else {
                                            error!(" Failed to save FAQ for {}", url);
                                        }
                                    }
                                    Err(e) => {
                                        error!(" Failed to generate FAQ for {}: {}", url, e);
                                    }
                                }
                            }
                            Err(e) => {
                                error!(" Failed to read markdown file {}: {}", path.display(), e);
                            }
                        }
                    } else {
                        processed_files += 1;
                    }
                }

                // Track FAQ generation completion
                let faq_duration = faq_start.elapsed();
                if let Err(e) = track_interaction(InteractionParams {
                    request_id: &request_id,
                    user_id: None,
                    session_id: None,
                    input: &format!("Processed: {}/{}", processed_files, total_files),
                    output: &format!(
                        "FAQ generation completed in {}",
                        format_duration(faq_duration)
                    ),
                    raw_response: None,
                    processing_time_ms: faq_duration.as_millis(),
                    is_error: faq_generated,
                    model_name: None,
                    tokens_used: None,
                    trace_name: Some("scrape_url_faq_generation_completed"),
                })
                .await
                {
                    error!(" Failed to track FAQ generation completion: {}", e);
                }
            }
            Err(e) => {
                error!(" Failed to read markdown directory: {}", e);
            }
        }
    }

    // Prepare response paths.
    let result_paths = ScrapeResultPaths {
        content_base_path: file_utils::normalize_path(content_base_path.to_string_lossy().as_ref()),
        markdown: file_utils::normalize_path(markdown_dir.to_string_lossy().as_ref()),
        raw_text_cleaned: file_utils::normalize_path(cleaned_dir.to_string_lossy().as_ref()),
        raw_html: file_utils::normalize_path(full_dir.to_string_lossy().as_ref()),
        faq_generated: if faq_enabled {
            Some(file_utils::normalize_path(
                faq_dir.to_string_lossy().as_ref(),
            ))
        } else {
            None
        },
    };

    // Collect the actual content of scraped files
    let mut scraped_content = Vec::new();

    // Track content collection start
    if let Err(e) = track_interaction(InteractionParams {
        request_id: &request_id,
        user_id: None,
        session_id: None,
        input: &format!("{:?}", urls_to_scrape),
        output: "Starting to collect file contents",
        raw_response: None,
        processing_time_ms: 0,
        is_error: true,
        model_name: None,
        tokens_used: None,
        trace_name: Some("scrape_url_content_collection_started"),
    })
    .await
    {
        error!(" Failed to track content collection start: {}", e);
    }

    for url in &urls_to_scrape {
        let filename = file_utils::url_to_filename(url);
        let full_path = full_dir.join(format!("{}.md", filename));
        let cleaned_path = cleaned_dir.join(format!("{}.md", filename));
        let markdown_path = markdown_dir.join(format!("{}.md", filename));
        let faq_path = faq_dir.join(format!("faq_{}.md", filename));

        // Only include files that exist
        if full_path.exists() && cleaned_path.exists() && markdown_path.exists() {
            // Read file contents with proper error handling
            let markdown = match fs::read_to_string(&markdown_path) {
                Ok(content) => content,
                Err(e) => {
                    error!(
                        " Failed to read markdown file {}: {}",
                        markdown_path.display(),
                        e
                    );
                    String::new()
                }
            };

            let raw_text_cleaned = match fs::read_to_string(&cleaned_path) {
                Ok(content) => content,
                Err(e) => {
                    error!(
                        " Failed to read cleaned file {}: {}",
                        cleaned_path.display(),
                        e
                    );
                    String::new()
                }
            };

            let raw_html = match fs::read_to_string(&full_path) {
                Ok(content) => content,
                Err(e) => {
                    error!(" Failed to read full file {}: {}", full_path.display(), e);
                    String::new()
                }
            };

            let faq_generated = if faq_path.exists() {
                match fs::read_to_string(&faq_path) {
                    Ok(content) => Some(content),
                    Err(e) => {
                        error!(" Failed to read FAQ file {}: {}", faq_path.display(), e);
                        None
                    }
                }
            } else {
                None
            };

            scraped_content.push(ScrapedContent {
                url: url.clone(),
                filename: filename.clone(),
                markdown,
                raw_text_cleaned,
                raw_html,
                faq_generated,
            });

            // Track successful content collection for this URL
            if let Err(e) = track_interaction(InteractionParams {
                request_id: &request_id,
                user_id: None,
                session_id: None,
                input: &format!("URL: {}", url),
                output: "Content collected successfully",
                raw_response: None,
                processing_time_ms: 0,
                is_error: true,
                model_name: None,
                tokens_used: None,
                trace_name: Some("scrape_url_content_collected"),
            })
            .await
            {
                error!(" Failed to track content collection: {}", e);
            }
        }
    }

    // Track content collection completion
    if let Err(e) = track_interaction(InteractionParams {
        request_id: &request_id,
        user_id: None,
        session_id: None,
        input: &format!("Total files processed: {}", scraped_content.len()),
        output: "Content collection completed",
        raw_response: None,
        processing_time_ms: 0,
        is_error: true,
        model_name: None,
        tokens_used: None,
        trace_name: Some("scrape_url_content_collection_completed"),
    })
    .await
    {
        error!(" Failed to track content collection completion: {}", e);
    }

    // Create and return the response.
    let response = ScrapeResponse {
        status: if scrape_errors.is_empty() {
            "success".to_string()
        } else {
            "partial_success".to_string()
        },
        total_urls: urls_to_scrape.len(),
        scraped_count,
        skipped_count,
        scraping_time: formatted_scraping_duration,
        result_paths,
        scraped_content,
        faq_generated,
    };

    // Track the final completion of the scrape process
    let total_duration = scraping_start.elapsed();
    if let Err(e) = track_interaction(InteractionParams {
        request_id: &request_id,
        user_id: None,
        session_id: None,
        input: &format!("{:?}", raw_urls),
        output: "Scrape process completed",
        raw_response: None,
        processing_time_ms: total_duration.as_millis(),
        is_error: scrape_errors.is_empty(),
        model_name: None,
        tokens_used: None,
        trace_name: Some("scrape_url_process_completed"),
    })
    .await
    {
        error!(" Failed to track final completion: {}", e);
    }

    // Release semaphore permit explicitly
    drop(permit);

    HttpResponse::Ok().json(response)
}
