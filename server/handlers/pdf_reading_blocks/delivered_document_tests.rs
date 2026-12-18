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
    figure_reading_block, page_reading_block, text_only_reading_block, without_reading_labels,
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
/// Pinned deliberately: a delivered document that needs page numbers wants a
/// marker of its own, and that is a separate decision, not a side effect.
#[test]
fn the_page_number_goes_with_the_instruction() {
    let delivered = without_reading_labels(&text_only_reading_block(42, "forty two"));
    assert!(!delivered.contains("42"));
    assert_eq!(delivered, "forty two");
}