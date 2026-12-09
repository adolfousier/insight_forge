// handlers/pdf_reading_blocks/vision_instructions_tests.rs
//
// What a hybrid vision call is asked, and how a reply that adds nothing is
// recognised. Ported from TrueLens `tests/services/vision_instructions_tests.rs`.
// The instructions are pure functions, so the rules a probe showed to matter
// are pinned here on the text itself.
//
// Not ported: the sheet index and section instruction tests, whose subjects
// are still only at TrueLens, and the two tests that pin who is given an
// instruction, since nothing calls one here until the orchestration lands.
//
// Every assertion here was confirmed to go RED when the rule it guards is
// removed from the module it guards.

use crate::handlers::pdf_reading_blocks::{
    NO_VISUAL_CONTENT, adds_nothing_visual, page_instruction,
};

const LAYER: &str = "Foamglas T3+ insulation\nPermavoid 85mm Blue Roof attenuation cell";

// --- a page read whole -------------------------------------------------------

/// The instruction is useless without the text it tells the model not to
/// repeat: the text layer has to be in it, delimited.
#[test]
fn a_page_is_given_its_text_layer() {
    let instruction = page_instruction(LAYER);
    assert!(
        instruction.contains(&format!("<text_layer>\n{LAYER}\n</text_layer>")),
        "{instruction}"
    );
}

/// The whole point: the model is told the reader has the text, and not to
/// repeat it. This is the sentence that took Roof-Types p2+p4 from 73,567
/// characters of vision output to 16,631.
#[test]
fn a_page_is_told_not_to_restate_its_text_layer() {
    let instruction = page_instruction(LAYER);
    assert!(
        instruction.contains("the reader already has it"),
        "{instruction}"
    );
    assert!(
        instruction.contains("Do not transcribe or restate the text layer"),
        "{instruction}"
    );
}

/// The rule the probe hinged on. Without it the model named layers by their
/// hatch ("hexagonal cells", "batt hatching") and a build-up order could not
/// be tied to a product: 15 of 21 facts, against 19-20 with it.
#[test]
fn elements_are_named_by_their_labels_not_their_hatch() {
    let instruction = page_instruction(LAYER);
    assert!(
        instruction.contains("Name every element by its label"),
        "{instruction}"
    );
    assert!(
        instruction.contains("never by its hatch or colour"),
        "{instruction}"
    );
}

/// Raster text is in no text layer. Smoke-Vent p12's calc tables exist only
/// as pixels, and this rule is what kept all 28 of their numbers.
#[test]
fn text_only_in_a_picture_is_still_transcribed() {
    let instruction = page_instruction(LAYER);
    assert!(
        instruction.contains("NOT in the text layer")
            && instruction.contains("is transcribed verbatim"),
        "{instruction}"
    );
}

/// A page with nothing visual has a one-line answer the caller recognises.
#[test]
fn a_page_has_a_marker_for_nothing_visual() {
    assert!(page_instruction(LAYER).contains(&format!("reply exactly: {NO_VISUAL_CONTENT}")));
}

// --- recognising a reply that adds nothing -----------------------------------

#[test]
fn the_marker_alone_adds_nothing() {
    assert!(adds_nothing_visual(NO_VISUAL_CONTENT));
}

/// Vision clients prefix the page number to every reply.
#[test]
fn the_marker_under_a_page_prefix_adds_nothing() {
    assert!(adds_nothing_visual("[Page 4]\nNO VISUAL CONTENT"));
}

/// The small liberties a model takes with a one-line answer.
#[test]
fn the_marker_with_case_whitespace_or_a_full_stop_adds_nothing() {
    assert!(adds_nothing_visual("  No visual content.\n"));
}

/// A reply that says more than the marker is a reading, and dropping it would
/// drop whatever it said.
#[test]
fn a_reading_that_mentions_the_marker_is_kept() {
    assert!(!adds_nothing_visual(
        "NO VISUAL CONTENT\n- Permavoid cells -> above Foamglas T3+"
    ));
    assert!(!adds_nothing_visual("- Foamglas T3+ below Permavoid cells"));
}

/// Only a page-number line is skipped: any other first line is the reading.
#[test]
fn only_a_page_number_line_is_treated_as_a_prefix() {
    assert!(!adds_nothing_visual("Section r1c1\nNO VISUAL CONTENT"));
}
