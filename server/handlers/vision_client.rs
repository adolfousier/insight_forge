// handlers/vision_client.rs

use crate::services::pdf::pdf_text_extract::normalize_ligatures_and_spaces;
use crate::utils::environment_settings::EnvironmentSettings;
use crate::utils::thinking_tag_remover::remove_thinking_tags;
use crate::utils::vision_cache::{
    cleanup_expired_vision_cache, get_cached_vision_result, store_vision_result,
};
use crate::utils::vision_stats::VisionStats;
use anyhow::{Context, Result};
use log::{error, info, warn};
use reqwest;
use serde_json::{Value, json};
use std::borrow::Cow;
use std::time::{Duration, Instant};

const REQUEST_TIMEOUT_SECS: u64 = 300;

pub struct VisionClient {
    client: reqwest::Client,
    settings: EnvironmentSettings,
    pub stats: VisionStats,
    current_document: Option<String>,
}

impl VisionClient {
    pub fn new(settings: EnvironmentSettings) -> Self {
        let client = reqwest::Client::builder()
            .timeout(Duration::from_secs(REQUEST_TIMEOUT_SECS))
            .build()
            .unwrap_or_else(|_| reqwest::Client::new());
        // Cleanup expired cache on startup
        if let Err(e) = cleanup_expired_vision_cache(settings.vision_pdf_to_img_ttl) {
            error!("Failed to cleanup expired vision cache: {}", e);
        }
        Self {
            client,
            settings,
            stats: VisionStats::new(),
            current_document: None,
        }
    }

    pub fn set_current_document(&mut self, document_name: String) {
        self.current_document = Some(document_name);
    }

    /// The page reading, with the font's ligature glyphs and exotic spaces
    /// folded back to the plain letters and spaces they stand for.
    ///
    /// One door, so no exit can skip it. [`Self::read_page`] returns from
    /// three places: a cache hit, the primary model and the fallback model.
    /// Vision is where most of the exotic spaces come from, because a model
    /// indents a transcription with EM SPACE: 1,177,402 of them across the
    /// 1,417 delivered markdown files, 127,049 in
    /// `part-a-latest/raw_html/BS_8298-4.md` alone. Folding here rather than
    /// at each return also cleans a cache entry written before this fold
    /// existed, and covers vision mode as well as hybrid.
    ///
    /// The page marker is appended inside `read_page` and is ASCII, so the
    /// fold leaves it byte for byte intact.
    pub async fn send_image_to_vision_api(
        &mut self,
        image_base64: String,
        page_num: usize,
        total_pages: usize,
    ) -> Result<String> {
        let reply = self.read_page(image_base64, page_num, total_pages).await?;
        let folded = normalize_ligatures_and_spaces(&reply);
        Ok(without_html_line_breaks(&folded).into_owned())
    }

