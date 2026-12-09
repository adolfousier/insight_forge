// handlers/pdf_reading_blocks/pdf_text_pairing_tests.rs
//
// How a paired page is written out (`page_reading_block`), and how a figure
// read again is. Ported from TrueLens
// `tests/services/pdf_text_pairing_tests.rs`.
//
// Deliberately not tests of extraction: `pdf_text_extract` owns the layout
// rules and `pdf_text_sandbox` owns the process boundary. What is pinned here
// is the block, because it is the part that is silent when it is wrong: a
// vision-mode path that is only nearly identical to the old one is a
// regression on every document that is not using the feature.
//
// Not ported: the `fit_pages` half of the file, which
// `tests/pdf_text_sandbox_tests.rs` already holds, and the `api_model` test,
// since a document stores no model name here.
//
// Every assertion here was confirmed to go RED when the rule it guards is
// removed from the module it guards.

use crate::handlers::pdf_reading_blocks::{
    figure_image_markdown, figure_reading_block, page_reading_block, with_figure_image,
};

// ---------------------------------------------------------------------------
// page_reading_block
// ---------------------------------------------------------------------------

/// Flag off, or no text layer: the page must reach the model as exactly the
/// bytes the pipeline produced before this feature existed. Not "close to":
/// this is the assertion that makes the default-off flag a true no-op.
#[test]
fn no_text_layer_returns_the_vision_reading_unchanged() {
    let vision = "FIRE STRATEGY\nFFL 150655\n";
    assert_eq!(page_reading_block(3, None, vision), vision);
}

/// A text layer that exists but is whitespace is the same as no text layer.
/// `fit_pages` keeps blank pages on purpose to hold positions, so this is
/// the branch that stops those placeholders reaching the prompt as empty
/// authoritative blocks.
#[test]
fn a_blank_text_layer_returns_the_vision_reading_unchanged() {
    let vision = "a drawing with no text layer";
    assert_eq!(page_reading_block(2, Some("  \n\t "), vision), vision);
}

/// Both readings reach the model when both exist. Losing either one is the
/// failure this feature is balanced against: the text layer carries the exact
/// digits, the vision reading is the only one that can describe the drawing
/// they label.
#[test]
fn both_readings_are_present_when_a_text_layer_exists() {
    let block = page_reading_block(3, Some("FFL 150655"), "a section through the lift shaft");
    assert!(
        block.contains("FFL 150655"),
        "text layer dropped from the block: {block}"
    );
    assert!(
        block.contains("a section through the lift shaft"),
        "vision reading dropped from the block: {block}"
    );
}

/// Order and precedence are the feature. The text layer must come first and be
/// named the authority on characters, or the model has two readings and no
/// rule for choosing between them, which is where it was before.
#[test]
fn the_text_layer_leads_and_is_declared_authoritative() {
    let block = page_reading_block(3, Some("514.25"), "5414.25");
    let layer_at = block.find("514.25").expect("text layer missing");
    let vision_at = block.find("5414.25").expect("vision reading missing");
    assert!(
        layer_at < vision_at,
        "the vision reading precedes the text layer: {block}"
    );
    assert!(
        block[..vision_at].contains("this one is correct"),
        "nothing tells the model which reading wins: {block}"
    );
    // Sections and figures carry no rule of their own (#299), so this one
    // has to name them.
    assert!(
        block[..vision_at].contains("a section or a figure"),
        "the rule does not reach the page's sections and figures: {block}"
    );
}

/// Both labels name the page. The blocks are concatenated into one
/// document-long string, so a label that said "above" or "below" would stop
/// being true as soon as another page was appended.
#[test]
fn both_labels_carry_the_page_number() {
    let block = page_reading_block(7, Some("layer"), "vision");
    assert_eq!(
        block.matches("Page 7").count(),
        2,
        "expected the page number on both labels: {block}"
    );
}

/// Surrounding whitespace is the extractor's, not content. It is trimmed so
/// the label and the first line of text are not separated by a blank run.
#[test]
fn the_text_layer_is_trimmed_before_it_is_labelled() {
    let block = page_reading_block(1, Some("\n\n  3075  \n\n"), "vision");
    assert!(
        block.contains("]\n3075"),
        "text layer not trimmed against its label: {block}"
    );
}

// --- a figure read again -----------------------------------------------------

#[test]
fn a_figure_reading_is_numbered_and_subordinate_to_the_text_layer() {
    let block = figure_reading_block(9, 1, 3, "1,600 mm");
    // The precedence rule is on the page's text-layer label, once (#299).
    assert_eq!(
        block,
        "[Page 9 - figure 2 of 3, at the resolution it was embedded with]\n1,600 mm"
    );
}

#[test]
fn a_figure_image_link_keeps_the_caption_and_relative_path() {
    assert_eq!(
        figure_image_markdown(
            "Figure 7 - Three-way adjustment of fixings",
            "images/bs/figure-7-three-way-adjustment-of-fixings-page-6.jpg"
        ),
        "![Figure 7 - Three-way adjustment of fixings](images/bs/figure-7-three-way-adjustment-of-fixings-page-6.jpg)"
    );
}

#[test]
fn brackets_in_a_caption_cannot_break_the_image_alt_text() {
    assert_eq!(
        figure_image_markdown("Figure 7 [detail]", "images/bs/figure-7.jpg"),
        "![Figure 7 \\[detail\\]](images/bs/figure-7.jpg)"
    );
}

#[test]
fn a_figure_page_block_carries_its_captioned_image() {
    let block = with_figure_image(
        "page reading".to_string(),
        Some("Figure 7 - Three-way adjustment"),
        Some("images/bs/figure-7-page-6.jpg"),
    );

    assert!(block.starts_with("page reading\n\n"));
    assert!(block.contains("![Figure 7 - Three-way adjustment]"));
    assert!(block.contains("(images/bs/figure-7-page-6.jpg)"));
}

#[test]
fn a_page_without_a_caption_carries_no_image_reference() {
    for link in [None, Some("images/bs/orphaned-page-6.jpg")] {
        let block = with_figure_image("page reading".to_string(), None, link);
        assert_eq!(block, "page reading");
        assert!(!block.contains("!["));
    }
}
