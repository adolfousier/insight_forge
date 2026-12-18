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

use std::borrow::Cow;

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

/// The label shapes the block builders above emit. Matched on their own
/// wording, not on any line opening `[Page `, so a document that really does
/// start a line that way keeps it.
const READING_LABEL_MARKERS: [&str; 3] = [
    " - text layer, read directly out of the PDF",
    " - visual reading of the rendered page.",
    ", at the resolution it was embedded with]",
];

fn is_reading_label(line: &str) -> bool {
    line.starts_with("[Page ") && READING_LABEL_MARKERS.iter().any(|m| line.contains(m))
}

/// The delivered document, with the model's instructions taken out.
///
/// Every label above addresses the assessment model. `scrape_url` writes its
/// return values straight to disk, so a label left in reaches a reader and any
/// agent that fetches the file to check it against a regulatory document.
/// Neither is the model the label speaks to, and neither needs the instruction:
/// which reading wins on characters is decided in code, by
/// `text_layer_authoritative`, before the block is built.
///
/// The page number goes with the label. A delivered document that wants one
/// needs a page marker of its own, not an instruction sentence.
///
/// Measured over 4,875 labels in 28 delivered corpora under
/// `server/data/scrape_content`: every label removed, 0 left, and 0 lines
/// opening `[Page ` that were not a label, so nothing else was eaten.
pub fn without_reading_labels(document: &str) -> Cow<'_, str> {
    if !document.lines().any(is_reading_label) {
        return Cow::Borrowed(document);
    }
    let mut out = String::with_capacity(document.len());
    for line in document.split_inclusive('\n') {
        let bare = line.strip_suffix('\n').unwrap_or(line);
        if is_reading_label(bare) {
            continue;
        }
        out.push_str(line);
    }
    Cow::Owned(out)
}

const TEXT_LAYER_LABEL: &str = READING_LABEL_MARKERS[0];
const VISUAL_PAGE_LABEL: &str = READING_LABEL_MARKERS[1];

/// Whether a reading carries a markdown pipe table: a header row opening and
/// closing with `|`, then a separator row of only `|`, `-`, `:` and spaces.
/// Vision renders a table this way. The flattened text layer never does: its
/// columns arrive interleaved as prose, with no separator row.
fn carries_pipe_table(block: &str) -> bool {
    let mut header = false;
    for line in block.lines() {
        let row = line.trim();
        if !row.starts_with('|') || !row.ends_with('|') {
            header = false;
            continue;
        }
        let separator = row.contains('-')
            && row
                .chars()
                .all(|c| matches!(c, '|' | '-' | ':' | ' ' | '\t'));
        if separator {
            if header {
                return true;
            }
        } else {
            header = true;
        }
    }
    false
}

/// The page number a reading label names, `[Page {n} ...]`.
fn label_page(label: &str) -> Option<usize> {
    let rest = label.strip_prefix("[Page ")?;
    let digits: String = rest.chars().take_while(|c| c.is_ascii_digit()).collect();
    digits.parse().ok()
}

/// The delivered document with the flattened text-layer duplicate of a table
/// page taken out.
///
/// A hybrid page delivers two readings: the text layer, exact on characters,
/// and the visual reading, the only one that can lay out a table. On a table
/// page the text layer arrives flattened, its columns interleaved into prose
/// and its symbols garbled (`h G 0,2t` for `h ≤ 0,2t`), while the visual
/// reading carries the correct pipe table. Delivering both hands a reader the
/// same table twice, once wrong. Adolfo's call on #10: the correct table
/// survives, the flattened duplicate goes.
///
/// Only the delivery is touched. The assessment model still receives both
/// readings with the text layer declared authoritative on characters
/// (#217/#218); this runs on the labelled document before the labels are
/// stripped, and removes a text-layer block only when the SAME page's visual
/// reading carries a pipe table. A drawing page (no table), a text-only page,
/// a figure and a failed page all keep everything they had.
pub fn without_flattened_table_layers(document: &str) -> Cow<'_, str> {
    let lines: Vec<&str> = document.split_inclusive('\n').collect();
    let mut labels: Vec<usize> = Vec::new();
    for (i, &line) in lines.iter().enumerate() {
        let bare = line.strip_suffix('\n').unwrap_or(line);
        if is_reading_label(bare) {
            labels.push(i);
        }
    }
    if labels.is_empty() {
        return Cow::Borrowed(document);
    }

    let mut drop = vec![false; lines.len()];
    let mut changed = false;
    for (k, &start) in labels.iter().enumerate() {
        let bare = lines[start].strip_suffix('\n').unwrap_or(lines[start]);
        if !bare.contains(TEXT_LAYER_LABEL) {
            continue;
        }
        let Some(page) = label_page(bare) else {
            continue;
        };
        // The visual reading of the same page must be the very next label.
        let Some(&visual) = labels.get(k + 1) else {
            continue;
        };
        let visual_bare = lines[visual].strip_suffix('\n').unwrap_or(lines[visual]);
        if !visual_bare.contains(VISUAL_PAGE_LABEL) || label_page(visual_bare) != Some(page) {
            continue;
        }
        let end = labels.get(k + 2).copied().unwrap_or(lines.len());
        let visual_block: String = lines[visual + 1..end].concat();
        if carries_pipe_table(&visual_block) {
            for slot in &mut drop[start..visual] {
                *slot = true;
            }
            changed = true;
        }
    }

    if !changed {
        return Cow::Borrowed(document);
    }
    let mut out = String::with_capacity(document.len());
    for (i, &line) in lines.iter().enumerate() {
        if !drop[i] {
            out.push_str(line);
        }
    }
    Cow::Owned(out)
}