    /// The page as the API produced it, page marker appended, cache included.
    /// Every return crosses [`Self::send_image_to_vision_api`], which folds
    /// the typography on the way out.
    async fn read_page(
        &mut self,
        image_base64: String,
        page_num: usize,
        total_pages: usize,
    ) -> Result<String> {
        let page_start = Instant::now();
        info!(
            "Sending page {}/{} to OpenAI-compatible API for vision",
            page_num, total_pages
        );

        // Check cache first if we have a current document
        if let Some(ref document_name) = self.current_document
            && let Some(cached_result) = get_cached_vision_result(
                document_name,
                page_num,
                self.settings.vision_pdf_to_img_ttl,
            )
        {
            let page_duration = page_start.elapsed();
            self.stats
                .record_page_result(page_num, page_duration, &cached_result);
            return Ok(cached_result);
        }

        // Get document name for page marker (trim trailing dots)
        let document_name = self
            .current_document
            .as_deref()
            .unwrap_or("Document")
            .trim_end_matches('.');

        // Try primary model with retries
        let mut last_error = None;
        for attempt in 1..=3 {
            match self
                .try_vision_api_with_model(
                    &image_base64,
                    page_num,
                    &self.settings.openai_compatible_model,
                    attempt,
                )
                .await
            {
                Ok(result) => {
                    // Append page marker to result
                    let result_with_marker = format!(
                        "{}\n\n--PAGE {}/{} - {}--",
                        result,
                        page_num,
                        total_pages,
                        document_name.to_uppercase()
                    );

                    // Store result in cache
                    if let Some(ref doc_name) = self.current_document
                        && let Err(e) = store_vision_result(doc_name, page_num, &result_with_marker)
                    {
                        error!("Failed to cache vision result: {}", e);
                    }
                    let page_duration = page_start.elapsed();
                    self.stats
                        .record_page_result(page_num, page_duration, &result_with_marker);
                    return Ok(result_with_marker);
                }
                Err(e) => {
                    warn!(
                        "Primary model attempt {}/3 failed for page {}: {}",
                        attempt, page_num, e
                    );
                    last_error = Some(e);
                    if attempt < 3 {
                        info!(
                            "Page {} - Waiting 5s before primary model retry {}/3...",
                            page_num,
                            attempt + 1
                        );
                        tokio::time::sleep(tokio::time::Duration::from_millis(5000)).await;
                    }
                }
            }
        }

        // If primary model failed 3 times, try fallback model with 3 retries
        info!(
            "Primary model failed 3 times for page {}/{}, trying fallback model: {}",
            page_num, total_pages, self.settings.openai_compatible_model_fallback
        );

        let mut fallback_last_error = None;
        for fallback_attempt in 1..=3 {
            match self
                .try_vision_api_with_model(
                    &image_base64,
                    page_num,
                    &self.settings.openai_compatible_model_fallback,
                    fallback_attempt,
                )
                .await
            {
                Ok(result) => {
                    // Append page marker to result
                    let result_with_marker = format!(
                        "{}\n\n--PAGE {}/{} - {}--",
                        result,
                        page_num,
                        total_pages,
                        document_name.to_uppercase()
                    );

                    // Store fallback result in cache
                    if let Some(ref doc_name) = self.current_document
                        && let Err(e) = store_vision_result(doc_name, page_num, &result_with_marker)
                    {
                        error!("Failed to cache fallback vision result: {}", e);
                    }
                    let page_duration = page_start.elapsed();
                    self.stats
                        .record_page_result(page_num, page_duration, &result_with_marker);
                    return Ok(result_with_marker);
                }
                Err(e) => {
                    warn!(
                        "Fallback model attempt {}/3 failed for page {}: {}",
                        fallback_attempt, page_num, e
                    );
                    fallback_last_error = Some(e);
                    if fallback_attempt < 3 {
                        info!(
                            "Page {} - Waiting 5s before fallback model retry {}/3...",
                            page_num,
                            fallback_attempt + 1
                        );
                        tokio::time::sleep(tokio::time::Duration::from_millis(5000)).await;
                    }
                }
            }
        }

        // All attempts failed
        let page_duration = page_start.elapsed();
        let error_msg = format!(
            "All 6 attempts failed. Primary (3x): {:?}, Fallback (3x): {:?}",
            last_error, fallback_last_error
        );
        error!("Page {} failed after all retries: {}", page_num, error_msg);
        self.stats
            .record_page_result(page_num, page_duration, &error_msg);
        Err(anyhow::anyhow!(error_msg))
    }

