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
    NO_VISUAL_CONTENT, hybrid_vision_plan, page_instruction,
};
use crate::services::pdf::pdf_page_graphics::text_is_readable;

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

// --- hybrid vision plan: who is read whole, who keeps the supplement --------

/// Common English prose, long enough (>= 60 tokens) for readability to judge.
const READABLE: &str = "the scope of this standard is to define the requirements for the design and execution of concrete structures it covers the materials used the loads applied and the methods of analysis required to ensure safety and serviceability throughout the intended working life of the structure the rules given here apply to buildings and other works of civil engineering and are intended to be used with the relevant national provisions for each member state";

/// Caesar-shift garble, the shape a font with no ToUnicode map emits (#4).
fn caesar(text: &str, shift: u8) -> String {
    text.chars()
        .map(|c| {
            if c.is_ascii_alphabetic() {
                let base = if c.is_ascii_uppercase() { b'A' } else { b'a' };
                (((c as u8 - base + shift) % 26) + base) as char
            } else {
                c
            }
        })
        .collect()
}

/// The #4 regression: a garbled scan layer must be read whole by vision (no
/// figures-only instruction, vision authoritative), not handed the figures-only
/// prompt that answers NO_VISUAL_CONTENT and leaves garble as the only reading.
#[test]
fn unreadable_layer_is_read_whole_by_vision() {
    let garble = caesar(READABLE, 3);
    assert!(!text_is_readable(&garble), "fixture is not garble");
    let (instruction, authoritative) = hybrid_vision_plan(Some(&garble));
    assert!(
        instruction.is_none(),
        "garbled scan got the figures-only prompt"
    );
    assert!(!authoritative, "garbled scan layer stayed authoritative");
}

/// A readable born-digital layer keeps the figures-only supplement and its
/// authority (#217/#218): the PDF's own digits beat a model's read of the render.
#[test]
fn readable_layer_keeps_the_figures_only_supplement() {
    assert!(text_is_readable(READABLE), "fixture is not readable");
    let (instruction, authoritative) = hybrid_vision_plan(Some(READABLE));
    let instruction = instruction.expect("readable layer must get the figures-only instruction");
    assert!(instruction.contains("Do not transcribe or restate the text layer"));
    assert!(instruction.contains(&format!("reply exactly: {NO_VISUAL_CONTENT}")));
    assert!(authoritative, "readable layer lost its authority");
}

/// No layer, or an empty one, is read whole by vision: the no-text-layer path.
#[test]
fn no_layer_or_empty_is_read_whole_by_vision() {
    assert_eq!(hybrid_vision_plan(None), (None, false));
    assert_eq!(hybrid_vision_plan(Some("")), (None, false));
    assert_eq!(hybrid_vision_plan(Some("   ")), (None, false));
}

/// Below the token floor readability abstains, so a short stamped header keeps
/// the figures-only supplement and its authority rather than guess.
#[test]
fn short_layer_abstains_and_keeps_the_supplement() {
    let (instruction, authoritative) = hybrid_vision_plan(Some("Scope"));
    assert!(instruction.is_some(), "short layer lost its supplement");
    assert!(authoritative, "short layer lost its authority");
}
