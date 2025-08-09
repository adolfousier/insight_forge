# PDF Vision Extraction Implementation Plan

## Overview

This document outlines the implementation plan for adding PDF vision extraction capabilities to the Neura Insight Forge data scraper. The feature will enable the system to process PDF files by converting each page to images, sending them to a vision-capable AI model, and generating comprehensive markdown documentation with page-by-page analysis.

## Current State Analysis

### Existing Infrastructure
- **PDF Processing**: Already implemented in `server/handlers/pdf.rs` using `lopdf` and Tesseract OCR
- **Environment Configuration**: `.env` file with necessary API keys and URLs
- **Docker Compose**: Configured container with proper environment variables
- **Vision API**: Pre-configured router API URL and model for vision processing

### Current .env Configuration
```env
VISION_EXTRACTION_ENABLED=true
NEURA_ROUTER_API_URL=https://api-bsr.truelens.tech/v1/router/parallel/chat/completions
NEURA_ROUTER_API_MODEL=openrouter/moonshotai/kimi-vl-a3b-thinking
```

## Implementation Requirements

### Phase 1: Environment Variable Integration
1. **Add to docker-compose.yml**:
   ```yaml
   environment:
     - VISION_EXTRACTION_ENABLED=${VISION_EXTRACTION_ENABLED}
     - NEURA_ROUTER_API_URL=${NEURA_ROUTER_API_URL}
     - NEURA_ROUTER_API_MODEL=${NEURA_ROUTER_API_MODEL}
   ```

2. **Update environment settings module** (`server/utils/environment_settings.rs`):
   - Add new environment variables for vision extraction configuration
   - Implement validation and fallback logic

### Phase 2: PDF Page-to-Image Conversion
1. **Add new dependencies to Cargo.toml**:
   ```toml
   pdf2image = "0.8"  # For PDF to image conversion
   image = "0.24"      # For image manipulation
   base64 = "0.22.1"   # Already exists, for encoding images
   ```

2. **Create new PDF vision handler**:
   - Location: `server/handlers/pdf_vision.rs`
   - Functions:
     - `convert_pdf_pages_to_images(pdf_content: &[u8]) -> Result<Vec<Vec<u8>>>`
     - `encode_image_to_base64(image_data: &[u8]) -> String`
     - `log_pdf_page_info(page_num: usize, image_size: usize)`

### Phase 3: Vision API Integration
1. **Create vision client module**:
   - Location: `server/handlers/vision_client.rs`
   - Functions:
     - `send_image_to_vision_api(image_base64: String, page_num: usize) -> Result<String>`
     - `process_vision_response(response: String) -> Result<String>`
     - `combine_vision_results(results: Vec<String>) -> String`

2. **API Request Structure**:
   ```json
   {
     "model": "{NEURA_ROUTER_API_MODEL}",
     "messages": [
       {
         "role": "user",
         "content": [
           {
             "type": "text",
             "text": "Analyze this PDF page and extract all text, tables, and visual elements. Provide a detailed markdown description."
           },
           {
             "type": "image_url",
             "image_url": {
               "url": "data:image/jpeg;base64,{base64_image}"
             }
           }
         ]
       }
     ]
   }
   ```

### Phase 4: Enhanced PDF Processing Logic
1. **Modify `server/handlers/scraper.rs`**:
   - Update `scrape_pdf()` function to check `VISION_EXTRACTION_ENABLED`
   - Add conditional logic for vision-based processing vs. traditional OCR

2. **Enhanced PDF processing workflow**:
   ```rust
   async fn scrape_pdf(url: &str) -> Result<String> {
       let pdf_content = fetch_pdf_content(url).await?;
       
       if is_vision_extraction_enabled() {
           process_pdf_with_vision(&pdf_content).await
       } else {
           pdf::extract_text_from_pdf(&pdf_content)
       }
   }
   ```

### Phase 5: Page-by-Page Markdown Generation
1. **Create markdown generator module**:
   - Location: `server/handlers/pdf_markdown_generator.rs`
   - Functions:
     - `generate_page_markdown(page_content: String, page_num: usize) -> String`
     - `combine_pages_to_document(pages: Vec<String>) -> String`
     - `add_document_metadata(content: String, pdf_info: PdfInfo) -> String`

