// handlers/pdf_reading_blocks.rs - what a hybrid vision call is asked, and how
// a page's readings reach the model.
//
// Ported from TrueLens, whose hybrid extraction this follows:
// `services/vision/instructions.rs` and the reading blocks of
// `services/vision/mod.rs`. The wording is the wording TrueLens probed and is
// not edited here: every sentence a test pins is typed out in full below.
//
// Not ported, because nothing here reads a sheet in sections yet: the sheet
// index instruction, the section instruction and the tile reading block. They
// stay at TrueLens until that changes.
//
// Unreferenced until the hybrid orchestration lands, so no behaviour change.

// In `vision` mode a page's reading is the only source of its text, so
// `VISION_PROMPT` asks for every word verbatim. In hybrid the PDF's own text
// layer is already sent first and outranks vision on characters, and asking
// for the same words again is what turned 37,918 characters of Roof-Types into
// 433,945 at the routing gate. These instructions hand the model the page's
// text layer and ask only for what it cannot carry.
//
// Probed on dev (Roof-Types p2 and p4, 13 images each, gemini-3.8-flash)
// against 21 visual facts read off the two sheets by eye:
//
//   current VISION_PROMPT   73,567 chars   21/21 facts   880 s
//   these instructions      16,631 chars   19-20/21      238 s
//
// Pages without sections were probed on Smoke-Vent p5, p11 and p12: p12's
// calc tables exist only as pixels, and all 28 raster-only numbers the
// current prompt read were still read. Embedded figures (#274) were probed
// too and lost their raster callouts (p9: 8 of 10, then 2; p10: 11 of 12,
// then 6), so they are not given an instruction here and keep VISION_PROMPT.
//
//
// The wording is the probed wording. The first draft asked for labels to be
// quoted sparingly, and the model answered with "hexagonal cells" and "batt
// hatching" instead of the products they are: 15/21. Naming every element by
// its label is the rule that made the difference.

use crate::services::pdf::pdf_page_graphics::text_is_readable;

/// What a vision call replies when an image adds nothing to the text layer.
pub const NO_VISUAL_CONTENT: &str = "NO VISUAL CONTENT";

const RULES: &str = "Describe only what the text layer cannot carry, tersely:
- Name every element by its label as it appears in the text layer, in its shortest unambiguous form (e.g. \"Foamglas T3+\", \"Permavoid cells\"), never by its hatch or colour. Describe hatch, colour or line type only for an element that has no label, or when a legend gives it a meaning.
- Each build-up or assembly: one line giving its layers in order, top to bottom or outside to inside, by name; say which layers turn up, wrap or continue past a junction.
- Each leader line, arrow or level mark: \"label -> what it points to\".
- Spatial facts the text cannot carry: what sits on, inside, beside or connects to what; the substrate or deck type; symbols; colour-coded legends and what each colour identifies; anything shown only as a picture.
- Text that appears in a picture but is NOT in the text layer (a raster image, screenshot or scanned table) is transcribed verbatim; append [uncertain] to any value you cannot read with full confidence.
Do not transcribe or restate the text layer. Skip title blocks, general notes, logos and borders unless they carry a visual fact. No preamble, no summary, no repetition.";

/// A page read whole, and not also in sections.
pub fn page_instruction(text_layer: &str) -> String {
    format!(
        "You are reading one page of a construction or regulatory document. Its text layer, \
extracted exactly from the PDF, is between the <text_layer> tags. It is authoritative for every \
word, number and dimension, and the reader already has it.

{RULES}
If the page carries nothing visual beyond its text, reply exactly: {NO_VISUAL_CONTENT}

<text_layer>
{text_layer}
</text_layer>"
    )
}

/// What a hybrid page sent to vision is asked, and whether its text layer
/// stays the authoritative reading. Returns `(instruction, text_authoritative)`.
///
/// A readable text layer keeps the figures-only supplement ([`page_instruction`])
/// and stays authoritative: the born-digital case #217/#218 probed, where the
/// PDF's own digits beat a model's read of the render. An unreadable layer is a
/// scan whose embedded text is garble from a font with no ToUnicode map, so the
/// figures-only prompt would answer `NO_VISUAL_CONTENT` and leave that garble as
/// the page's only reading (#4). Such a page is read whole by vision instead: no
/// figures-only instruction, so the call falls back to the full-transcription
/// `VISION_PROMPT` exactly as the no-text-layer path does, and vision becomes the
/// reading with the garbled layer dropped.
pub fn hybrid_vision_plan(page_text: Option<&str>) -> (Option<String>, bool) {
    match page_text.map(str::trim).filter(|t| !t.is_empty()) {
        Some(text) if text_is_readable(text) => (Some(page_instruction(text)), true),
        _ => (None, false),
    }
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
mod vision_instructions_tests;
