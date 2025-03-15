// handlers::pdf;

use anyhow::{Context, Result};
use log::{debug, info, warn};
use lopdf::Document;
use std::io::Cursor;
use tesseract::Tesseract;

pub fn extract_text_from_pdf(pdf_content: &[u8]) -> Result<String> {
    debug!("Extracting text from PDF");
    let mut extracted_text = String::new();

    // Step 1: Extract embedded text
    let embedded_text = extract_embedded_text(pdf_content)?;
    extracted_text.push_str(&embedded_text);

    // Step 2: Perform OCR on the entire PDF
    let ocr_text = perform_ocr_on_pdf(pdf_content)?;

    // Combine results
    if !ocr_text.is_empty() {
        if !extracted_text.is_empty() {
            extracted_text.push_str("\n\n--- OCR Results ---\n\n");
        }
        extracted_text.push_str(&ocr_text);
    }

    if extracted_text.trim().is_empty() {
        anyhow::bail!("No text could be extracted from the PDF");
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

fn perform_ocr_on_pdf(pdf_content: &[u8]) -> Result<String> {
    debug!("Attempting OCR on PDF");
    // Initialize Tesseract
    let mut tesseract =
        Tesseract::new(None, Some("eng")).context("Failed to initialize Tesseract")?;

    // Set the PDF content in Tesseract
    tesseract = tesseract
        .set_image_from_mem(pdf_content)
        .context("Failed to set PDF for OCR")?;

    let text = tesseract.get_text().context("Failed to get OCR text")?;

    if text.trim().is_empty() {
        warn!("OCR extracted empty text from PDF");
    } else {
        info!(
            "Successfully extracted {} characters from PDF using OCR",
            text.len()
        );
    }

    Ok(text)
}
