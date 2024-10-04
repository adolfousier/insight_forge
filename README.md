# Fana Website Scraper & FAQ Generator
A powerful tool for automatically scraping websites and generating FAQs using the GROQ API.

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

## Overview
Fana Website Scraper & FAQ Generator is a Rust-based application that automates the process of scraping web content and generating FAQs. It uses Selenium WebDriver for reliable web scraping and the GROQ API for intelligent FAQ generation.

## Features
- 🌐 Automated website scraping with JavaScript rendering support
- 📝 Conversion of HTML content to Markdown
- ❓ AI-powered FAQ generation using GROQ
- 🔄 Intelligent content processing and cleaning
- 📂 Organized content storage structure
- 🐳 Containerized deployment with Docker

## Prerequisites
- Docker and Docker Compose
- Chrome WebDriver (running on port 9515)
- GROQ API key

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
2. Enter URLs to scrape (one per line)
3. Press Enter twice when done entering URLs

### Output Files
For each scraped URL, the system generates:
- `{url}_full.md`: Complete raw HTML content
- `{url}_cleaned.md`: Cleaned HTML content
- `{url}.md`: Converted Markdown content
- `faq_{url}.md`: Generated FAQs

## Technical Details

### Scraping Process
1. Uses Chrome WebDriver with custom user agent
2. Implements scroll-to-bottom functionality
3. Waits for content loading (1.5s delay)
4. Processes and cleans HTML content

### FAQ Generation
- Utilizes GROQ API for intelligent FAQ generation
- Customizable number of FAQs per page
- Markdown format output

### Data Persistence
- Docker volumes for persistent storage:
  - `./src/data/scraped_content:/usr/src/app/src/data/scraped_content`
  - `./src/data/faq:/usr/src/app/src/data/faq`

### Error Handling
- Comprehensive error handling with detailed messages
- Automatic retry mechanism for failed requests
- Graceful handling of existing files

## Development

### Key Components
- `main.rs`: Application entry point and orchestration
- `scraper.rs`: Web scraping functionality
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
docker build -t fanadockeralert .
```

## Best Practices
1. Monitor resource usage, especially for large-scale scraping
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

## Maintenance
The application is configured to restart automatically (`restart: always`) and includes resource limits to prevent system overload.

## Security Considerations
- Store API keys securely using environment variables
- Regular security updates for dependencies
- Monitor and log access patterns
- Implement rate limiting for production deployments