/// The marker every delivered page carries, naming its page and its document.
///
/// The shape is the one the vision client has always appended to its reply, so
/// a page does not change its marker format when it stops going to vision.
/// The name is trimmed of trailing dots and uppercased exactly as the vision
/// client does it, because a cached reply and a fresh one must agree.
pub fn page_marker(page_num: usize, total_pages: usize, document_name: &str) -> String {
    format!(
        "--PAGE {}/{} - {}--",
        page_num,
        total_pages,
        document_name.trim_end_matches('.').to_uppercase()
    )
}

/// The page a vision call could not read, after every retry.
///
/// Both loops push this, vision mode and hybrid, so a failed page names itself
/// in either mode. The marker is part of it because the vision client stamps
/// only a reply it actually got: in `part-a-latest` BS_8103-1-2011 marked 60 of
/// its 66 pages, and the six it missed were exactly the six that failed, so a
/// reader could not tell which page was gone.
pub fn failed_page_block(page_num: usize, total_pages: usize, document_name: &str) -> String {
    format!(
        "ERROR: Failed to process page {}/{} after all retries\n\n{}",
        page_num,
        total_pages,
        page_marker(page_num, total_pages, document_name)
    )
}

/// Whether a line is a page marker rather than document text. Both numbers
/// must be digits and a name must follow, so a prose line that happens to
/// open the same way keeps its place.
fn is_page_marker(line: &str) -> bool {
    let line = line.trim();
    let Some(rest) = line.strip_prefix("--PAGE ") else {
        return false;
    };
    let Some(body) = rest.strip_suffix("--") else {
        return false;
    };
    let Some((numbers, name)) = body.split_once(" - ") else {
        return false;
    };
    let Some((page, total)) = numbers.split_once('/') else {
        return false;
    };
    let digits = |text: &str| !text.is_empty() && text.chars().all(|c| c.is_ascii_digit());
    !name.is_empty() && digits(page) && digits(total)
}

/// A reading with the marker the vision client stamped on it taken out.
///
/// The marker belongs to the page, not to the API call. Only a page that went
/// to vision got one, so in `part-a-hybrid-1218` BS_8298-3 marked pages 1, 14,
/// 17, 19 and 24 and left 21 of its 26 pages with no page number at all. A
/// page read whole and then read again figure by figure was stamped once per
/// call with the same number: 12 duplicates across the delivered corpora.
/// The assembly puts exactly one marker on the page instead, so every page
/// carries one and no page carries two.
pub fn without_page_marker(text: &str) -> Cow<'_, str> {
    if !text.lines().any(is_page_marker) {
        return Cow::Borrowed(text);
    }
    let mut out = String::with_capacity(text.len());
    for line in text.split_inclusive('\n') {
        let bare = line.strip_suffix('\n').unwrap_or(line);
        if !is_page_marker(bare) {
            out.push_str(line);
        }
    }
    Cow::Owned(out)
}

#[cfg(test)]
mod delivered_document_tests;
#[cfg(test)]
mod pdf_text_only_tests;
#[cfg(test)]
mod pdf_text_pairing_tests;
#[cfg(test)]
mod text_authority_tests;
