// handlers/pdf_vision.rs

use crate::utils::environment_settings::EnvironmentSettings;
use crate::utils::image_cache::get_cached_page_image;
use anyhow::{Context, Result};
use base64::{Engine as _, engine::general_purpose};
use image::{DynamicImage, ImageFormat};
use log::{error, info, warn};
use lopdf::Document;
use pdf2image::{PDF, Pages};
use pdfium_render::prelude::*;
use std::fs;
use std::io::Cursor;
use std::path::Path;
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};
use tempfile::NamedTempFile;

pub struct PdfVisionProcessor;

impl PdfVisionProcessor {
    /// Primary PDF processing method using pdftoppm (command-line tool from poppler-utils)
    /// This is the most reliable method and should be tried first
    pub fn convert_pdf_pages_to_images_with_storage(
        pdf_content: &[u8],
        document_name: &str,
        settings: &EnvironmentSettings,
    ) -> Result<Vec<Vec<u8>>> {
        info!("Converting PDF pages to images using pdftoppm (primary method)");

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
                info!(
                    "PDF validation successful with lopdf, {} pages detected",
                    doc.get_pages().len()
                );
            }
            Err(e) => {
                warn!(
                    "PDF validation failed with lopdf: {}. Attempting to process anyway.",
                    e
                );
            }
        }

        // Write PDF content to temporary file
        let mut temp_file = NamedTempFile::new().context("Failed to create temporary file")?;
        std::io::Write::write_all(&mut temp_file, pdf_content)
            .context("Failed to write PDF to temporary file")?;

        let temp_path = temp_file.path();

        // Primary: Try pdftoppm (from poppler-utils)
        info!("Attempting to use pdftoppm for PDF conversion (primary)");
        let output = Command::new("pdftoppm")
            .args([
                "-jpeg",
                "-r",
                "200",
                temp_path.to_str().unwrap(),
                &format!("{}/page", storage_path),
            ])
            .output();

        if let Ok(output) = output {
            if output.status.success() {
                let images = Self::collect_generated_images(&storage_path)?;
                if !images.is_empty() {
                    info!(
                        "Successfully converted {} pages using pdftoppm (primary)",
                        images.len()
                    );
                    return Ok(images);
                }
            } else {
                warn!(
                    "pdftoppm failed: {}",
                    String::from_utf8_lossy(&output.stderr)
                );
            }
        } else {
            warn!("pdftoppm not available, will try fallback methods");
        }

        Err(anyhow::anyhow!("Primary pdftoppm method failed"))
    }

    /// Secondary fallback: pdfium-render (Google's Pdfium library)
    pub fn convert_pdf_with_pdfium(
        pdf_content: &[u8],
        document_name: &str,
        settings: &EnvironmentSettings,
    ) -> Result<Vec<Vec<u8>>> {
        info!("Using pdfium-render for PDF conversion (secondary fallback)");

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

        // Try to bind to pdfium library
        let pdfium = Pdfium::new(
            Pdfium::bind_to_library(Pdfium::pdfium_platform_library_name_at_path("./"))
                .or_else(|_| Pdfium::bind_to_system_library())
                .context("Failed to bind to Pdfium library. Ensure libpdfium is installed.")?,
        );

        let document = pdfium
            .load_pdf_from_byte_slice(pdf_content, None)
            .context("Failed to load PDF with pdfium")?;

        let page_count = document.pages().len();
        info!("PDF has {} pages (pdfium)", page_count);

        let mut images = Vec::new();
        let timestamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs();

        let render_config = PdfRenderConfig::new()
            .set_target_width(1600)
            .set_maximum_height(2400);

        for (page_index, page) in document.pages().iter().enumerate() {
            let page_num = page_index + 1;

            // Check if this page is already cached
            if let Some(cached_image) =
                get_cached_page_image(page_num, &storage_path, settings.vision_pdf_to_img_ttl)
            {
                info!(
                    "Using cached image for page {} ({} bytes)",
                    page_num,
                    cached_image.len()
                );
                images.push(cached_image);
                continue;
            }

            info!("Converting page {} of {} with pdfium", page_num, page_count);

            let bitmap = page
                .render_with_config(&render_config)
                .context(format!("Failed to render page {} with pdfium", page_num))?;

            let dynamic_image = bitmap.as_image();
            let image_bytes = Self::image_to_bytes(&dynamic_image)?;

            // Store image to disk
            let filename = format!("page_{}_t{}.jpg", page_num, timestamp);
            let file_path = Path::new(&storage_path).join(&filename);

            if let Err(e) = fs::write(&file_path, &image_bytes) {
                error!("Failed to save image to {}: {}", file_path.display(), e);
            } else {
                info!("Saved image to: {}", file_path.display());
            }

            images.push(image_bytes.clone());
            info!(
                "Successfully converted page {} ({} bytes) with pdfium",
                page_num,
                image_bytes.len()
            );
        }

        info!(
            "Successfully converted {} pages to images using pdfium",
            images.len()
        );
        Ok(images)
    }

    /// Tertiary fallback: pdf2image crate (original method)
    /// Save one rendered page under the cache naming the batch path uses.
    fn save_page_image(image_bytes: &[u8], storage_path: &str, page_num: usize) {
        let timestamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs();
        let filename = format!("page_{}_t{}.jpg", page_num, timestamp);
        let file_path = Path::new(storage_path).join(&filename);
        if let Err(e) = fs::write(&file_path, image_bytes) {
            error!("Failed to save image to {}: {}", file_path.display(), e);
        }
    }

    /// Save the render of a page the reader is sent to, under this document's
    /// own `structured_markdown/images/<document>` directory.
    ///
    /// The vision cache under `server/data/temp/vision` is TTL'd: it is
    /// rebuilt when it expires, so it cannot hold the figures a document is
    /// read for. The persistent files stay scoped to their document for
    /// inspection. They are not embedded into the chunkable markdown.
    ///
    /// `None` when the image cannot be written. A figure that fails to land
    /// costs the reader a picture and costs the pipeline nothing else, so the
    /// caller keeps the page's text and its visual reading and logs this.
    pub fn save_figure_image(
        markdown_dir: &Path,
        document_name: &str,
        page_num: usize,
        caption: &str,
        image_bytes: &[u8],
    ) -> Option<String> {
        let doc_prefix = document_name.replace(['/', '\\', ' ', '.'], "_");
        let dir = markdown_dir.join("images").join(&doc_prefix);
        if let Err(e) = fs::create_dir_all(&dir) {
            error!("Failed to create figure directory {}: {}", dir.display(), e);
            return None;
        }
        let mut slug = String::new();
        for character in caption.chars() {
            if character.is_ascii_alphanumeric() {
                slug.push(character.to_ascii_lowercase());
            } else if !slug.is_empty() && !slug.ends_with('-') {
                slug.push('-');
            }
            if slug.len() >= 80 {
                break;
            }
        }
        let slug = slug.trim_matches('-');
        let filename = if slug.is_empty() {
            format!("page_{page_num}.jpg")
        } else {
            format!("{slug}-page-{page_num}.jpg")
        };
        let file_path = dir.join(&filename);
        if let Err(e) = fs::write(&file_path, image_bytes) {
            error!("Failed to save figure image {}: {}", file_path.display(), e);
            return None;
        }
        Some(format!("images/{doc_prefix}/{filename}"))
    }

    /// Render one page on demand, cached on disk like the batch path.
    ///
    /// Hybrid mode renders only the pages a text layer cannot carry, so a
    /// batch render of the whole document would pay for pages never sent.
    pub fn render_page_on_demand(
        pdf_content: &[u8],
        document_name: &str,
        settings: &EnvironmentSettings,
        page_num: usize,
    ) -> Result<Vec<u8>> {
        let doc_prefix = document_name.replace(['/', '\\', ' ', '.'], "_");
        let storage_path = format!("server/data/temp/vision/{}", doc_prefix);
        if let Err(e) = fs::create_dir_all(&storage_path) {
            error!("Failed to create storage directory {}: {}", storage_path, e);
        }

        if let Some(cached_image) =
            get_cached_page_image(page_num, &storage_path, settings.vision_pdf_to_img_ttl)
        {
            info!("Using cached image for page {}", page_num);
            return Ok(cached_image);
        }

        // Same chain as the batch path: pdftoppm first, then pdfium, then
        // pdf2image. pdf2image alone cannot open these documents, which the
        // first hybrid smoke run proved on page 1 of every document.
        let mut temp_file = NamedTempFile::new().context("Failed to create temporary file")?;
        std::io::Write::write_all(&mut temp_file, pdf_content)
            .context("Failed to write PDF to temporary file")?;
        let temp_path = temp_file.path();

        // Primary: pdftoppm, single page
        let page_arg = page_num.to_string();
        let output_path = Path::new(&storage_path).join("ondemand");
        let jpg_path = Path::new(&storage_path).join("ondemand.jpg");
        if let Ok(output) = Command::new("pdftoppm")
            .args([
                "-jpeg",
                "-r",
                "200",
                "-f",
                &page_arg,
                "-l",
                &page_arg,
                "-singlefile",
                temp_path.to_str().unwrap(),
                output_path.to_str().unwrap(),
            ])
            .output()
        {
            if output.status.success() {
                if let Ok(image_bytes) = fs::read(&jpg_path) {
                    Self::save_page_image(&image_bytes, &storage_path, page_num);
                    info!(
                        "Rendered page {} with pdftoppm ({} bytes)",
                        page_num,
                        image_bytes.len()
                    );
                    return Ok(image_bytes);
                }
            } else {
                warn!(
                    "pdftoppm failed on page {}: {}",
                    page_num,
                    String::from_utf8_lossy(&output.stderr)
                );
            }
        } else {
            warn!("pdftoppm not available, will try fallback methods");
        }

        // Secondary: pdfium, single page
        if let Ok(pdfium) =
            Pdfium::bind_to_library(Pdfium::pdfium_platform_library_name_at_path("./"))
                .or_else(|_| Pdfium::bind_to_system_library())
                .map(Pdfium::new)
                .context("Failed to bind to Pdfium library")
            && let Ok(document) = pdfium.load_pdf_from_byte_slice(pdf_content, None)
        {
            let page_count = document.pages().len();
            if page_num >= 1 && page_num <= page_count as usize {
                let page = document
                    .pages()
                    .get((page_num as u16) - 1)
                    .context(format!("Failed to open page {} with pdfium", page_num))?;
                let render_config = PdfRenderConfig::new()
                    .set_target_width(1600)
                    .set_maximum_height(2400);
                let bitmap = page
                    .render_with_config(&render_config)
                    .context(format!("Failed to render page {} with pdfium", page_num))?;
                let dynamic_image = bitmap.as_image();
                let image_bytes = Self::image_to_bytes(&dynamic_image)?;
                Self::save_page_image(&image_bytes, &storage_path, page_num);
                info!(
                    "Rendered page {} with pdfium ({} bytes)",
                    page_num,
                    image_bytes.len()
                );
                return Ok(image_bytes);
            }
        }

        // Tertiary: pdf2image, the original on-demand method
        let pdf = PDF::from_bytes(pdf_content.to_vec())
            .map_err(|e| anyhow::anyhow!("Failed to load PDF with pdf2image: {}", e))?;

        let page_images = pdf
            .render(Pages::Range(page_num as u32..=page_num as u32), None)
            .map_err(|e| {
                anyhow::anyhow!("Failed to render page {} with pdf2image: {}", page_num, e)
            })?;
        let image = page_images
            .first()
            .ok_or_else(|| anyhow::anyhow!("Page {} rendered no image", page_num))?;
        let image_bytes = Self::image_to_bytes(image)?;
        Self::save_page_image(&image_bytes, &storage_path, page_num);
        Ok(image_bytes)
    }

    pub fn convert_pdf_with_pdf2image(
        pdf_content: &[u8],
        document_name: &str,
        settings: &EnvironmentSettings,
    ) -> Result<Vec<Vec<u8>>> {
        info!("Using pdf2image for PDF conversion (tertiary fallback)");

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

        // Try to load PDF with pdf2image
        let pdf = match PDF::from_bytes(pdf_content.to_vec()) {
            Ok(pdf) => pdf,
            Err(e) => {
                let error_msg = format!("Failed to load PDF with pdf2image: {}", e);
                error!("{}", error_msg);

                if e.to_string().contains("encryption") || e.to_string().contains("password") {
                    return Err(anyhow::anyhow!(
                        "PDF appears to be encrypted or password-protected. Error: {}",
                        e
                    ));
                }

                return Err(anyhow::anyhow!(
                    "Failed to process PDF with pdf2image - unsupported format, corruption, or encryption. Error: {}",
                    e
                ));
            }
        };

        let page_count = pdf.page_count() as usize;
        info!("PDF has {} pages (pdf2image)", page_count);

        let mut images = Vec::new();
        let timestamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs();

        for page_num in 1..=page_count {
            // Check if this page is already cached
            if let Some(cached_image) =
                get_cached_page_image(page_num, &storage_path, settings.vision_pdf_to_img_ttl)
            {
                info!(
                    "Using cached image for page {} ({} bytes)",
                    page_num,
                    cached_image.len()
                );
                images.push(cached_image);
                continue;
            }

            info!(
                "Converting page {} of {} with pdf2image",
                page_num, page_count
            );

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
                        info!(
                            "Successfully converted page {} ({} bytes) with pdf2image",
                            page_num,
                            image_bytes.len()
                        );
                    }
                }
                Err(e) => {
                    error!("Failed to render page {} with pdf2image: {}", page_num, e);
                    return Err(anyhow::anyhow!("Failed to render page {}: {}", page_num, e));
                }
            }
        }

        info!(
            "Successfully converted {} pages to images using pdf2image",
            images.len()
        );
        Ok(images)
    }

    /// Quaternary fallback: ImageMagick convert command
    pub fn convert_pdf_with_imagemagick(
        pdf_content: &[u8],
        document_name: &str,
        _settings: &EnvironmentSettings,
    ) -> Result<Vec<Vec<u8>>> {
        info!("Using ImageMagick for PDF conversion (quaternary fallback)");

        // Create PDF-specific storage directory
        let doc_prefix = document_name.replace(['/', '\\', ' ', '.'], "_");
        let storage_path = format!("server/data/temp/vision/{}", doc_prefix);
        if let Err(e) = fs::create_dir_all(&storage_path) {
            error!("Failed to create storage directory {}: {}", storage_path, e);
        }

        // Write PDF content to temporary file
        let mut temp_file = NamedTempFile::new().context("Failed to create temporary file")?;
        std::io::Write::write_all(&mut temp_file, pdf_content)
            .context("Failed to write PDF to temporary file")?;

        let temp_path = temp_file.path();

        let output = Command::new("convert")
            .args([
                "-density",
                "200",
                "-quality",
                "90",
                temp_path.to_str().unwrap(),
                &format!("{}/page-%03d.jpg", storage_path),
            ])
            .output();

        if let Ok(output) = output {
            if output.status.success() {
                let images = Self::collect_generated_images(&storage_path)?;
                if !images.is_empty() {
                    info!(
                        "Successfully converted {} pages using ImageMagick",
                        images.len()
                    );
                    return Ok(images);
                }
            } else {
                warn!(
                    "ImageMagick convert failed: {}",
                    String::from_utf8_lossy(&output.stderr)
                );
            }
        } else {
            warn!("ImageMagick convert not available");
        }

        Err(anyhow::anyhow!("ImageMagick fallback method failed"))
    }

    /// Legacy fallback method (kept for backwards compatibility)
    /// Now calls the full fallback chain
    pub fn convert_pdf_with_fallback(
        pdf_content: &[u8],
        document_name: &str,
        settings: &EnvironmentSettings,
    ) -> Result<Vec<Vec<u8>>> {
        info!("Using fallback chain for PDF conversion");

        // Try pdfium first (secondary)
        match Self::convert_pdf_with_pdfium(pdf_content, document_name, settings) {
            Ok(images) => return Ok(images),
            Err(e) => warn!("Pdfium fallback failed: {}", e),
        }

        // Try pdf2image (tertiary)
        match Self::convert_pdf_with_pdf2image(pdf_content, document_name, settings) {
            Ok(images) => return Ok(images),
            Err(e) => warn!("pdf2image fallback failed: {}", e),
        }

        // Try ImageMagick (quaternary)
        match Self::convert_pdf_with_imagemagick(pdf_content, document_name, settings) {
            Ok(images) => return Ok(images),
            Err(e) => warn!("ImageMagick fallback failed: {}", e),
        }

        Err(anyhow::anyhow!(
            "All PDF conversion methods failed. Ensure pdftoppm (poppler-utils), libpdfium, or ImageMagick is installed."
        ))
    }

    pub fn encode_image_to_base64(image_data: &[u8]) -> String {
        general_purpose::STANDARD.encode(image_data)
    }

    fn image_to_bytes(image: &DynamicImage) -> Result<Vec<u8>> {
        let mut buffer = Vec::new();
        let mut cursor = Cursor::new(&mut buffer);

        image
            .write_to(&mut cursor, ImageFormat::Jpeg)
            .context("Failed to encode image as JPEG")?;

        Ok(buffer)
    }

    /// Decode a rendered page, turn it clockwise, re-encode as JPEG. The pure
    /// half of [`Self::upright_page_image`]; an angle outside 90/180/270 leaves
    /// the bytes untouched.
    fn rotate_image_bytes(image_bytes: &[u8], cw_degrees: u16) -> Result<Vec<u8>> {
        let decoded = image::ImageReader::new(Cursor::new(image_bytes))
            .with_guessed_format()
            .context("Failed to guess the page image format for rotation")?
            .decode()
            .context("Failed to decode the page image for rotation")?;
        let rotated = match cw_degrees {
            90 => decoded.rotate90(),
            180 => decoded.rotate180(),
            270 => decoded.rotate270(),
            _ => return Ok(image_bytes.to_vec()),
        };
        Self::image_to_bytes(&rotated)
    }

    /// Rotate a rendered page clockwise so the text carrying most of its
    /// characters reads upright.
    ///
    /// `cw_degrees` is the page's dominant draw direction
    /// (`pdf_text_extract::dominant_rotation`): 0 leaves the render untouched,
    /// 90/180/270 turn it. A page drawn at a quarter turn renders sideways even
    /// with `/Rotate` 0, because the renderer honours `/Rotate` and not the
    /// direction the glyphs were drawn in.
    ///
    /// Bytes that cannot be decoded come back as they are, logged: a page that
    /// cannot be rotated still reaches vision, sideways, which is the behaviour
    /// before this correction existed.
    pub fn upright_page_image(image_bytes: &[u8], cw_degrees: u16, page_num: usize) -> Vec<u8> {
        if cw_degrees == 0 {
            return image_bytes.to_vec();
        }
        match Self::rotate_image_bytes(image_bytes, cw_degrees) {
            Ok(bytes) => bytes,
            Err(e) => {
                warn!(
                    "Page {} could not be rotated {} degrees clockwise, sending the render as-is: {}",
                    page_num, cw_degrees, e
                );
                image_bytes.to_vec()
            }
        }
    }

    fn cleanup_old_images(storage_path: &str, ttl_seconds: u64) -> Result<()> {
        let current_time = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .context("Failed to get current time")?
            .as_secs();

        let entries = match fs::read_dir(storage_path) {
            Ok(entries) => entries,
            Err(_) => return Ok(()), // Directory may not exist yet
        };

        for entry in entries {
            if let Ok(entry) = entry
                && let Some(filename) = entry.file_name().to_str()
                && filename.ends_with(".jpg")
                && let Some(timestamp_str) = filename.split("_t").nth(1)
                && let Ok(file_timestamp) = timestamp_str.replace(".jpg", "").parse::<u64>()
                && current_time - file_timestamp > ttl_seconds
            {
                if let Err(e) = fs::remove_file(entry.path()) {
                    error!("Failed to remove old image {}: {}", filename, e);
                } else {
                    info!("Removed old image: {}", filename);
                }
            }
        }

        Ok(())
    }

    pub fn log_pdf_page_info(page_num: usize, image_size: usize) {
        info!("Page {}: Generated image of {} bytes", page_num, image_size);
    }

    /// Collect generated images from directory
    fn collect_generated_images(storage_path: &str) -> Result<Vec<Vec<u8>>> {
        let mut images = Vec::new();

        let entries = fs::read_dir(storage_path).context("Failed to read storage directory")?;

        let mut image_files: Vec<_> = entries
            .filter_map(|entry| entry.ok())
            .filter(|entry| {
                entry
                    .file_name()
                    .to_str()
                    .map(|name| name.ends_with(".jpg") || name.ends_with(".jpeg"))
                    .unwrap_or(false)
            })
            .collect();

        // Sort by filename to maintain page order
        image_files.sort_by_key(|entry| entry.file_name());

        for entry in image_files {
            let image_data = fs::read(entry.path()).context("Failed to read generated image")?;
            images.push(image_data);
            info!(
                "Collected image: {} ({} bytes)",
                entry.file_name().to_string_lossy(),
                images.last().unwrap().len()
            );
        }

        info!(
            "Successfully collected {} images from command-line method",
            images.len()
        );
        Ok(images)
    }
}

#[cfg(test)]
mod pdf_figure_image_tests;

#[cfg(test)]
mod pdf_rotation_tests;
