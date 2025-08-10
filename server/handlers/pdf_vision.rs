// handlers/pdf_vision.rs

use anyhow::{Context, Result};
use base64::{Engine as _, engine::general_purpose};
use image::{ImageFormat, DynamicImage};
use log::{info, error, warn};
use pdf2image::{PDF, Pages};
use lopdf::Document;
use std::io::Cursor;
use std::fs;
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};
use crate::utils::environment_settings::EnvironmentSettings;
use crate::utils::image_cache::get_cached_page_image;

pub struct PdfVisionProcessor;

impl PdfVisionProcessor {
    pub fn convert_pdf_pages_to_images_with_storage(pdf_content: &[u8], document_name: &str, settings: &EnvironmentSettings) -> Result<Vec<Vec<u8>>> {
        info!("Converting PDF pages to images with storage");
        
        // Create PDF-specific storage directory
        let doc_prefix = document_name.replace(['/', '\\', ' ', '.'], "_");
        let storage_path = format!("server/data/temp/vision/{}", doc_prefix);
        if let Err(e) = fs::create_dir_all(&storage_path) {
            error!("Failed to create storage directory {}: {}", storage_path, e);
        }
        
        // Clean up old files based on TTL
        if let Err(e) = Self::cleanup_old_images(&storage_path, settings.vision_pdf_to_img_ttl) {
            error!("Failed to cleanup old images: {}", e);
        }
        
        // First, try to validate the PDF with lopdf to check for encryption issues
        match Document::load_mem(pdf_content) {
            Ok(doc) => {
                info!("PDF validation successful with lopdf, {} pages detected", doc.get_pages().len());
            }
            Err(e) => {
                warn!("PDF validation failed with lopdf: {}. Attempting to process anyway.", e);
            }
        }
        
        // Try to load PDF with pdf2image, with better error handling
        let pdf = match PDF::from_bytes(pdf_content.to_vec()) {
            Ok(pdf) => pdf,
            Err(e) => {
                let error_msg = format!("Failed to load PDF with pdf2image: {}", e);
                error!("{}", error_msg);
                
                // Check if this is an encryption-related error
                if e.to_string().contains("encryption") || e.to_string().contains("password") {
                    return Err(anyhow::anyhow!(
                        "PDF appears to be encrypted or password-protected. Current version does not support encrypted PDFs. Error: {}", e
                    ));
                }
                
                // For other errors, provide more context
                return Err(anyhow::anyhow!(
                    "Failed to process PDF - this could be due to an unsupported PDF format, corruption, or encryption. Error: {}", e
                ));
            }
        };
        
        let page_count = pdf.page_count() as usize;
        info!("PDF has {} pages", page_count);
        
        let mut images = Vec::new();
        let timestamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs();
        
        for page_num in 1..=page_count {
            // Check if this page is already cached
            if let Some(cached_image) = get_cached_page_image(&doc_prefix, page_num, &storage_path, settings.vision_pdf_to_img_ttl) {
                info!("Using cached image for page {} ({} bytes)", page_num, cached_image.len());
                images.push(cached_image);
                continue;
            }
            
            info!("Converting page {} of {} (not cached)", page_num, page_count);
            
            match pdf.render(Pages::Range(page_num as u32..=page_num as u32), None) {
                Ok(page_images) => {
                    if let Some(image) = page_images.first() {
                        let image_bytes = Self::image_to_bytes(image)?;
                        
                        // Store image to disk
                        let filename = format!("page_{}_t{}.jpg", page_num, timestamp);
                        let file_path = Path::new(&storage_path).join(&filename);
                        
                        if let Err(e) = fs::write(&file_path, &image_bytes) {
                            error!("Failed to save image to {}: {}", file_path.display(), e);
                        } else {
                            info!("Saved image to: {}", file_path.display());
                        }
                        
                        images.push(image_bytes.clone());
                        info!("Successfully converted page {} ({} bytes)", page_num, image_bytes.len());
                    }
                }
                Err(e) => {
                    error!("Failed to render page {}: {}", page_num, e);
                    return Err(anyhow::anyhow!("Failed to render page {}: {}", page_num, e));
                }
            }
        }
        
        info!("Successfully converted {} pages to images", images.len());
        Ok(images)
    }


    
    pub fn encode_image_to_base64(image_data: &[u8]) -> String {
        general_purpose::STANDARD.encode(image_data)
    }
    
    fn image_to_bytes(image: &DynamicImage) -> Result<Vec<u8>> {
        let mut buffer = Vec::new();
        let mut cursor = Cursor::new(&mut buffer);
        
        image.write_to(&mut cursor, ImageFormat::Jpeg)
            .context("Failed to encode image as JPEG")?;
        
        Ok(buffer)
    }
    

