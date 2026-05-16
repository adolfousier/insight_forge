// utils/vision_stats.rs

use log::{error, info, warn};
use std::time::{Duration, Instant};

#[derive(Debug, Clone)]
pub struct PageResult {
    pub page_num: usize,
    pub duration: Duration,
    pub success: bool,
    pub failure_reason: Option<String>,
}

#[derive(Debug)]
pub struct DocumentStats {
    pub document_name: String,
    pub start_time: Instant,
    pub total_pages: usize,
    pub page_results: Vec<PageResult>,
}

#[derive(Debug)]
pub struct VisionStats {
    pub overall_start: Instant,
    pub documents: Vec<DocumentStats>,
}

impl VisionStats {
    pub fn new() -> Self {
        Self {
            overall_start: Instant::now(),
            documents: Vec::new(),
        }
    }

    pub fn start_document(&mut self, document_name: String, total_pages: usize) {
        info!(
            "📄 Starting vision processing for document: {} ({} pages)",
            document_name, total_pages
        );
        self.documents.push(DocumentStats {
            document_name,
            start_time: Instant::now(),
            total_pages,
            page_results: Vec::new(),
        });
    }

    pub fn record_page_result(&mut self, page_num: usize, duration: Duration, content: &str) {
        if let Some(current_doc) = self.documents.last_mut() {
            let (success, failure_reason) = Self::analyze_content(content);

            let result = PageResult {
                page_num,
                duration,
                success,
                failure_reason: failure_reason.clone(),
            };

            if success {
                info!(
                    "✅ Page {} completed in {:.2}s ({} chars)",
                    page_num,
                    duration.as_secs_f64(),
                    content.len()
                );
            } else {
                warn!(
                    "❌ Page {} failed in {:.2}s - {}",
                    page_num,
                    duration.as_secs_f64(),
                    failure_reason.unwrap_or_else(|| "Unknown error".to_string())
                );
            }

            current_doc.page_results.push(result);
        }
    }

    pub fn finish_document(&mut self) {
        if let Some(current_doc) = self.documents.last() {
            let doc_duration = current_doc.start_time.elapsed();
            let successful_pages = current_doc
                .page_results
                .iter()
                .filter(|p| p.success)
                .count();
            let failed_pages = current_doc.total_pages - successful_pages;

            info!(
                "📊 Document '{}' completed in {:.2}s - {}/{} pages successful",
                current_doc.document_name,
                doc_duration.as_secs_f64(),
                successful_pages,
                current_doc.total_pages
            );

            if failed_pages > 0 {
                warn!(
                    "⚠️  {} pages failed in document '{}'",
                    failed_pages, current_doc.document_name
                );
            }
        }
    }

    pub fn print_final_summary(&self) {
        let total_duration = self.overall_start.elapsed();
        let total_documents = self.documents.len();
        let total_pages: usize = self.documents.iter().map(|d| d.total_pages).sum();
        let successful_pages: usize = self
            .documents
            .iter()
            .map(|d| d.page_results.iter().filter(|p| p.success).count())
            .sum();
        let failed_pages = total_pages - successful_pages;

        info!("🎯 VISION PROCESSING SUMMARY");
        info!("⏱️  Total time: {:.2}s", total_duration.as_secs_f64());
        info!("📚 Documents processed: {}", total_documents);
        info!(
            "📄 Total pages: {} (✅ {} successful, ❌ {} failed)",
            total_pages, successful_pages, failed_pages
        );

        if failed_pages > 0 {
            error!("🚨 FAILURE BREAKDOWN:");
            for doc in &self.documents {
                let doc_failures: Vec<_> = doc.page_results.iter().filter(|p| !p.success).collect();

                if !doc_failures.is_empty() {
                    error!(
                        "  📄 {}: {} failed pages",
                        doc.document_name,
                        doc_failures.len()
                    );
                    for failure in doc_failures {
                        error!(
                            "    - Page {}: {}",
                            failure.page_num,
                            failure
                                .failure_reason
                                .as_ref()
                                .unwrap_or(&"Unknown error".to_string())
                        );
                    }
                }
            }
        }

        // Performance stats
        if successful_pages > 0 {
            let avg_time_per_page: f64 = self
                .documents
                .iter()
                .flat_map(|d| &d.page_results)
                .filter(|p| p.success)
                .map(|p| p.duration.as_secs_f64())
                .sum::<f64>()
                / successful_pages as f64;

            info!(
                "📈 Average time per successful page: {:.2}s",
                avg_time_per_page
            );
        }
    }

    fn analyze_content(content: &str) -> (bool, Option<String>) {
        let content_lower = content.to_lowercase();

        // Check for our own error messages first
        if content_lower.contains("all 6 attempts failed") {
            return (false, Some("All API attempts exhausted".to_string()));
        }

        if content_lower.contains("both primary and fallback") {
            return (false, Some("All API models failed".to_string()));
        }

        if content_lower.contains("openrouter") || content_lower.contains("groq failed") {
            return (false, Some("API provider error".to_string()));
        }

        // Check for failure indicators
        if content_lower.contains("i'm sorry") {
            return (false, Some("API apologetic response".to_string()));
        }

        if content_lower.contains("cannot extract content") {
            return (false, Some("Content extraction failed".to_string()));
        }

        if content_lower.contains("don't have access") {
            return (false, Some("Access denied response".to_string()));
        }

        if content_lower.contains("my capabilities are limited") {
            return (false, Some("Capability limitation response".to_string()));
        }

        if content_lower.contains("without the image")
            || content_lower.contains("image were visible")
        {
            return (false, Some("Image not received by API".to_string()));
        }

        if content_lower.contains("image placeholder") {
            return (false, Some("Image placeholder response".to_string()));
        }

        // Check for very short responses (likely errors)
        if content.trim().len() < 30 {
            return (false, Some("Response too short".to_string()));
        }

        (true, None)
    }
}
