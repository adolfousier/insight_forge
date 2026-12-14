// handlers/pdf_reading_blocks/text_authority_tests.rs
//
// Which of a hybrid page's two readings wins on characters. Every page sent to
// vision is read whole with the configured full-transcription prompt, so the
// text layer no longer chooses the prompt: it only chooses authority.
//
// Every assertion here was confirmed to go RED when the rule it guards is
// removed from the module it guards.

use crate::handlers::pdf_reading_blocks::text_layer_authoritative;
use crate::services::pdf::pdf_page_graphics::text_is_readable;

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

/// A readable born-digital layer keeps its authority (#217/#218): the PDF's own
/// digits beat a model's read of the render.
#[test]
fn readable_layer_stays_authoritative() {
    assert!(text_is_readable(READABLE), "fixture is not readable");
    assert!(text_layer_authoritative(Some(READABLE)));
}

/// The #4 regression: a garbled scan layer is dropped, so vision is the page's
/// reading rather than the garble the font emitted.
#[test]
fn unreadable_layer_is_dropped() {
    let garble = caesar(READABLE, 3);
    assert!(!text_is_readable(&garble), "fixture is not garble");
    assert!(!text_layer_authoritative(Some(&garble)));
}

/// No layer, or an empty one, leaves vision as the page's only reading.
#[test]
fn no_layer_or_empty_leaves_vision_alone() {
    assert!(!text_layer_authoritative(None));
    assert!(!text_layer_authoritative(Some("")));
    assert!(!text_layer_authoritative(Some("   ")));
}

/// Below the token floor readability abstains, so a short stamped header keeps
/// its authority rather than guess.
#[test]
fn short_layer_abstains_and_keeps_authority() {
    assert!(text_layer_authoritative(Some("Scope")));
}
