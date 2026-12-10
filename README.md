# Insight Forge
A powerful tool for automatically scraping websites, processing PDFs, and generating FAQs using AI.

## Table of Contents
- [Overview](#overview)
- [Features](#features)
- [Prerequisites](#prerequisites)
- [Configuration](#configuration)
- [System Requirements](#system-requirements)
- [Usage](#usage)
  - [Running with Docker](#running-with-docker)
  - [Release Binaries](#release-binaries)
  - [Interactive Usage](#interactive-usage)
  - [Output Files](#output-files)
- [Technical Details](#technical-details)
  - [Scraping Process](#scraping-process)
  - [PDF Processing](#pdf-processing)
  - [Hybrid PDF Extraction (VAR)](#hybrid-pdf-extraction-var)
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
Insight Forge is a Rust-based application that automates web scraping, PDF processing, and FAQ generation. It uses headless Chrome for web scraping, exact PDF text extraction with selective vision reading for documents, and AI APIs for FAQ generation.

## Features
- 🌐 Automated website scraping with JavaScript rendering support
- 📄 Vision-Augmented Reading (VAR) for structured PDF text and visual content
- 🧾 Exact text layers preserved for chunking and embeddings
- 📝 Conversion of HTML content to Markdown
- ❓ AI-powered FAQ generation using GROQ
- 🔄 Intelligent content processing and cleaning
- 📂 Organized content storage structure
- 🐳 Containerized deployment with Docker

## Prerequisites
- Docker and Docker Compose
- Chrome WebDriver running on port 9515 for web scraping
- GROQ API key
- Tesseract and Leptonica development libraries for native builds
- Poppler utilities for PDF page and figure rendering

## Configuration
Copy `.env.example` to `.env` and fill in your values:
```bash
cp .env.example .env
```

### Required Variables
| Variable | Description |
|----------|-------------|
| `API_KEY` | Secret key for authenticating API requests to Insight Forge |
| `OPENAI_COMPATIBLE_API_URL` | Base URL for your OpenAI-compatible API endpoint, including the chat completions path |
| `GROQ_API_KEY` | Groq API key for FAQ generation |
| `DATABASE_URL` | PostgreSQL connection string |
| `LANGFUSE_PUBLIC_KEY` | Langfuse public key for observability |
| `LANGFUSE_SECRET_KEY` | Langfuse secret key for observability |
| `LANGFUSE_BASE_URL` | Langfuse instance URL (default: `https://cloud.langfuse.com`) |

### Optional Variables
| Variable | Default | Description |
|----------|---------|-------------|
| `MODE` | `cli` | Run mode: `cli` or `api` |
| `APP_PORT` | `11111` | Server port |
| `IF_UI_BASE_URL` | `http://localhost:3000` | UI base URL for CORS |
| `OPENAI_COMPATIBLE_MODEL` | `openrouter/xiaomi/mimo-v2.5` | Primary model for AI tasks |
| `OPENAI_COMPATIBLE_MODEL_FALLBACK` | `openrouter/openai/gpt-5.4-nano` | Fallback model |
| `OPENAI_COMPATIBLE_MODEL_MAX_TOKENS` | `65000` | Maximum tokens requested from the model |
| `OPENAI_COMPATIBLE_STREAM_ENABLED` | `true` | Enable streaming responses |
| `VISION_EXTRACTION_ENABLED` | `false` | Enable the `vision` or `hybrid` PDF path |
| `PDF_EXTRACTION_MODE` | `vision` | PDF extraction mode: `vision` or `hybrid`; unknown values fall back to `vision` with a warning |
| `VISION_PROMPT` | Built-in extraction prompt | Override the prompt used for full-page vision reading |
| `VISION_PDF_TO_IMG_TTL` | `3600` | PDF image and vision-result cache TTL in seconds |
| `FAQ_ENABLED` | `true` | Enable FAQ generation |
| `CONTAINER_NAME` | `insight-forge-server:v0.3.4` | Docker container image name |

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

### Release Binaries
Tagged releases include the `insight_forge` binary in platform-specific archives:

| Target | Archive |
|--------|---------|
| Linux x86_64 | `insight_forge-x86_64-unknown-linux-gnu.tar.gz` |
| Linux ARM64 | `insight_forge-aarch64-unknown-linux-gnu.tar.gz` |
| macOS Intel | `insight_forge-x86_64-apple-darwin.tar.gz` |
| macOS Apple Silicon | `insight_forge-aarch64-apple-darwin.tar.gz` |
| Windows x86_64 | `insight_forge-x86_64-pc-windows-msvc.zip` |

Download the matching archive from [GitHub Releases](https://github.com/adolfousier/insight_forge/releases), extract it, and run `insight_forge` or `insight_forge.exe`. The archive contains the application binary. Chrome WebDriver, Poppler, Tesseract, PostgreSQL, configuration, and API credentials remain external requirements.

### Interactive Usage
When running the application, you'll be prompted to:
1. Specify the number of FAQs you want per page
2. Enter URLs to scrape or paths to PDF files (one per line)
3. Press Enter twice when done entering URLs/paths

### Output Files
For each scraped URL or processed PDF, the system generates files with sanitized filenames (spaces replaced with underscores, punctuation removed) in separate directories:
- `raw_html/{sanitized_filename}.md`: Complete raw HTML content or PDF text
- `raw_text_cleaned/{sanitized_filename}.md`: Cleaned HTML content or processed PDF text
- `structured_markdown/{sanitized_filename}.md`: Converted Markdown content
- `structured_markdown/images/<document>/`: Selected figure-page renders kept for human validation in hybrid mode
- `faq/faq_{sanitized_filename}.md`: Generated FAQs

Figure renders stay inside their document's image directory. They are not attached or linked in the chunkable Markdown. Hybrid Markdown contains the exact PDF text layer and the vision model's textual reading, so downstream chunks and embeddings receive visual information as text.

**Note**: Filenames are automatically sanitized to remove special characters and replace spaces with underscores for cross-platform compatibility.

## Technical Details

### Scraping Process
1. Uses Chrome WebDriver with custom user agent
2. Implements scroll-to-bottom functionality
3. Waits for content loading (1.5s delay)
4. Processes and cleans HTML content

### PDF Processing
`VISION_EXTRACTION_ENABLED` and `PDF_EXTRACTION_MODE` select one of three paths:

| Configuration | Behavior |
|---------------|----------|
| `VISION_EXTRACTION_ENABLED=false` | Extract the embedded text layer with lopdf. Vision is not used. |
| Vision enabled with `PDF_EXTRACTION_MODE=vision` | Render every page and read it with the configured vision model. This is the default when vision is enabled. |
| Vision enabled with `PDF_EXTRACTION_MODE=hybrid` | Use Vision-Augmented Reading: exact text first, with vision only where it adds visual information. |

An unset or unknown extraction mode remains on `vision`. Hybrid mode must be selected explicitly. The raw text path does not perform OCR on image-only PDFs.

### Hybrid PDF Extraction (VAR)
Vision-Augmented Reading (VAR) prepares PDF content for downstream chunking and embeddings without letting a model replace the document's exact characters.

1. **Read the PDF itself.** A child process extracts positioned glyphs and measures page graphics. Glyph geometry and document-wide font sizing produce structured Markdown for headings, paragraphs, lists, tables, captions, and notes. The model does not rewrite this text layer.
2. **Route each page.** Text length, figure captions, vector path operators, image coverage, and image density decide whether a vision call can add information. Text-only pages skip vision. A figure caption keeps the vision call even when graphics counters cannot see the drawing.
3. **Read selected pages visually.** Selected pages are rendered on demand. The model receives the exact text layer and is asked only for information that the text cannot carry. Pages without a usable text layer use the full vision prompt. An unavailable, empty, or page-mismatched text layer falls back to vision reading rather than dropping the document.
4. **Recover figure detail.** An embedded figure that can provide substantially more detail than the page render is cropped, rendered at higher useful resolution, and read in a separate vision call.
5. **Write text for ingestion.** The output labels exact text-layer and visual-reading blocks. Only textual visual readings enter the Markdown. Figure images remain under `structured_markdown/images/<document>/` for inspection and are never inserted as image attachments.

VAR prepares content for chunking and embeddings. Those downstream stages are not performed by this PDF extraction pipeline.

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
- `server/main.rs`: Application entry point and extraction child commands
- `server/handlers/scraper.rs`: Web scraping and PDF path orchestration
- `server/handlers/pdf_reading_blocks.rs`: Vision instructions and ingestion text blocks
- `server/handlers/pdf_vision.rs`: Page rendering and document-scoped figure storage
- `server/services/pdf/`: Glyph extraction, page graphics, text structure, and process isolation
- `server/handlers/faq_writer.rs`: FAQ file management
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
docker build -t insight-forge .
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

## Tech Stack and Dependencies

1. **Rust**: The core programming language used for building the application.
   - Provides high performance and memory safety.

2. **Selenium WebDriver**: Used for web scraping with JavaScript support.
   - Allows interaction with web browsers for dynamic content scraping.

3. **lopdf**: A Rust library for parsing and manipulating PDF files.
   - Used for extracting embedded text from PDFs.

4. **pdf-extract and Poppler**: Positioned glyph extraction and page rendering for the hybrid pipeline.
   - Preserves exact text and supplies selected pages and figures to the vision model.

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

11. **dotenvy**: A Rust library for loading environment variables from a file with multiline support.
    - Manages configuration and sensitive data.

12. **Docker**: Used for containerization and deployment.
    - Ensures consistent runtime environment across different systems.

This stack supports web scraping, structured PDF extraction, selective vision reading, and FAQ generation while keeping exact document text available for downstream ingestion.
