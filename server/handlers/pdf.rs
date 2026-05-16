// handlers::pdf;

use anyhow::{Context, Result};
use log::{debug, info, warn};
use lopdf::Document;
use std::io::Cursor;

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