    async fn try_vision_api_with_model(
        &self,
        image_base64: &str,
        page_num: usize,
        model: &str,
        attempt: u32,
    ) -> Result<String> {
        let request_start = Instant::now();
        let image_size_kb = image_base64.len() / 1024;

        info!(
            "[REQUEST] Page {} - Sending to {} (attempt {}/3, image: {}KB, timeout: {}s)",
            page_num, model, attempt, image_size_kb, REQUEST_TIMEOUT_SECS
        );

        let prompt = self.settings.vision_prompt.clone();

        let mut payload = json!({
            "model": model,
            "messages": [
                {
                    "role": "user",
                    "content": [
                        {
                            "type": "text",
                            "text": prompt
                        },
                        {
                            "type": "image_url",
                            "image_url": {
                                "url": format!("data:image/jpeg;base64,{}", image_base64)
                            }
                        }
                    ]
                }
            ],
            "max_tokens": self.settings.openai_compatible_max_tokens,
            "temperature": 0.1
        });

        if self.settings.openai_compatible_stream_enabled {
            payload["stream"] = json!(true);
        }

        // Transcription wants the budget spent on content, not thinking. Cap
        // the reasoning effort so the tokens go to the transcription itself.
        Self::set_reasoning_effort(
            &mut payload,
            &self.settings.openai_compatible_reasoning_effort,
        );

        let response = match self
            .client
            .post(&self.settings.openai_compatible_api_url)
            .header("Content-Type", "application/json")
            .header("Authorization", format!("Bearer {}", self.settings.api_key))
            .json(&payload)
            .send()
            .await
        {
            Ok(resp) => resp,
            Err(e) => {
                let elapsed = request_start.elapsed().as_secs_f64();
                if e.is_timeout() {
                    error!(
                        "[TIMEOUT] Page {} - Request timed out after {:.1}s (attempt {}/3, model: {})",
                        page_num, elapsed, attempt, model
                    );
                    return Err(anyhow::anyhow!(
                        "Request timeout after {}s",
                        REQUEST_TIMEOUT_SECS
                    ));
                }
                error!(
                    "[FAILED] Page {} - Request failed after {:.1}s (attempt {}/3, model: {}): {}",
                    page_num, elapsed, attempt, model, e
                );
                return Err(anyhow::anyhow!("Failed to send request: {}", e));
            }
        };

        let status = response.status();
        let elapsed_send = request_start.elapsed().as_secs_f64();
        info!(
            "[RESPONSE] Page {} - Status {} after {:.1}s (attempt {}/3)",
            page_num, status, elapsed_send, attempt
        );

        if !status.is_success() {
            let error_text = response
                .text()
                .await
                .unwrap_or_else(|_| "Unknown error".to_string());
            error!(
                "[API_ERROR] Page {} - Status {} (attempt {}/3, model: {}): {}",
                page_num,
                status,
                attempt,
                model,
                &error_text[..std::cmp::min(200, error_text.len())]
            );
            return Err(anyhow::anyhow!(
                "Vision API failed: {} - {}",
                status,
                error_text
            ));
        }

        let response_text = response
            .text()
            .await
            .context("Failed to read response body")?;

        let elapsed_total = request_start.elapsed().as_secs_f64();
        info!(
            "[SUCCESS] Page {} - Response received in {:.1}s (attempt {}/3, {} chars)",
            page_num,
            elapsed_total,
            attempt,
            response_text.len()
        );

        if self.settings.openai_compatible_stream_enabled {
            Self::process_streaming_response(response_text, page_num)
        } else {
            Self::process_vision_response(response_text, page_num)
        }
    }

    /// None and "stop" mean the model ended the response on its own. "length"
    /// means it ran out of tokens mid-answer, and anything else means the
    /// gateway cut the response short. Only a natural stop may answer in
    /// reasoning alone; anything else must fail so the page is retried.
    ///
    /// Free of `self` so the finish reason handling can be pinned by a test
    /// without building an `EnvironmentSettings`.
    fn is_natural_stop(finish_reason: Option<&str>) -> bool {
        match finish_reason {
            None | Some("stop") => true,
            Some(_) => false,
        }
    }

    fn empty_content_error(finish_reason: Option<&str>, page_num: usize) -> anyhow::Error {
        anyhow::anyhow!(
            "Failed to extract content from vision API response for page {} (finish_reason: {:?})",
            page_num,
            finish_reason
        )
    }

    /// Cap the reasoning effort so a transcription spends its token budget on
    /// content, not thinking. The reasoning models here default to max/high
    /// effort and burn the whole max_tokens budget on reasoning, finishing on
    /// "length" with empty content. An empty effort omits the parameter, for
    /// models that take no reasoning control.
    ///
    /// Free of `self` so the payload rule can be pinned by a test without
    /// building an `EnvironmentSettings`.
    fn set_reasoning_effort(payload: &mut Value, effort: &str) {
        if !effort.is_empty() {
            payload["reasoning"] = json!({ "effort": effort });
        }
    }

