# Neura Website Scraper & FAQ Generator
A powerful tool for automatically scraping websites, processing PDFs, and generating FAQs using the GROQ API.

## Table of Contents
- [Overview](#overview)
- [Features](#features)
- [Prerequisites](#prerequisites)
- [Configuration](#configuration)
- [System Requirements](#system-requirements)
- [Usage](#usage)
  - [Running with Docker](#running-with-docker)
  - [Interactive Usage](#interactive-usage)
  - [Output Files](#output-files)
- [Technical Details](#technical-details)
  - [Scraping Process](#scraping-process)
  - [PDF Processing](#pdf-processing)
  - [FAQ Generation](#faq-generation)
  - [Data Persistence](#data-persistence)
  - [Error Handling](#error-handling)
- [Development](#development)
  - [Key Components](#key-components)
  - [Building from Source](#building-from-source)
  - [Docker Build](#docker-build)
- [Best Practices](#best-practices)
- [Troubleshooting](#troubleshooting)
- [Maintenance](#maintenance)
- [Security Considerations](#security-considerations)
- [Tech Stack and Dependencies](#tech-stack-and-dependencies)

## Overview
Neura Website Scraper & FAQ Generator is a Rust-based application that automates the process of scraping web content, processing PDFs, and generating FAQs. It uses Selenium WebDriver for reliable web scraping, OCR capabilities for PDF text extraction, and the GROQ API for intelligent FAQ generation.

## Features
- 🌐 Automated website scraping with JavaScript rendering support
- 📄 PDF processing with OCR capabilities
- 📝 Conversion of HTML content to Markdown
- ❓ AI-powered FAQ generation using GROQ
- 🔄 Intelligent content processing and cleaning
- 📂 Organized content storage structure
- 🐳 Containerized deployment with Docker

## Prerequisites
- Docker and Docker Compose
- Chrome WebDriver (running on port 9515)
- GROQ API key
- Tesseract OCR (for PDF processing)
- poppler-utils (for PDF to image conversion)

## Configuration
Create a `.env` file with the following variables:
```env
GROQ_API_KEY=your_groq_api_key
CONTAINER_NAME=your_container_name
PORT=desired_port_number
```

## System Requirements
The Docker container is configured with the following resource limits:
- CPU: 0.8 cores
- Memory: 2GB

## Usage

### Running with Docker
1. Build and start the container:
```bash
docker-compose up -d
```

### Interactive Usage
When running the application, you'll be prompted to:
1. Specify the number of FAQs you want per page
2. Enter URLs to scrape or paths to PDF files (one per line)
3. Press Enter twice when done entering URLs/paths

### Output Files
For each scraped URL or processed PDF, the system generates:
- `{url_or_filename}_full.md`: Complete raw HTML content or PDF text
- `{url_or_filename}_cleaned.md`: Cleaned HTML content or processed PDF text
- `{url_or_filename}.md`: Converted Markdown content
- `faq_{url_or_filename}.md`: Generated FAQs

## Technical Details

### Scraping Process
1. Uses Chrome WebDriver with custom user agent
2. Implements scroll-to-bottom functionality
3. Waits for content loading (1.5s delay)
4. Processes and cleans HTML content

### PDF Processing
1. Extracts embedded text from PDF using lopdf
2. Performs OCR on PDF content using Tesseract
3. Combines extracted text and OCR results

### FAQ Generation
- Utilizes GROQ API for intelligent FAQ generation
- Customizable number of FAQs per page
- Markdown format output

### Data Persistence
- Docker volumes for persistent storage:
  - `./server/data/scraped_content:/usr/server/app/server/data/scraped_content`
  - `./server/data/faq:/usr/server/app/server/data/faq`

### Error Handling
- Comprehensive error handling with detailed messages
- Automatic retry mechanism for failed requests
- Graceful handling of existing files

## Development

### Key Components
- `main.rs`: Application entry point and orchestration
- `scraper.rs`: Web scraping functionality
- `pdf_handler.rs`: PDF processing and OCR
- `faq_writer.rs`: FAQ file management
- `compose.yml`: Docker configuration

### Building from Source
1. Clone the repository
2. Install Rust and required dependencies
3. Run with cargo:
```bash
cargo run
```

### Docker Build
```bash
docker build -t neuradockeralert .
```

## Best Practices
1. Monitor resource usage, especially for large-scale scraping and PDF processing
2. Respect websites' robots.txt and rate limiting
3. Regular backup of the data directories
4. Monitor GROQ API usage and costs

## Troubleshooting
1. **WebDriver Connection Issues**
   - Ensure Chrome WebDriver is running on port 9515
   - Check network connectivity

2. **Memory Issues**
   - Monitor Docker memory usage
   - Adjust memory limits in compose.yml if needed

3. **FAQ Generation Failures**
   - Verify GROQ API key validity
   - Check API rate limits
   - Review input content size

4. **PDF Processing Issues**
   - Ensure Tesseract OCR is properly installed
   - Check PDF file integrity
   - Install required dependencies:
     ```bash
     sudo apt-get update
     sudo apt-get install tesseract-ocr libtesseract-dev libleptonica-dev poppler-utils
     ```

5. **Dependency Installation**
   - If building outside of Docker, ensure all required dependencies are installed:
     ```bash
     sudo apt-get update
     sudo apt-get install tesseract-ocr libtesseract-dev libleptonica-dev poppler-utils
     ```

## Maintenance
The application is configured to restart automatically (`restart: always`) and includes resource limits to prevent system overload.

## Security Considerations
- Store API keys securely using environment variables
- Regular security updates for dependencies
- Monitor and log access patterns
- Implement rate limiting for production deployments

## Changelogs

### v0.3.4 (2025-12-13)
**Vision Processing Enhancement with Additional Metadata**
- **Improved Vision Prompt and Added Page Count and Document Name**: Now each vision result has appened to the end page count, total and document name.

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

## Tech Stack and Dependencies

1. **Rust**: The core programming language used for building the application.
   - Provides high performance and memory safety.

2. **Selenium WebDriver**: Used for web scraping with JavaScript support.
   - Allows interaction with web browsers for dynamic content scraping.

3. **lopdf**: A Rust library for parsing and manipulating PDF files.
   - Used for extracting embedded text from PDFs.

4. **Tesseract**: An OCR engine used for extracting text from images in PDFs.
   - Enables text extraction from scanned documents or image-based PDFs.

5. **GROQ API**: Used for generating FAQs from the extracted content.
   - Provides AI-powered question generation and answering capabilities.

6. **anyhow**: A Rust library for flexible error handling.
   - Simplifies error management across the application.

7. **tokio**: An asynchronous runtime for Rust.
   - Enables efficient handling of concurrent operations.

8. **reqwest**: An HTTP client for Rust.
   - Used for making API requests to GROQ.

9. **serde**: A framework for serializing and deserializing Rust data structures.
   - Facilitates working with JSON data from APIs.

10. **log**: A logging facade for Rust.
    - Provides a flexible logging system for the application.

11. **dotenv**: A Rust library for loading environment variables from a file.
    - Manages configuration and sensitive data.

12. **Docker**: Used for containerization and deployment.
    - Ensures consistent runtime environment across different systems.

This tech stack combines powerful libraries and tools to create a robust, efficient, and versatile web scraping and FAQ generation system, now with added support for PDF processing and OCR capabilities.
