// handlers::pdf;

use anyhow::{Context, Result};
use lopdf::Document;
use std::io::Cursor;
use tesseract::Tesseract;

pub fn extract_text_from_pdf(pdf_content: &[u8]) -> Result<String> {
    let doc = Document::load_from(Cursor::new(pdf_content)).context("Failed to load PDF")?;

    let mut full_text = String::new();

    // Process each page
    for (page_num, _) in doc.get_pages() {
        if let Ok(text) = doc.extract_text(&[page_num]) {
            full_text.push_str(&text);
            full_text.push('\n');
        }
    }

    // If no text was extracted, try OCR
    if full_text.trim().is_empty() {
        full_text = perform_ocr_on_pdf(pdf_content).context("Failed to perform OCR")?;
    }

    Ok(full_text)
}

fn perform_ocr_on_pdf(pdf_content: &[u8]) -> Result<String> {
    // Initialize Tesseract
    let mut tesseract =
        Tesseract::new(None, Some("eng")).context("Failed to initialize Tesseract")?;

    // Set the PDF content in Tesseract
    tesseract = tesseract
        .set_image_from_mem(pdf_content)
        .context("Failed to set PDF for OCR")?;

    tesseract.get_text().context("Failed to get OCR text")
}