    /// Free of `self` so the finish reason handling can be pinned by a test
    /// without building an `EnvironmentSettings`.
    fn process_vision_response(response: String, page_num: usize) -> Result<String> {
        let json_response: Value = serde_json::from_str(&response)
            .context("Failed to parse vision API response as JSON")?;

        let choice = json_response
            .get("choices")
            .and_then(|choices| choices.get(0));
        let message = choice.and_then(|choice| choice.get("message"));
        let content = message
            .and_then(|message| message.get("content"))
            .and_then(|content| content.as_str());
        let finish_reason = choice
            .and_then(|choice| choice.get("finish_reason"))
            .and_then(|reason| reason.as_str());
        let reasoning = message
            .and_then(|message| message.get("reasoning_content"))
            .and_then(|reasoning| reasoning.as_str());

        if content.unwrap_or("").is_empty() {
            if !Self::is_natural_stop(finish_reason) {
                error!(
                    "Page {} produced no content and the response finished on {:?} ({} reasoning chars). \
                     Failing so the page is retried rather than stored as model monologue.",
                    page_num,
                    finish_reason.unwrap_or("an unreported reason"),
                    reasoning.map(str::len).unwrap_or(0)
                );
                return Err(Self::empty_content_error(finish_reason, page_num));
            }
            if let Some(reasoning) = reasoning.filter(|reasoning| !reasoning.is_empty()) {
                warn!(
                    "Page {} produced no content but {} reasoning chars. \
                     Likely a blank page or reasoning-only response; returning reasoning text.",
                    page_num,
                    reasoning.len()
                );
                return Ok(reasoning.to_string());
            }
            error!(
                "No content extracted from vision API response for page {}",
                page_num
            );
            return Err(Self::empty_content_error(finish_reason, page_num));
        }
        let content = content.unwrap();

        let cleaned_content = remove_thinking_tags(content);
        let preview = cleaned_content.chars().take(200).collect::<String>();
        info!("Page {} content after cleaning: {}", page_num, preview);
        info!(
            "Successfully processed page {} ({} characters, {} after cleaning, {} reasoning chars)",
            page_num,
            content.len(),
            cleaned_content.len(),
            reasoning.map(str::len).unwrap_or(0)
        );
        Ok(cleaned_content)
    }

    /// Free of `self` so the finish reason handling can be pinned by a test
    /// without building an `EnvironmentSettings`.
    fn process_streaming_response(response: String, page_num: usize) -> Result<String> {
        let mut content = String::new();
        let mut reasoning = String::new();
        let mut reasoning_chunks = 0usize;
        let mut finish_reason: Option<String> = None;

        for line in response.lines() {
            if let Some(data) = line.strip_prefix("data: ") {
                // Remove "data: " prefix

                if data == "[DONE]" {
                    break;
                }

                if let Ok(json_chunk) = serde_json::from_str::<Value>(data) {
                    let choice = json_chunk.get("choices").and_then(|choices| choices.get(0));
                    let delta = choice.and_then(|choice| choice.get("delta"));

                    if let Some(delta_content) = delta
                        .and_then(|d| d.get("content"))
                        .and_then(|c| c.as_str())
                    {
                        content.push_str(delta_content);
                    }

                    if let Some(delta_reasoning) = delta
                        .and_then(|d| d.get("reasoning"))
                        .and_then(|r| r.as_str())
                        .filter(|reasoning| !reasoning.is_empty())
                    {
                        reasoning_chunks += 1;
                        reasoning.push_str(delta_reasoning);
                    }

                    // The finish reason rides on the last chunk, outside the
                    // delta, and it is the only thing that says whether the
                    // model ran out of tokens or stopped on its own.
                    if let Some(reason) = choice
                        .and_then(|choice| choice.get("finish_reason"))
                        .and_then(|reason| reason.as_str())
                        .filter(|reason| !reason.is_empty())
                    {
                        finish_reason = Some(reason.to_string());
                    }
                }
            }
        }

        if content.is_empty() {
            if !Self::is_natural_stop(finish_reason.as_deref()) {
                error!(
                    "Page {} produced no content and the response finished on {:?} ({} reasoning chunks, {} chars). \
                     Failing so the page is retried rather than stored as model monologue.",
                    page_num,
                    finish_reason.as_deref().unwrap_or("an unreported reason"),
                    reasoning_chunks,
                    reasoning.len()
                );
                return Err(Self::empty_content_error(
                    finish_reason.as_deref(),
                    page_num,
                ));
            }
            if !reasoning.is_empty() {
                warn!(
                    "Page {} produced no content but {} reasoning chunks ({} chars). \
                     Likely a blank page or reasoning-only stream; returning reasoning text.",
                    page_num,
                    reasoning_chunks,
                    reasoning.len()
                );
                return Ok(reasoning);
            }
            error!(
                "No content extracted from streaming response for page {}",
                page_num
            );
            return Err(Self::empty_content_error(
                finish_reason.as_deref(),
                page_num,
            ));
        }

        // Check if content is actually an error message from the API (not document content)
        // Only check the first 100 chars to avoid false positives from document text
        let content_start = content.chars().take(100).collect::<String>().to_lowercase();
        if content_start.starts_with("error:")
            || content_start.contains("failed to process request")
            || (content_start.contains("openrouter") && content_start.contains("failed"))
            || (content_start.contains("groq") && content_start.contains("failed"))
        {
            error!(
                "API returned error in streaming response for page {}: {}",
                page_num,
                &content[..std::cmp::min(200, content.len())]
            );
            return Err(anyhow::anyhow!("API error in response: {}", content));
        }

        let cleaned_content = remove_thinking_tags(&content);
        let preview = cleaned_content.chars().take(200).collect::<String>();
        info!(
            "Page {} streaming content after cleaning: {}",
            page_num, preview
        );
        info!(
            "Successfully processed streaming page {} ({} characters, {} after cleaning, {} reasoning chars)",
            page_num,
            content.len(),
            cleaned_content.len(),
            reasoning.len()
        );
        Ok(cleaned_content)
    }

