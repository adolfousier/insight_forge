## Changelog

All notable changes to Neura Insight Forge will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

### v0.3.44 (2025-12-26)
**Filename Sanitization and Cleanup**
- **Added Filename Sanitization**: Implemented `sanitize_filename()` function that removes punctuation and replaces spaces with underscores in all generated filenames
- **Removed File Suffixes**: Eliminated redundant suffixes (`_structured_markdown`, `_raw_html`, `_raw_text_cleaned`) from filenames since files are already organized in separate directories
- **Cleaner File Organization**: Files now stored with sanitized base names in their respective directories:
  - `raw_html/{sanitized_filename}.md`
  - `raw_text_cleaned/{sanitized_filename}.md`
  - `structured_markdown/{sanitized_filename}.md`
- **Enhanced `url_to_filename()`**: Now automatically sanitizes all generated filenames for both local file URLs and HTTP/HTTPS URLs
- **Simplified `filename_to_url()`**: Removed suffix handling logic as files no longer use suffixes

**Impact**: Filenames are now cleaner and more consistent, with special characters removed and spaces replaced by underscores, making them easier to work with across different systems and command-line tools.

### v0.3.43 (2025-12-26)
**Page Marker Format Update**
- **Changed Page Marker Format**: Updated page markers from `# Page X` to `--- Page X ---` to avoid confusion with markdown headers
- **Updated Vision Client**: Modified `combine_vision_results()` in `vision_client.rs` to use new delimiter format
- **Updated Test Suite**: All test cases in `thinking_tag_remover.rs` updated to reflect new page marker format

### v0.3.42 (2025-12-19)
**Scraping Summary with Total Pages Processed**
- **Added Total Pages to Scraping Summary**: Scraping summary now displays total pages processed across all PDFs, providing visibility into actual workload
- **Enhanced `scrape_url` Return Type**: Now returns page count alongside content, enabling page tracking throughout the pipeline
- **Added `get_pdf_page_count` Function**: New utility function for non-vision PDF page counting using lopdf
- **Updated API Route**: `/api/scrape/urls` route updated to handle new return type

### v0.3.41 (2025-12-15)
**Vision Processing Retry Logic and Error Detection**
- **Enhanced Retry System**: Primary model now retries 3 times, then fallback model retries 3 times (6 total attempts) before failing
- **API Error Detection in Streaming Responses**: Added detection for error messages returned within streaming content (openrouter, groq failed, failed to process request patterns)
- **Fixed Error Storage Bug**: Error messages are no longer incorrectly stored as successful vision results in cache
- **Improved Stats Error Detection**: Added patterns to correctly identify and track failed pages in vision statistics
- **Switched to dotenvy**: Replaced dotenv crate with dotenvy for proper multiline .env file support

### v0.3.4 (2025-12-13)
**Vision Processing Enhancement with Additional Metadata**
- **Improved Vision Prompt and Added Page Count and Document Name**: Now each vision result has appended to the end page count, total and document name

### **v0.3.3** (2025-01-15)

**Vision Processing Enhancement with Model Fallback & Caching**
- **Implemented Model Fallback System**: Added automatic fallback mechanism for vision processing - if primary model fails 3 times, system automatically switches to fallback model (`NEURA_ROUTER_API_MODEL_FALLBACK`)
- **Vision Result Caching**: Implemented comprehensive caching system for vision processing results stored in `server/data/temp/vision_result/` with TTL support using existing `VISION_PDF_TO_IMG_TTL` setting
- **Resume Processing Capability**: Application can now resume vision processing from where it left off after restart by utilizing cached results
- **Enhanced Retry Logic**: Primary model attempts up to 3 retries with 1-second delays before falling back to secondary model
- **Improved Error Handling**: Better error reporting showing both primary and fallback model failures with detailed logging
- **Cache Management**: Automatic cleanup of expired vision cache files on startup with TTL-based expiration
- **Modular Architecture**: Added new `utils/vision_cache.rs` module for clean separation of caching functionality

**Technical Improvements**:
- Enhanced `VisionClient` with document tracking and cache integration
- Added `set_current_document()` method for proper cache key generation
- Implemented `get_cached_vision_result()` and `store_vision_result()` functions
- Added `cleanup_expired_vision_cache()` for automatic maintenance
- Integrated cache checks before API calls and storage after successful processing
- Maintained existing vision statistics and performance tracking

**Impact**: This update significantly improves vision processing reliability and efficiency by providing model redundancy and intelligent caching, reducing processing time for repeated operations and ensuring continuity across application restarts.

### **v0.3.2** (2025-08-10)

**Major PDF Processing Enhancement**
- **Fixed Critical PDF Vision Processing Bug**: Resolved "unable to extract encryption status" error that was preventing PDF-to-image conversion for non-encrypted PDFs
- **Implemented Robust PDF Processing Fallback System**: 
  - Primary: `pdf2image` crate for fast PDF-to-image conversion
  - Fallback: Command-line tools (`pdftoppm` from poppler-utils or ImageMagick `convert`) for when pdf2image fails
- **Enhanced Error Handling**: Added comprehensive error messages and validation using `lopdf` for PDF structure verification
- **High-Resolution Image Conversion**: Configured fallback tools to generate 200 DPI images for superior vision processing quality
- **Automatic Tool Detection**: System automatically detects and uses available PDF processing tools
- **Preserved Vision Processing Pipeline**: Maintains full image-to-text conversion for thousands of images per document
- **Added Dependencies**: 
  - `tempfile = "3.13.0"` for secure temporary file handling during fallback processing

**Technical Improvements**:
- Enhanced `PdfVisionProcessor::convert_pdf_with_fallback()` with command-line PDF conversion
- Updated error propagation in `process_pdf_with_vision()` to properly handle both primary and fallback failures
- Added `collect_generated_images()` helper for processing command-line generated image files
- Maintained existing caching and storage mechanisms for processed images

**Impact**: This update ensures reliable PDF processing for vision extraction, preventing failures on standard PDF documents and enabling processing of thousands of images per document for comprehensive content analysis.

### v0.3.1 (2025-08-09)

feat: enhanced PDF processing with Computer Vision with improved markdown formatting, better error handling, and fixed filename generation for local files

### v0.3.0 (2025-05-07)

feat: improved overall scrapping and added support to local files
