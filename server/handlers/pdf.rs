// handlers::pdf;

use anyhow::{Context, Result};
use log::{debug, info, warn};
use lopdf::Document;
use pdfium_render::prelude::*;
use std::io::{Cursor, Write};
use std::process::Command;
use tempfile::NamedTempFile;

pub fn extract_text_from_pdf(pdf_content: &[u8]) -> Result<String> {
    debug!("Extracting text from PDF");
    let mut extracted_text = String::new();

    // Step 1: Extract embedded text
    let embedded_text = extract_embedded_text(pdf_content)?;
    extracted_text.push_str(&embedded_text);

    // Step 2: OCR is disabled for PDFs as Tesseract doesn't support PDF format directly
    // OCR would require converting PDF pages to images first
    debug!("OCR skipped for PDF - embedded text extraction used instead");

    if extracted_text.trim().is_empty() {
        warn!("No text could be extracted from the PDF - file may be corrupt or image-only");
        Ok("[PDF content could not be extracted - PDF parsing library encountered issues with this file format]".to_string())
    } else {
        info!(
            "Successfully extracted {} characters from PDF",
            extracted_text.len()
        );
        Ok(extracted_text)
    }
}

fn extract_embedded_text(pdf_content: &[u8]) -> Result<String> {
    let doc = Document::load_from(Cursor::new(pdf_content)).context("Failed to load PDF")?;
    let mut full_text = String::new();

    // Process each page
    for (page_num, _) in doc.get_pages() {
        if let Ok(text) = doc.extract_text(&[page_num]) {
            full_text.push_str(&text);
            full_text.push('\n');
        }
    }

    if full_text.trim().is_empty() {
        warn!("No embedded text extracted from PDF");
    } else {
        info!(
            "Successfully extracted {} characters of embedded text",
            full_text.len()
        );
    }

    Ok(full_text)
}

pub fn get_pdf_page_count(pdf_content: &[u8]) -> Result<usize> {
    let doc = Document::load_from(Cursor::new(pdf_content)).context("Failed to load PDF")?;
    Ok(doc.get_pages().len())
}

/// Page count for the hybrid path, through every counter the pipeline
/// already trusts: lopdf, then pdfium, then pdfinfo.
///
/// lopdf refuses structurally odd but perfectly readable PDFs: a `%%EOF`
/// glued to the startxref value, an xref header with stray spaces. Those
/// documents render fine everywhere else, and a bare lopdf gate used to
/// kill the whole document before a single page was read (issue #3). The
/// first tier that answers wins. The error only fires when every tier
/// fails, and it carries every tier's cause so the log shows why each one
/// gave up.
pub fn get_pdf_page_count_with_fallback(pdf_content: &[u8]) -> Result<usize> {
    let mut causes: Vec<String> = Vec::new();

    match get_pdf_page_count(pdf_content) {
        Ok(count) => return Ok(count),
        Err(e) => causes.push(format!("lopdf: {e:#}")),
    }

    match pdfium_page_count(pdf_content) {
        Ok(count) => return Ok(count),
        Err(e) => causes.push(format!("pdfium: {e:#}")),
    }

    match pdfinfo_page_count(pdf_content) {
        Ok(count) => return Ok(count),
        Err(e) => causes.push(format!("pdfinfo: {e:#}")),
    }

    Err(anyhow::anyhow!(
        "Failed to count PDF pages in every fallback tier: {}",
        causes.join("; ")
    ))
}

fn pdfium_page_count(pdf_content: &[u8]) -> Result<usize> {
    let pdfium = Pdfium::new(
        Pdfium::bind_to_library(Pdfium::pdfium_platform_library_name_at_path("./"))
            .or_else(|_| Pdfium::bind_to_system_library())
            .context("Failed to bind to Pdfium library. Ensure libpdfium is installed.")?,
    );
    let document = pdfium
        .load_pdf_from_byte_slice(pdf_content, None)
        .context("Failed to load PDF with pdfium")?;
    Ok(document.pages().len() as usize)
}

fn pdfinfo_page_count(pdf_content: &[u8]) -> Result<usize> {
    let mut temp_file =
        NamedTempFile::new().context("Failed to create temporary file for pdfinfo")?;
    temp_file
        .write_all(pdf_content)
        .context("Failed to write PDF bytes for pdfinfo")?;
    let output = Command::new("pdfinfo")
        .arg(temp_file.path())
        .output()
        .context("Failed to run pdfinfo. Ensure poppler-utils is installed.")?;
    if !output.status.success() {
        anyhow::bail!(
            "pdfinfo exited with {}: {}",
            output.status,
            String::from_utf8_lossy(&output.stderr).trim()
        );
    }
    String::from_utf8_lossy(&output.stdout)
        .lines()
        .find_map(|line| line.strip_prefix("Pages:")?.trim().parse::<usize>().ok())
        .context("pdfinfo output did not carry a Pages line")
}

#[cfg(test)]
mod pdf_page_count_tests;