    pub fn combine_vision_results(&self, results: Vec<String>) -> String {
        Self::combine(results)
    }

    // Free of `self` so the no-flag output format can be pinned by a test
    // without building an `EnvironmentSettings`, which needs the whole
    // environment to exist.
    fn combine(results: Vec<String>) -> String {
        let mut combined = String::new();

        for (i, result) in results.iter().enumerate() {
            let page_num = i + 1;

            combined.push_str(&format!("--- Page {} ---\n\n", page_num));
            combined.push_str(result.trim());
            combined.push_str("\n\n---\n\n");
        }

        // Remove the last separator
        if combined.ends_with("\n\n---\n\n") {
            combined.truncate(combined.len() - 7);
        }

        combined
    }
}

/// The reply with HTML line breaks folded to a single space.
///
/// A vision model writes `<br>` inside a markdown table cell to stack two
/// lines, because a cell cannot hold a newline. The delivered document is
/// markdown for a regulatory library, not HTML. Page 20 of BSI_PD_6705-3 on
/// the Dec 18 19:26 scrape carried 14 of them, in `Imperfection type
/// A)<br>Description` and `h <= 0,2t<br>h <= 4`, and no other page carried
/// one. Only vision emits them, so this folds at the vision door beside the
/// typography fold rather than in the text-layer sanitizer.
///
/// A word that merely starts with `br` is left alone: the tag must be `<br`
/// followed by `>`, `/` or whitespace, and it ends at the next `>`.
fn without_html_line_breaks(reply: &str) -> Cow<'_, str> {
    let bytes = reply.as_bytes();
    let mut out = String::new();
    let mut copied = 0;
    let mut at = 0;
    while at + 3 < bytes.len() {
        if bytes[at] == b'<'
            && bytes[at + 1].eq_ignore_ascii_case(&b'b')
            && bytes[at + 2].eq_ignore_ascii_case(&b'r')
            && matches!(bytes[at + 3], b'>' | b'/' | b' ' | b'\t' | b'\r' | b'\n')
            && let Some(close) = bytes[at..].iter().position(|&byte| byte == b'>')
        {
            out.push_str(&reply[copied..at]);
            if out.ends_with(' ') {
                out.pop();
            }
            out.push(' ');
            copied = at + close + 1;
            while copied < bytes.len() && matches!(bytes[copied], b' ' | b'\t') {
                copied += 1;
            }
            at = copied;
            continue;
        }
        at += 1;
    }
    if copied == 0 {
        return Cow::Borrowed(reply);
    }
    out.push_str(&reply[copied..]);
    Cow::Owned(out)
}

#[cfg(test)]
mod combination_format_tests {
    use super::VisionClient;

