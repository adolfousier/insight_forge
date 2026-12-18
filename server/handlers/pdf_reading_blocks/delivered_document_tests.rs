// handlers/pdf_reading_blocks/delivered_document_tests.rs
//
// What a reader gets, as opposed to what the assessment model is told.
//
// The labels in `pdf_reading_blocks` are instructions to a model. `scrape_url`
// writes its return values straight to disk, so before this rule existed every
// delivered file carried them: 4,875 labels across 28 corpora under
// `server/data/scrape_content`, 61 of them in the 61 pages of
// `part-a-hybrid-1218`. A reader and any agent fetching the file to check it
// against a regulatory document were both being handed a prompt.
//
// What is pinned here is the boundary, not the wording. The wording stays
// exactly as TrueLens probed it and `pdf_text_pairing_tests` still pins it.

use std::borrow::Cow;

use crate::handlers::pdf_reading_blocks::{
    failed_page_block, figure_reading_block, page_marker, page_reading_block,
    text_only_reading_block, without_flattened_table_layers, without_page_marker,
    without_reading_labels,
};

// ---------------------------------------------------------------------------
// the instructions go
// ---------------------------------------------------------------------------

/// Both labels on a paired page are instructions, and neither reaches the
/// reader. The readings themselves do: dropping a reading to drop its label
/// would lose the drawing on 60% of pages.
#[test]
fn the_paired_page_instructions_never_reach_the_delivered_document() {
    let block = page_reading_block(3, Some("FFL 150655"), "a section through the lift shaft");
    assert!(block.contains("this one is correct"));
    let delivered = without_reading_labels(&block);
    assert!(!delivered.contains("[Page "));
    assert!(!delivered.contains("this one is correct"));
    assert!(!delivered.contains("visual reading of the rendered page"));
    assert!(delivered.contains("FFL 150655"));
    assert!(delivered.contains("a section through the lift shaft"));
}

/// The text-only label is the same class of instruction: it tells the model
/// why a page has one reading instead of two. A reader does not need the
/// reason, only the text.
#[test]
fn the_text_only_instruction_never_reaches_the_delivered_document() {
    let block = text_only_reading_block(7, "Pit Depth 4475");
    assert!(block.contains("not also read visually"));
    let delivered = without_reading_labels(&block);
    assert!(!delivered.contains("[Page "));
    assert_eq!(delivered, "Pit Depth 4475");
}

/// A figure read again carries its own label, and it goes the same way.
#[test]
fn the_figure_instruction_never_reaches_the_delivered_document() {
    let block = figure_reading_block(9, 1, 3, "1,600 mm");
    assert!(block.contains("at the resolution it was embedded with"));
    let delivered = without_reading_labels(&block);
    assert!(!delivered.contains("[Page "));
    assert_eq!(delivered, "1,600 mm");
}

/// Every label in a document-long string goes, and the page separator the
/// scraper joins blocks with survives them.
#[test]
fn every_label_in_a_multi_page_document_goes() {
    let doc = [
        text_only_reading_block(1, "one"),
        page_reading_block(2, Some("two"), "vision two"),
        text_only_reading_block(3, "three"),
    ]
    .join("\n\n---\n\n");
    let delivered = without_reading_labels(&doc);
    assert!(!delivered.contains("[Page "));
    assert_eq!(delivered.matches("---").count(), 2);
    assert!(delivered.contains("one"));
    assert!(delivered.contains("vision two"));
    assert!(delivered.contains("three"));
}

// ---------------------------------------------------------------------------
// nothing else goes
// ---------------------------------------------------------------------------

/// A document line that opens the same way but is not one of the three probed
/// labels is content. Matching on `[Page ` alone would eat it.
#[test]
fn a_line_that_only_looks_like_a_label_is_kept() {
    let doc = "[Page 12 of the standard] is referenced in the annex\n";
    assert_eq!(without_reading_labels(doc), doc);
}

/// Only the label line goes. The prose on either side of it keeps its own
/// lines and its own order.
#[test]
fn the_readings_around_a_label_survive_it() {
    let doc = format!(
        "prose one\n{}\nprose two\n",
        text_only_reading_block(1, "Pit Depth 4475")
    );
    assert_eq!(
        without_reading_labels(&doc),
        "prose one\nPit Depth 4475\nprose two\n"
    );
}

/// A document with no label is not copied. Vision mode and the HTML path both
/// arrive here, and neither should pay for a rule that has nothing to remove.
#[test]
fn a_document_with_no_labels_is_borrowed_not_copied() {
    let doc = "FFL 150655\nPit Depth 4475\n";
    assert!(matches!(without_reading_labels(doc), Cow::Borrowed(_)));
}

/// The page number is part of the instruction sentence, so it goes with it.
/// The page marker carries it instead, one per page, stamped by the assembly.
#[test]
fn the_page_number_goes_with_the_instruction() {
    let block = text_only_reading_block(42, "forty two");
    let delivered = without_reading_labels(&block);
    assert!(!delivered.contains("42"));
    assert_eq!(delivered, "forty two");
}

