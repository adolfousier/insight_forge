// services/pdf/pdf_page_reading.rs - everything one pass over a PDF learns about
// each of its pages.
//
// The two measurements live in their own modules - `pdf_text_extract` lays out
// glyphs, `pdf_page_graphics` counts what is drawn - and neither is useful
// alone for deciding how a page reaches the assessment model. Text without
// graphics skips the drawing off the 292 corpus pages that carry both; graphics
// without text skips a page whose content is rasterised prose. They are joined
// here, by page number rather than by position, so a page that one of them
// could not measure cannot silently take another page's answer.
//
// This exists as its own module because it is what the extraction child hands
// back (see `pdf_text_sandbox`), and the child must not be the place where
// two PDF concerns are welded together.
use crate::services::pdf::pdf_page_graphics::{PageGraphics, PageLayout, measure_page};
use crate::services::pdf::pdf_text_extract::extract_page_text;
use anyhow::anyhow;
use log::warn;
use lopdf::Document;
use serde::{Deserialize, Serialize};

/// One page, as read out of the file itself: what it says and what it draws.
///
/// Serialisable because it is the payload the extraction child writes to its
/// stdout.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PageReading {
    /// The page number `lopdf` reports, and the key both measurements are
    /// joined on.
    pub page_number: u32,
    pub text: String,
    pub graphics: PageGraphics,
    /// Where the page's images sit, so a figure can be re-rendered alone.
    pub layout: PageLayout,
    /// Clockwise degrees to rotate this page's render so its dominant text
    /// reads upright. 0 when the page is upright or carries no text to measure.
    #[serde(default)]
    pub rotation: u16,
}

/// Read every page of a PDF once, reporting its text layer and its graphics.
///
/// Fails only when the file cannot be parsed as a PDF at all - the same
/// condition `extract_page_text` already fails on, and the caller's cue that
/// there is no text layer to be had. A page that parses but cannot be measured
/// is present with the answer that keeps its vision call: empty text and zero
/// graphics.
pub fn read_pages(pdf_bytes: &[u8]) -> anyhow::Result<Vec<PageReading>> {
    let texts = extract_page_text(pdf_bytes)?;

    // A second parse of the same bytes rather than threading one `Document`
    // out of `extract_page_text`: `get_pages` is a `BTreeMap` keyed by page
    // number, so both parses enumerate the same pages in the same order, and
    // the join below is on that key regardless.
    let document = Document::load_mem(pdf_bytes)
        .map_err(|e| anyhow!("Failed to parse PDF for page graphics: {}", e))?;
    let page_ids = document.get_pages();

    Ok(texts
        .into_iter()
        .map(|page| {
            let (graphics, layout) = match page_ids.get(&page.page_number) {
                Some(page_id) => measure_page(&document, *page_id),
                None => {
                    // Both measurements enumerate `get_pages()` on the same
                    // bytes, so this is unreachable short of a bug in one of
                    // them. Zero graphics keeps the page's vision call, which
                    // is the safe answer, and the log is what makes the
                    // disagreement findable rather than a quiet 24% of pages
                    // that stopped being skippable.
                    warn!(
                        "[PDF Reading] Page {} has a text layer but no page object, measured as \
                         having no graphics",
                        page.page_number
                    );
                    (PageGraphics::default(), PageLayout::default())
                }
            };
            PageReading {
                page_number: page.page_number,
                text: page.text,
                graphics,
                layout,
                rotation: page.rotation,
            }
        })
        .collect())
}
