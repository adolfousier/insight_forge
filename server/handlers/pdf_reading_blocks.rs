// handlers/pdf_reading_blocks.rs - how a page's readings reach the model.
//
// Ported from TrueLens, whose hybrid extraction this follows: the reading
// blocks of `services/vision/mod.rs`. The wording is the wording TrueLens
// probed and is not edited here: every sentence a test pins is typed out in
// full below.
//
// Not ported, because nothing here reads a sheet in sections yet: the sheet
// index instruction, the section instruction and the tile reading block. They
// stay at TrueLens until that changes.
//
// Every page routed to vision is read whole, with its text. A figures-only
// supplement was probed here and dropped: it answered NO VISUAL CONTENT on any
// page whose text layer was readable, so a page that earned a vision call
// reached the reader as a placeholder instead of a reading. A page sent to
// vision gets the full transcription prompt, the same one vision mode uses.
//
// What the text layer still decides is authority, not the prompt. A readable
// layer outranks vision on characters (#217/#218: a model reading 5414.25 for
// 514.25 off a render). An unreadable one is garble from a font with no
// ToUnicode map (#4) and is dropped, leaving vision as the reading.

use crate::services::pdf::pdf_page_graphics::{PageGraphics, text_is_readable};

/// Whether a hybrid page's text layer stays the authoritative reading.
///
/// Every page sent to vision is read whole with the full transcription prompt,
/// so this decides only which of the two readings wins on characters.
///
/// A raster sheet never keeps it (#8). The layer baked onto a scan scores
/// readable while mangling every subscript, superscript and Greek symbol, so
/// readability alone would hand the garble the last word; `is_scan` is the
/// term that catches it and vision's transcription becomes the reading.
///
/// Off a scan, a readable layer wins: the born-digital case #217/#218 probed,
/// where the PDF's own digits beat a model's read of the render. An unreadable
/// layer is garble from a font with no ToUnicode map (#4), so vision becomes
/// the reading and the garbled layer is dropped. Below the token floor
/// readability abstains and the layer keeps its authority rather than guess.
pub fn text_layer_authoritative(page_text: Option<&str>, graphics: PageGraphics) -> bool {
    if graphics.is_scan() {
        return false;
    }
    page_text
        .map(str::trim)
        .filter(|t| !t.is_empty())
        .is_some_and(text_is_readable)
}

/// How one page reaches the assessment model.
///
/// With no text layer this is the vision reading and nothing else, byte for
/// byte what the pipeline produced before hybrid extraction existed, so
/// vision mode is genuinely the old behaviour rather than a near-copy of it.
///
/// With one, both readings go in, labelled, and the text layer is declared the
/// authority on characters. That ordering is the point of the feature: #217
/// and #218 are both a model misreading digits off a rendered page
/// (`5414.25` for `514.25`, `3000` for `2500`), and the PDF's own text layer
/// carries those same digits exactly. The vision reading stays because it is
/// the only one of the two that can describe a drawing: on the 14-document
/// corpus at `~/Downloads/reg-libraries/upload`, 292 of 484 pages carry both a
/// real text layer and real graphics, so dropping either reading loses
/// something on 60% of pages.
///
/// The labels name the page number rather than saying "above"/"below" because
/// the blocks are concatenated into one document-long string and a positional
/// word stops being true the moment a page is added.
pub fn page_reading_block(
    page_number: usize,
    text_layer: Option<&str>,
    vision_text: &str,
) -> String {
    let Some(layer) = text_layer.map(str::trim).filter(|t| !t.is_empty()) else {
        return vision_text.to_string();
    };
    format!(
        "[Page {page} - text layer, read directly out of the PDF and exact character for \
character. Where any visual reading of this page (the whole page, a section or a figure) \
disagrees with it about a number, a word or a reference, this one is correct.]\n{layer}\n\n[Page {page} - visual \
reading of the rendered page. The only reading that describes drawings, \
diagrams, symbols and layout.]\n{vision}",
        page = page_number,
        layer = layer,
        vision = vision_text
    )
}

/// How a page reaches the model when it was measured to hold nothing a visual
/// reading could add, and its vision call was skipped.
///
/// The label says the page was measured and found to be text, rather than
/// simply omitting the visual block. A page that silently arrives with one
/// reading instead of two is indistinguishable, from the model's side and from
/// a reader's, from a page whose vision call failed - and the two want
/// opposite responses.
pub fn text_only_reading_block(page_number: usize, text_layer: &str) -> String {
    format!(
        "[Page {page} - text layer, read directly out of the PDF and exact character for \
character. This page was measured to carry no drawing, diagram or photograph, so it was \
not also read visually.]\n{layer}",
        page = page_number,
        layer = text_layer.trim()
    )
}

/// How one embedded figure reaches the model, after that page's whole
/// reading and any sections (#274).
///
/// The figure is numbered so two images on one page stay distinguishable,
/// and the label says why it was read again: the page render gave it a
/// fraction of the pixels it was embedded with. The text layer keeps the
/// last word where the two overlap, stated once in the page's text-layer
/// label as it is for sections (#299); on the pages this was measured on it
/// holds only the header and footer, so the figure is the only source for
/// everything drawn inside it.
pub fn figure_reading_block(
    page_number: usize,
    figure: usize,
    figures: usize,
    vision_text: &str,
) -> String {
    format!(
        "[Page {page} - figure {figure} of {figures}, at the resolution it was embedded with]\n{vision}",
        page = page_number,
        figure = figure + 1,
        figures = figures,
        vision = vision_text
    )
}

#[cfg(test)]
mod pdf_text_only_tests;
#[cfg(test)]
mod pdf_text_pairing_tests;
#[cfg(test)]
mod text_authority_tests;
