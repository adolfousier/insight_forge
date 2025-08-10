// handlers/pdf_markdown_generator.rs


use chrono::Utc;

pub struct PdfMarkdownGenerator;

impl PdfMarkdownGenerator {
    pub fn generate_page_markdown(page_content: String, page_num: usize) -> String {
        // Vision AI already includes page header, so just add metadata
        format!(
            "{}\n\n---\n*Generated from PDF page {} using vision extraction*\n",
            page_content.trim(),
            page_num
        )
    }
    
    pub fn combine_pages_to_document(pages: Vec<String>, filename: &str) -> String {
        let mut document = String::new();
        
        // Add document header
        document.push_str(&format!("# {}\n\n", filename));
        document.push_str(&format!("*Generated on {} using PDF vision extraction*\n\n", 
                                 Utc::now().format("%Y-%m-%d %H:%M:%S UTC")));
        document.push_str("---\n\n");
        
        // Add table of contents
        document.push_str("## Table of Contents\n\n");
        for (i, _) in pages.iter().enumerate() {
            document.push_str(&format!("- [Page {}](#page-{})\n", i + 1, i + 1));
        }
        document.push_str("\n---\n\n");
        
        // Add all pages (vision AI already includes page headers)
        for (i, page_content) in pages.iter().enumerate() {
            if i > 0 {
                document.push_str("\n\n---\n\n");
            }
            
            document.push_str(page_content.trim());
            document.push_str("\n");
        }
        
        // Add footer
        document.push_str("\n\n---\n");
        document.push_str(&format!("*Document contains {} pages*\n", pages.len()));
        document.push_str("*Extracted using AI vision processing for optimal accuracy*\n");
        
        document
    }
    
    pub fn add_document_metadata(content: String, filename: &str, page_count: usize) -> String {
        let mut metadata = String::new();
        
        metadata.push_str("---\n");
        metadata.push_str(&format!("title: \"{}\"\n", filename));
        metadata.push_str(&format!("pages: {}\n", page_count));
        metadata.push_str(&format!("extraction_method: \"vision_ai\"\n"));
        metadata.push_str(&format!("generated: \"{}\"\n", Utc::now().format("%Y-%m-%d %H:%M:%S UTC")));
        metadata.push_str("---\n\n");
        
        metadata.push_str(&content);
        metadata
    }
    
    pub fn create_page_summary(pages: &[String]) -> String {
        let mut summary = String::new();
        
        summary.push_str("# Document Summary\n\n");
        summary.push_str(&format!("This document contains {} pages extracted using AI vision processing.\n\n", pages.len()));
        
        summary.push_str("## Page Overview\n\n");
        for (i, page) in pages.iter().enumerate() {
            let preview = if page.len() > 100 {
                format!("{}...", &page[..100])
            } else {
                page.clone()
            };
            
            summary.push_str(&format!("**Page {}**: {}\n\n", i + 1, preview.trim()));
        }
        
        summary
    }
}