    // The no-flag guarantee, on output: vision mode's combination format is
    // the one that has always run. `--- Page N ---` separators intact, one
    // trailing separator trimmed. Hybrid never calls this; it joins blocks.
    #[test]
    fn vision_mode_combination_format_is_unchanged() {
        let combined = VisionClient::combine(vec!["first page".into(), "second".into()]);
        assert_eq!(
            combined,
            "--- Page 1 ---\n\nfirst page\n\n---\n\n--- Page 2 ---\n\nsecond"
        );
    }
}

#[cfg(test)]
mod reply_typography_tests {
    use crate::services::pdf::pdf_text_extract::normalize_ligatures_and_spaces;

    /// The fold runs after `read_page` appended the marker, so the marker must
    /// come through byte for byte. A fold that ate it would cost the reader
    /// the page number. The body is a real page-25 reading: two ligatures and
    /// the EM SPACE the model indents with.
    #[test]
    fn the_page_marker_survives_the_reply_fold() {
        let reply = "re\u{fb01}ned\u{2003}bene\u{fb01}t\n\n--PAGE 25/26 - BS_8298-3--";
        assert_eq!(
            normalize_ligatures_and_spaces(reply),
            "refined benefit\n\n--PAGE 25/26 - BS_8298-3--"
        );
    }
}

#[cfg(test)]
mod html_line_break_tests {
    use super::without_html_line_breaks;
    use std::borrow::Cow;

    /// The real page-20 cells from the Dec 18 19:26 scrape of BSI_PD_6705-3.
    /// A cell cannot hold a newline, so the model stacked them with `<br>`.
    /// The deliverable is markdown, and the tag is not markdown.
    #[test]
    fn a_stacked_table_cell_becomes_one_line() {
        assert_eq!(
            without_html_line_breaks(
                "| Imperfection type A)<br>Description | h <= 0,2t<br>h <= 4 |"
            ),
            "| Imperfection type A) Description | h <= 0,2t h <= 4 |"
        );
    }

    /// Every spelling the model emits, and the spaces around it, collapse to
    /// one space rather than leaving a double gap or a stray one.
    #[test]
    fn every_spelling_folds_to_one_space() {
        for reply in [
            "a<br>b",
            "a<br/>b",
            "a<br />b",
            "a<BR>b",
            "a<Br / >b",
            "a <br> b",
            "a<br><br>b",
        ] {
            assert_eq!(without_html_line_breaks(reply), "a b", "spelling {reply:?}");
        }
    }

    /// `<break>` and `<brown>` are not line breaks. Only `<br` followed by
    /// `>`, `/` or whitespace is the tag.
    #[test]
    fn a_word_starting_with_br_is_left_alone() {
        for reply in ["<break>", "<brown>fox", "a<brx>b"] {
            assert!(
                matches!(without_html_line_breaks(reply), Cow::Borrowed(_)),
                "{reply:?} was rewritten"
            );
        }
    }

    /// A reply with no tag is borrowed, so the fold costs nothing on the
    /// pages that never carried one: 27 of 28 on this document.
    #[test]
    fn a_reply_without_the_tag_is_borrowed() {
        let reply = "| Main criterion | Description |\n| --- | --- |";
        assert!(matches!(without_html_line_breaks(reply), Cow::Borrowed(_)));
    }

    /// The marker is ASCII and appended inside `read_page`, so the fold must
    /// leave it byte for byte intact, exactly as the typography fold does.
    #[test]
    fn the_page_marker_survives_the_html_fold() {
        let reply = "a<br>b\n\n--PAGE 20/28 - BSI_PD_6705-3--";
        assert_eq!(
            without_html_line_breaks(reply),
            "a b\n\n--PAGE 20/28 - BSI_PD_6705-3--"
        );
    }
}

#[cfg(test)]
mod finish_reason_tests {
    use super::VisionClient;

    /// A stream where the model ran out of tokens while thinking: reasoning
    /// and no content, finished on "length". This is the shape of the
    /// responses that poisoned the cache.
    fn truncated_stream() -> String {
        [
            r#"data: {"choices":[{"delta":{"reasoning":"We need answer only extracted markdown"}}]}"#,
            r#"data: {"choices":[{"delta":{"reasoning":" We need answer only extracted markdown"}}]}"#,
            r#"data: {"choices":[{"delta":{},"finish_reason":"length"}]}"#,
            "data: [DONE]",
        ]
        .join("\n")
    }