    fn cleanup_old_images(storage_path: &str, ttl_seconds: u64) -> Result<()> {
        let current_time = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .context("Failed to get current time")?
            .as_secs();
        
        let entries = fs::read_dir(storage_path)
            .context("Failed to read storage directory")?;
        
        for entry in entries {
            if let Ok(entry) = entry {
                if let Some(filename) = entry.file_name().to_str() {
                    if filename.ends_with(".jpg") {
                        if let Some(timestamp_str) = filename.split("_t").nth(1) {
                            if let Ok(file_timestamp) = timestamp_str.replace(".jpg", "").parse::<u64>() {
                                if current_time - file_timestamp > ttl_seconds {
                                    if let Err(e) = fs::remove_file(entry.path()) {
                                        error!("Failed to remove old image {}: {}", filename, e);
                                    } else {
                                        info!("Removed old image: {}", filename);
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

    pub fn log_pdf_page_info(page_num: usize, image_size: usize) {
        info!("Page {}: Generated image of {} bytes", page_num, image_size);
    }

    /// Alternative PDF processing method using command-line tools
    /// This is used as a fallback when the primary pdf2image method fails
    pub fn convert_pdf_with_fallback(pdf_content: &[u8], document_name: &str, _settings: &EnvironmentSettings) -> Result<Vec<Vec<u8>>> {
        use std::process::Command;
        use tempfile::NamedTempFile;
        
        info!("Using command-line fallback for: {}", document_name);
        
        // Create PDF-specific storage directory
        let doc_prefix = document_name.replace(['/', '\\', ' ', '.'], "_");
        let storage_path = format!("server/data/temp/vision/{}", doc_prefix);
        if let Err(e) = fs::create_dir_all(&storage_path) {
            error!("Failed to create storage directory {}: {}", storage_path, e);
        }
        
        // Write PDF content to temporary file
        let mut temp_file = NamedTempFile::new()
            .context("Failed to create temporary file")?;
        std::io::Write::write_all(&mut temp_file, pdf_content)
            .context("Failed to write PDF to temporary file")?;
        
        let temp_path = temp_file.path();
        
        // Try pdftoppm first (from poppler-utils)
        info!("Attempting to use pdftoppm for PDF conversion");
        let output = Command::new("pdftoppm")
            .args(&[
                "-jpeg",
                "-r", "200", // High DPI
                temp_path.to_str().unwrap(),
                &format!("{}/page", storage_path)
            ])
            .output();
            
        if let Ok(output) = output {
            if output.status.success() {
                return Self::collect_generated_images(&storage_path);
            } else {
                warn!("pdftoppm failed: {}", String::from_utf8_lossy(&output.stderr));
            }
        } else {
            warn!("pdftoppm not available");
        }
        
        // Try convert from ImageMagick as second option
        info!("Attempting to use ImageMagick convert for PDF conversion");
        let output = Command::new("convert")
            .args(&[
                "-density", "200",
                "-quality", "90",
                temp_path.to_str().unwrap(),
                &format!("{}/page-%03d.jpg", storage_path)
            ])
            .output();
            
        if let Ok(output) = output {
            if output.status.success() {
                return Self::collect_generated_images(&storage_path);
            } else {
                warn!("ImageMagick convert failed: {}", String::from_utf8_lossy(&output.stderr));
            }
        } else {
            warn!("ImageMagick convert not available");
        }
        
        Err(anyhow::anyhow!(
            "All fallback methods failed. Install either poppler-utils (pdftoppm) or ImageMagick (convert) for PDF processing fallback."
        ))
    }
    
    /// Collect generated images from directory
    fn collect_generated_images(storage_path: &str) -> Result<Vec<Vec<u8>>> {
        let mut images = Vec::new();
        
        let entries = fs::read_dir(storage_path)
            .context("Failed to read storage directory")?;
            
        let mut image_files: Vec<_> = entries
            .filter_map(|entry| entry.ok())
            .filter(|entry| {
                entry.file_name()
                    .to_str()
                    .map(|name| name.ends_with(".jpg") || name.ends_with(".jpeg"))
                    .unwrap_or(false)
            })
            .collect();
            
        // Sort by filename to maintain page order
        image_files.sort_by_key(|entry| entry.file_name());
        
        for entry in image_files {
            let image_data = fs::read(entry.path())
                .context("Failed to read generated image")?;
            images.push(image_data);
            info!("Collected image: {} ({} bytes)", entry.file_name().to_string_lossy(), images.last().unwrap().len());
        }
        
        info!("Successfully collected {} images from fallback method", images.len());
        Ok(images)
    }
}