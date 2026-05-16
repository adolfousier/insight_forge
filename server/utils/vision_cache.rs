// utils/vision_cache.rs

use anyhow::{Context, Result};
use log::{error, info};
use std::fs;
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

pub fn get_cached_vision_result(
    document_name: &str,
    page_num: usize,
    ttl_seconds: u64,
) -> Option<String> {
    let cache_dir = "server/data/temp/vision_result";
    let doc_prefix = document_name.replace(['/', '\\', ' ', '.'], "_");
    let cache_file = format!("{}/{}_page_{}.md", cache_dir, doc_prefix, page_num);

    if !Path::new(&cache_file).exists() {
        return None;
    }

    // Check TTL
    if let Ok(metadata) = fs::metadata(&cache_file) {
        if let Ok(modified) = metadata.modified() {
            if let Ok(duration) = modified.duration_since(SystemTime::UNIX_EPOCH) {
                let current_time = SystemTime::now()
                    .duration_since(UNIX_EPOCH)
                    .unwrap()
                    .as_secs();

                if current_time - duration.as_secs() > ttl_seconds {
                    info!(
                        "Vision cache expired for page {} of {}",
                        page_num, document_name
                    );
                    if let Err(e) = fs::remove_file(&cache_file) {
                        error!("Failed to remove expired cache file {}: {}", cache_file, e);
                    }
                    return None;
                }
            }
        }
    }

    match fs::read_to_string(&cache_file) {
        Ok(content) => {
            info!(
                "Using cached vision result for page {} of {} ({} chars)",
                page_num,
                document_name,
                content.len()
            );
            Some(content)
        }
        Err(e) => {
            error!("Failed to read cached vision result {}: {}", cache_file, e);
            None
        }
    }
}

pub fn store_vision_result(document_name: &str, page_num: usize, content: &str) -> Result<()> {
    let cache_dir = "server/data/temp/vision_result";
    let doc_prefix = document_name.replace(['/', '\\', ' ', '.'], "_");

    // Create directory if it doesn't exist
    if let Err(e) = fs::create_dir_all(cache_dir) {
        error!(
            "Failed to create vision cache directory {}: {}",
            cache_dir, e
        );
        return Err(anyhow::anyhow!("Failed to create cache directory: {}", e));
    }

    let cache_file = format!("{}/{}_page_{}.md", cache_dir, doc_prefix, page_num);

    match fs::write(&cache_file, content) {
        Ok(_) => {
            info!(
                "Stored vision result for page {} of {} ({} chars)",
                page_num,
                document_name,
                content.len()
            );
            Ok(())
        }
        Err(e) => {
            error!("Failed to store vision result to {}: {}", cache_file, e);
            Err(anyhow::anyhow!("Failed to store vision result: {}", e))
        }
    }
}

pub fn cleanup_expired_vision_cache(ttl_seconds: u64) -> Result<()> {
    let cache_dir = "server/data/temp/vision_result";

    if !Path::new(cache_dir).exists() {
        return Ok(());
    }

    let current_time = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .context("Failed to get current time")?
        .as_secs();

    let entries = fs::read_dir(cache_dir).context("Failed to read vision cache directory")?;

    for entry in entries {
        if let Ok(entry) = entry {
            if let Some(filename) = entry.file_name().to_str() {
                if filename.ends_with(".md") {
                    if let Ok(metadata) = entry.metadata() {
                        if let Ok(modified) = metadata.modified() {
                            if let Ok(duration) = modified.duration_since(SystemTime::UNIX_EPOCH) {
                                if current_time - duration.as_secs() > ttl_seconds {
                                    if let Err(e) = fs::remove_file(entry.path()) {
                                        error!(
                                            "Failed to remove expired vision cache {}: {}",
                                            filename, e
                                        );
                                    } else {
                                        info!("Removed expired vision cache: {}", filename);
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    Ok(())
}