// ---------------------------------------------------------------------------
// the page marker
// ---------------------------------------------------------------------------

/// The shape is the vision client's, character for character. A page that
/// stops going to vision must not change the marker format a reader or a
/// downstream parser already sees on the pages that did.
#[test]
fn the_marker_is_the_shape_the_vision_client_has_always_stamped() {
    assert_eq!(page_marker(1, 26, "BS_8298-3"), "--PAGE 1/26 - BS_8298-3--");
    assert_eq!(
        page_marker(14, 26, "BS_8298-3"),
        "--PAGE 14/26 - BS_8298-3--"
    );
}

/// The vision client trims trailing dots and uppercases the name. A cached
/// reply and a freshly stamped page have to agree on the name.
#[test]
fn the_marker_name_is_trimmed_and_uppercased_like_the_vision_client() {
    assert_eq!(page_marker(3, 9, "bs_8298-3.."), "--PAGE 3/9 - BS_8298-3--");
}

/// A text-only page never calls vision, so it never got a marker. These are
/// the pages that were missing: 21 of the 26 of BS_8298-3 in part-a-hybrid-1218.
#[test]
fn a_text_only_page_carries_a_marker_too() {
    let block = text_only_reading_block(2, "Pit Depth 4475");
    let delivered = without_reading_labels(&block);
    assert!(
        !delivered.contains("--PAGE"),
        "the block itself carries none"
    );
    let page = format!("{}\n\n{}", delivered, page_marker(2, 26, "BS_8298-3"));
    assert!(page.ends_with("--PAGE 2/26 - BS_8298-3--"));
    assert!(page.contains("Pit Depth 4475"));
}

/// The vision client appends its own marker. The assembly takes it out, so the
/// page is stamped once at the end of the page, not once at the end of a reply.
#[test]
fn the_vision_replys_own_marker_is_taken_out() {
    let reply = "a section through the lift shaft\n\n--PAGE 14/26 - BS_8298-3--";
    let stripped = without_page_marker(reply);
    assert!(!stripped.contains("--PAGE"));
    assert!(stripped.contains("a section through the lift shaft"));
}

/// A figure is read with the same page number as its page, so the vision
/// client stamped that number again: 12 duplicates across the delivered
/// corpora. One page, one marker, figures included.
#[test]
fn a_figure_reply_does_not_stamp_its_page_a_second_time() {
    let reply = "the shaft\n\n--PAGE 19/26 - BS_8298-3--";
    let figure_reply = "1,600 mm\n\n--PAGE 19/26 - BS_8298-3--";
    let page = page_reading_block(19, Some("1,600 mm"), &without_page_marker(reply));
    let figure = figure_reading_block(19, 0, 2, &without_page_marker(figure_reply));
    let stamped = format!(
        "{}\n\n{}\n\n{}",
        page,
        figure,
        page_marker(19, 26, "BS_8298-3")
    );
    assert_eq!(stamped.matches("--PAGE 19/26").count(), 1);
    assert!(stamped.contains("1,600 mm"));
}

/// A prose line that opens the same way is not a marker. Both numbers must be
/// digits and a name must follow them.
#[test]
fn a_document_line_that_only_looks_like_a_marker_survives() {
    let doc = "--PAGE notes - see annex--\n--PAGE 1/26--\nreal text\n";
    assert_eq!(without_page_marker(doc), doc);
}

/// A reading with no marker is not copied.
#[test]
fn a_reading_with_no_marker_is_borrowed_not_copied() {
    assert!(matches!(
        without_page_marker("plain text\n"),
        Cow::Borrowed(_)
    ));
}

/// A page whose vision call failed after every retry still says which page it
/// is. In `part-a-latest` BS_8103-1-2011 marked 60 of its 66 pages and the six
/// it missed were exactly the six that failed, so a reader could not tell
/// which page was gone. Both loops push this one block, vision and hybrid.
#[test]
fn a_failed_page_carries_the_marker_the_reply_would_have_carried() {
    assert_eq!(
        failed_page_block(13, 66, "BS_8103-1-2011"),
        "ERROR: Failed to process page 13/66 after all retries\n\n--PAGE 13/66 - BS_8103-1-2011--"
    );
}

/// One marker on a failed page, and taking it out leaves the error text whole.
#[test]
fn a_failed_page_is_stamped_once() {
    let block = failed_page_block(19, 66, "BS_8103-1-2011");
    assert_eq!(block.matches("--PAGE ").count(), 1);
    assert_eq!(
        without_page_marker(&block),
        "ERROR: Failed to process page 19/66 after all retries\n\n"
    );
}

// ---------------------------------------------------------------------------
// the flattened table duplicate goes (#10, Adolfo's call: the correct table)
// ---------------------------------------------------------------------------

/// The delivery transform the scraper runs: drop the flattened table layer,
/// then strip the model's labels.
fn delivered(document: &str) -> String {
    without_reading_labels(&without_flattened_table_layers(document)).into_owned()
}