    /// The same stream, finished on its own terms.
    fn natural_stop_stream() -> String {
        [
            r#"data: {"choices":[{"delta":{"reasoning":"the page carries nothing"}}]}"#,
            r#"data: {"choices":[{"delta":{},"finish_reason":"stop"}]}"#,
            "data: [DONE]",
        ]
        .join("\n")
    }

    /// A response that never said why it stopped.
    fn stream_without_a_finish_reason() -> String {
        [
            r#"data: {"choices":[{"delta":{"reasoning":"no reason given"}}]}"#,
            "data: [DONE]",
        ]
        .join("\n")
    }

    /// A truncated response must fail, not become page content.
    ///
    /// These thoughts were stored as page content for months: 209 of 6,162
    /// logged responses ended this way, and the largest held 280,000
    /// characters of the same sentence repeated over and over. A failure here
    /// sends the page down the retry and fallback path instead.
    #[test]
    fn a_length_finish_reason_with_no_content_is_an_error() {
        let error = VisionClient::process_streaming_response(truncated_stream(), 7)
            .expect_err("a truncated response must not become page content");
        assert!(error.to_string().contains("length"), "{error}");
    }

    /// A natural stop that produced only reasoning is still an answer of a
    /// kind, and that behaviour predates the rule. It must not change.
    #[test]
    fn a_stop_finish_reason_with_only_reasoning_still_returns_the_reasoning() {
        let content = VisionClient::process_streaming_response(natural_stop_stream(), 7)
            .expect("a natural stop may still answer in reasoning");
        assert!(content.contains("the page carries nothing"), "{content}");
    }

    /// A gateway that omits the reason must not turn every page into a
    /// failure. That is what these streams looked like before the rule.
    #[test]
    fn a_missing_finish_reason_is_treated_as_a_natural_stop() {
        let content = VisionClient::process_streaming_response(stream_without_a_finish_reason(), 7)
            .expect("an unreported reason must not fail the page");
        assert!(content.contains("no reason given"), "{content}");
    }

    /// The same rule on the non-streaming path: no content is no content.
    #[test]
    fn a_non_stream_response_with_no_content_is_an_error() {
        let response =
            r#"{"choices":[{"finish_reason":"stop","message":{"content":""}}]}"#.to_string();
        let error = VisionClient::process_vision_response(response, 7)
            .expect_err("an empty page content must not be stored");
        assert!(
            error.to_string().contains("Failed to extract content"),
            "{error}"
        );
    }

    /// The non-streaming shape of the poison: a truncated response whose
    /// reasoning would have been stored as the page.
    #[test]
    fn a_non_stream_length_finish_reason_with_no_content_is_an_error() {
        let response = r#"{"choices":[{"finish_reason":"length","message":{"content":"","reasoning_content":"We need answer only extracted markdown"}}]}"#.to_string();
        let error = VisionClient::process_vision_response(response, 7)
            .expect_err("a truncated response must not become page content");
        assert!(error.to_string().contains("length"), "{error}");
    }
}

#[cfg(test)]
mod reasoning_effort_tests {
    use super::VisionClient;
    use serde_json::json;

    /// The low effort must ride on the request. Without it the reasoning
    /// models default to max/high effort and spend the whole max_tokens budget
    /// thinking, finishing on "length" with no content: pages 20 to 24 of
    /// BSI PD 6705-3 failed all three primary attempts this way.
    #[test]
    fn a_low_effort_is_sent_as_the_reasoning_parameter() {
        let mut payload = json!({ "model": "z-ai/glm-5.3-flash" });
        VisionClient::set_reasoning_effort(&mut payload, "low");
        assert_eq!(payload["reasoning"]["effort"], "low");
    }

    /// An empty effort omits the parameter entirely, for models that take no
    /// reasoning control.
    #[test]
    fn an_empty_effort_omits_the_reasoning_parameter() {
        let mut payload = json!({ "model": "some-model" });
        VisionClient::set_reasoning_effort(&mut payload, "");
        assert!(payload.get("reasoning").is_none());
    }
}
