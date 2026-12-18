// handlers/pdf_reading_blocks/text_authority_tests.rs
//
// Which of a hybrid page's two readings wins on characters. Every page sent to
// vision is read whole with the configured full-transcription prompt, so the
// text layer no longer chooses the prompt: it only chooses authority.
//
// Every assertion here was confirmed to go RED when the rule it guards is
// removed from the module it guards.

use crate::handlers::pdf_reading_blocks::text_layer_authoritative;
use crate::services::pdf::pdf_page_graphics::{PageGraphics, text_is_readable};

/// Common English prose, long enough (>= 60 tokens) for readability to judge.
const READABLE: &str = "the scope of this standard is to define the requirements for the design and execution of concrete structures it covers the materials used the loads applied and the methods of analysis required to ensure safety and serviceability throughout the intended working life of the structure the rules given here apply to buildings and other works of civil engineering and are intended to be used with the relevant national provisions for each member state";

/// A born-digital page: real typesetting, no raster sheet behind it.
fn born_digital() -> PageGraphics {
    PageGraphics::default()
}

/// The en_ scan shape: 83% of the sheet is image draws, density too low to
/// register, and no vector drawing. This is what the corpus logs as
/// "images cover 83.0% of the page".
fn scan() -> PageGraphics {
    PageGraphics {
        image_draws: 1,
        image_coverage: 0.83,
        dense_image_coverage: 0.015,
        ..PageGraphics::default()
    }
}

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
    assert!(text_layer_authoritative(Some(READABLE), born_digital()));
}

/// The #4 regression: a garbled layer is dropped, so vision is the page's
/// reading rather than the garble the font emitted.
#[test]
fn unreadable_layer_is_dropped() {
    let garble = caesar(READABLE, 3);
    assert!(!text_is_readable(&garble), "fixture is not garble");
    assert!(!text_layer_authoritative(Some(&garble), born_digital()));
}

/// The #8 regression, and the reason this term exists: a scan's baked layer
/// scores READABLE, so readability alone hands the mangled symbols the last
/// word. The sheet being raster is what takes authority away from it.
#[test]
fn scan_page_hands_authority_to_vision() {
    assert!(scan().is_scan(), "fixture is not a scan");
    assert!(
        text_is_readable(READABLE),
        "the layer a scan carries still scores readable"
    );
    assert!(!text_layer_authoritative(Some(READABLE), scan()));
}

/// A scan with no text layer at all still leaves vision as the only reading.
#[test]
fn scan_page_without_a_layer_leaves_vision_alone() {
    assert!(!text_layer_authoritative(None, scan()));
}

/// Half the sheet is the floor, not a suggestion: a page with a letterhead and
/// a small photograph keeps its born-digital authority.
#[test]
fn sparse_image_page_keeps_layer_authority() {
    let graphics = PageGraphics {
        image_draws: 2,
        image_coverage: 0.20,
        ..PageGraphics::default()
    };
    assert!(!graphics.is_scan());
    assert!(text_layer_authoritative(Some(READABLE), graphics));
}

/// A vector drawing is not a scan however much of the sheet it inks: the text
/// labelling it is still the publisher's own, so it keeps authority.
#[test]
fn vector_drawing_keeps_layer_authority() {
    let graphics = PageGraphics {
        path_ops: 269_588,
        image_coverage: 0.90,
        ..PageGraphics::default()
    };
    assert!(!graphics.is_scan());
    assert!(text_layer_authoritative(Some(READABLE), graphics));
}

/// No layer, or an empty one, leaves vision as the page's only reading.
#[test]
fn no_layer_or_empty_leaves_vision_alone() {
    assert!(!text_layer_authoritative(None, born_digital()));
    assert!(!text_layer_authoritative(Some(""), born_digital()));
    assert!(!text_layer_authoritative(Some("   "), born_digital()));
}

/// Below the token floor readability abstains, so a short stamped header keeps
/// its authority rather than guess.
#[test]
fn short_layer_abstains_and_keeps_authority() {
    assert!(text_layer_authoritative(Some("Scope"), born_digital()));
}

/// The 261-page regression. A born-digital layer carrying private-use glyphs
/// scores readable: the glyphs are not alphabetic, so the word score treats
/// them as separators and never counts them. BS 8500-1:2015 page 66 is the
/// shape, six glyphs the font could not map (U+EA01 to U+EA04) on a page that
/// draws nothing, scoring 362 tokens at 0.945. Any private-use codepoint must
/// take authority away: vision reads the sheet, not a layer with holes in it.
#[test]
fn private_use_glyphs_take_authority_from_a_born_digital_layer() {
    let tofu = format!("{READABLE} \u{f0b7}");
    assert!(text_is_readable(READABLE), "fixture is not readable");
    assert!(
        !text_is_readable(&tofu),
        "the private-use glyph was trusted"
    );
    assert!(!text_layer_authoritative(Some(&tofu), born_digital()));

    // The corpus's own codepoint, on the same born-digital page.
    let measured = format!("{READABLE} \u{ea03}");
    assert!(!text_layer_authoritative(Some(&measured), born_digital()));
}