/// A table page delivers the visual pipe table, not the flattened text layer
/// that interleaves its columns and garbles its symbols (`h G 0,2t` for
/// `h ≤ 0,2t`). The correct table is the visual reading.
#[test]
fn a_table_page_delivers_the_visual_table_not_the_flattened_layer() {
    let layer = "Main criterion Imperfection type\nh G 0,2t\na H 90°";
    let vision =
        "## Table 7\n\n| Main criterion | Symbol |\n|---|---|\n| Linear misalignment | h ≤ 0,2t |";
    let out = delivered(&page_reading_block(20, Some(layer), vision));
    assert!(
        out.contains("| Main criterion | Symbol |"),
        "table lost: {out}"
    );
    assert!(out.contains("h ≤ 0,2t"), "correct row lost: {out}");
    assert!(!out.contains("h G 0,2t"), "flattened layer survived: {out}");
    assert!(!out.contains("[Page "), "label survived: {out}");
}

/// A drawing page has no pipe table in its visual reading, so both readings
/// stay. This is the 60% of pages the dual reading exists for; the table rule
/// must not eat them.
#[test]
fn a_drawing_page_keeps_both_readings() {
    let out = delivered(&page_reading_block(
        3,
        Some("FFL 150655"),
        "a section through the lift shaft",
    ));
    assert!(out.contains("FFL 150655"), "text layer lost: {out}");
    assert!(
        out.contains("a section through the lift shaft"),
        "vision lost: {out}"
    );
}

/// A text-only page never went to vision, so it has no visual table to prefer.
/// Its single reading stays.
#[test]
fn a_text_only_page_keeps_its_reading() {
    assert_eq!(
        delivered(&text_only_reading_block(7, "Pit Depth 4475")),
        "Pit Depth 4475"
    );
}

/// In a document-long string only the table page loses its layer. The
/// text-only page, the drawing page and the page separators all survive.
#[test]
fn only_the_table_page_loses_its_layer_in_a_multi_page_document() {
    let doc = [
        text_only_reading_block(1, "one"),
        page_reading_block(
            2,
            Some("flattened garble"),
            "| a | b |\n| - | - |\n| 1 | 2 |",
        ),
        page_reading_block(3, Some("three layer"), "a drawing, no table"),
    ]
    .join("\n\n---\n\n");
    let out = delivered(&doc);
    assert!(out.contains("one"), "text-only page lost: {out}");
    assert!(
        !out.contains("flattened garble"),
        "table layer survived: {out}"
    );
    assert!(out.contains("| a | b |"), "table lost: {out}");
    assert!(
        out.contains("three layer"),
        "drawing page layer lost: {out}"
    );
    assert!(
        out.contains("a drawing, no table"),
        "drawing page vision lost: {out}"
    );
    assert_eq!(
        out.matches("---").count(),
        2,
        "page separators changed: {out}"
    );
}

/// A `|` in prose with no separator row is not a table. Both readings stay.
#[test]
fn a_pipe_in_prose_without_a_separator_is_not_a_table() {
    let out = delivered(&page_reading_block(
        5,
        Some("layer text"),
        "use | as a divider in prose",
    ));
    assert!(out.contains("layer text"), "text layer lost: {out}");
    assert!(
        out.contains("use | as a divider in prose"),
        "vision lost: {out}"
    );
}

/// A figure read again on a table page is its own reading at its own
/// resolution. Removing the flattened page layer must not touch it.
#[test]
fn a_figure_on_a_table_page_survives_the_layer_removal() {
    let page = page_reading_block(20, Some("flattened"), "| a |\n|---|\n| 1 |");
    let figure = figure_reading_block(20, 0, 1, "detail at full resolution");
    let out = delivered(&format!("{page}\n\n{figure}"));
    assert!(!out.contains("flattened"), "table layer survived: {out}");
    assert!(out.contains("| a |"), "table lost: {out}");
    assert!(
        out.contains("detail at full resolution"),
        "figure lost: {out}"
    );
}

/// The suppression is delivery-only. The block the assessment model receives
/// still carries both readings and the text layer's authority on characters
/// (#217/#218); that prompt is built before this rule runs and is not touched.
#[test]
fn the_model_prompt_still_carries_both_readings_on_a_table_page() {
    let block = page_reading_block(20, Some("h G 0,2t"), "| a |\n|---|\n| h ≤ 0,2t |");
    assert!(
        block.contains("this one is correct"),
        "authority rule lost: {block}"
    );
    assert!(
        block.contains("h G 0,2t"),
        "text layer lost from prompt: {block}"
    );
    assert!(
        block.contains("h ≤ 0,2t"),
        "vision lost from prompt: {block}"
    );
}

/// A document with no reading label is not copied. Vision mode and the HTML
/// path arrive here with no labels and pay nothing for the rule.
#[test]
fn a_document_with_no_labels_is_borrowed_not_copied_by_the_table_rule() {
    let doc = "| a | b |\n|---|---|\n| 1 | 2 |\n";
    assert!(matches!(
        without_flattened_table_layers(doc),
        Cow::Borrowed(_)
    ));
}
