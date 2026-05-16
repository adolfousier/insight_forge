// utils/image_cache.rs

use log::{error, info};
use std::fs;
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

pub fn get_cached_page_image(
    page_num: usize,
    storage_path: &str,
    ttl_seconds: u64,
) -> Option<Vec<u8>> {
    let current_time = match SystemTime::now().duration_since(UNIX_EPOCH) {
        Ok(duration) => duration.as_secs(),
        Err(_) => return None,
    };

    // Look for cached files for this specific page
    let entries = match fs::read_dir(storage_path) {
        Ok(entries) => entries,
        Err(_) => return None,
    };

    let mut best_match: Option<(String, u64)> = None;

    for entry in entries {
        if let Ok(entry) = entry {
            if let Some(filename) = entry.file_name().to_str() {
                if filename.starts_with(&format!("page_{}_t", page_num))
                    && filename.ends_with(".jpg")
                {
                    // Extract timestamp from filename
                    if let Some(timestamp_str) = filename.split("_t").nth(1) {
                        if let Ok(file_timestamp) = timestamp_str.replace(".jpg", "").parse::<u64>()
                        {
                            // Check if file is within TTL
                            if current_time - file_timestamp <= ttl_seconds {
                                // Keep track of the most recent valid cache file
                                if best_match.is_none()
                                    || file_timestamp > best_match.as_ref().unwrap().1
                                {
                                    best_match = Some((filename.to_string(), file_timestamp));
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    // Load the best matching cached file
    if let Some((filename, _)) = best_match {
        let file_path = Path::new(storage_path).join(&filename);
        match fs::read(&file_path) {
            Ok(data) => {
                info!("Loaded cached image: {}", filename);
                Some(data)
            }
            Err(e) => {
                error!("Failed to read cached image {}: {}", filename, e);
                None
            }
        }
    } else {
        None
    }
}
