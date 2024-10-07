// handlers::pdf;

use anyhow::{Context, Result};
use image::DynamicImage;
use lopdf::Document;
use tesseract::Tesseract;

pub async fn extract_text_from_pdf(pdf_content: &[u8]) -> Result<String> {
    let mut text = String::new();

    // Parse the PDF document
    let doc = Document::load_mem(pdf_content).context("Failed to load PDF")?;

    // Extract text from each page
    for (_, page) in doc.get_pages() {
        let page_text = doc
            .extract_text(&[*page])
            .context("Failed to extract text from page")?;
        text.push_str(&page_text);
        text.push('\n');
    }

    // Extract text from images
    let image_text = extract_text_from_images(pdf_content).await?;
    text.push_str(&image_text);

    Ok(text)
}

async fn extract_text_from_images(pdf_content: &[u8]) -> Result<String> {
    let mut text = String::new();

    // Extract images from PDF
    let images = extract_images_from_pdf(pdf_content)?;

    // Initialize Tesseract
    let mut tesseract =
        Tesseract::new(None, Some("eng")).context("Failed to initialize Tesseract")?;

    // Perform OCR on each image
    for img in images {
        let img_text = tesseract
            .ocr_image(&img)
            .context("Failed to perform OCR on image")?;
        text.push_str(&img_text);
        text.push('\n');
    }

    Ok(text)
}

fn extract_images_from_pdf(pdf_content: &[u8]) -> Result<Vec<DynamicImage>> {
    let mut images = Vec::new();
    let doc = Document::load_mem(pdf_content).context("Failed to load PDF for image extraction")?;

    for (_page_num, page) in doc.get_pages() {
        if let Some(resources) = page.resources() {
            if let Some(xobjects) = resources.xobjects() {
                for (_name, &xobject_id) in xobjects.iter() {
                    if let Ok(xobject) = doc.get_object(xobject_id) {
                        if let Some(image_data) = xobject.as_stream() {
                            if let Ok(image) = image::load_from_memory(image_data) {
                                images.push(image);
                            }
                        }
                    }
                }
            }
        }
    }

    Ok(images)
}