2. **Output file naming convention**:
   - `{filename}_page_{page_number}_vision_markdown.md`
   - `{filename}_complete_vision_markdown.md` (combined document)

### Phase 6: Logging and Monitoring
1. **Enhanced logging**:
   - Log each page processing start/completion
   - Track API response times and success rates
   - Monitor vision extraction vs. OCR performance

2. **Error handling**:
   - Graceful fallback to OCR if vision API fails
   - Retry logic for temporary API failures
   - Detailed error reporting for debugging

## Technical Architecture

### New File Structure
```
server/
├── handlers/
│   ├── pdf.rs                      # Existing OCR-based PDF processing
│   ├── pdf_vision.rs               # New: PDF to image conversion
│   ├── vision_client.rs            # New: Vision API integration
│   ├── pdf_markdown_generator.rs   # New: Markdown generation
│   └── scraper.rs                  # Modified: Enhanced PDF routing
├── utils/
│   └── environment_settings.rs     # Modified: New env vars
└── data/
    └── scrape_content/
        └── {domain}/
            ├── pdf_pages/          # New: Individual page images
            ├── vision_markdown/    # New: Page-by-page markdown
            └── complete_vision/    # New: Combined documents
```

### Processing Flow
1. **PDF Detection**: Check if URL ends with `.pdf`
2. **Environment Check**: Verify `VISION_EXTRACTION_ENABLED=true`
3. **Page Conversion**: Convert PDF pages to high-quality images
4. **Logging**: Log page count and processing start
5. **Vision Processing**: Send each image to vision API with context prompt
6. **Result Combination**: Merge all page analyses into coherent document
7. **Markdown Generation**: Create structured markdown with page numbers
8. **File Output**: Save individual page files and combined document

### Configuration Options
```env
# Required for vision extraction
VISION_EXTRACTION_ENABLED=true
NEURA_ROUTER_API_URL=https://api-bsr.truelens.tech/v1/router/parallel/chat/completions
NEURA_ROUTER_API_MODEL=openrouter/moonshotai/kimi-vl-a3b-thinking

# Optional vision settings
VISION_IMAGE_DPI=300           # Image quality for conversion
VISION_MAX_RETRIES=3           # API retry attempts
VISION_TIMEOUT_SECONDS=30      # Request timeout
VISION_BATCH_SIZE=5            # Pages to process concurrently
```

## Implementation Timeline

### Week 1: Foundation
- [ ] Add environment variables to compose.yml
- [ ] Update environment settings module
- [ ] Add required dependencies to Cargo.toml

### Week 2: Core Vision Processing
- [ ] Implement PDF to image conversion
- [ ] Create vision API client
- [ ] Build image encoding/transmission logic

### Week 3: Integration & Enhancement
- [ ] Modify scraper.rs for conditional processing
- [ ] Implement markdown generation system
- [ ] Add comprehensive logging

### Week 4: Testing & Optimization
- [ ] End-to-end testing with various PDF types
- [ ] Performance optimization and error handling
- [ ] Documentation and deployment preparation

## Testing Strategy

### Test Cases
1. **Simple text PDF**: Verify basic text extraction accuracy
2. **Complex layout PDF**: Test table and multi-column handling
3. **Image-heavy PDF**: Validate visual element description
4. **Scanned PDF**: Compare vision vs. OCR results
5. **Large PDF**: Test performance with 50+ pages
6. **Malformed PDF**: Error handling and fallback behavior

### Success Criteria
- Vision extraction provides more accurate results than OCR for complex layouts
- Page-by-page markdown maintains document structure
- System gracefully handles API failures with OCR fallback
- Processing time remains acceptable (< 30 seconds per page)
- Generated markdown is properly formatted and readable

## Deployment Considerations

### Resource Requirements
- Increased memory usage for image processing
- Network bandwidth for vision API calls
- Storage space for generated images and markdown files

### Security
- Secure API key management
- Image data sanitization before transmission
- Rate limiting for vision API calls

### Monitoring
- API usage tracking and cost monitoring
- Success/failure rate metrics
- Performance benchmarking against OCR baseline

## Conclusion

This implementation plan provides a comprehensive approach to adding PDF vision extraction capabilities while maintaining backward compatibility with existing OCR-based processing. The modular design ensures maintainability and allows for future enhancements to the vision processing pipeline.