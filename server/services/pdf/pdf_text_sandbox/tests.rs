// services/pdf/pdf_text_sandbox/tests.rs - the door every child's output crosses.
//
// Pinned here rather than in a child entry point because the children are
// `-> !` process exits: the decodable half of the boundary is
// `decode_child_pages`, and it is the half that was missing. The primary child
// sanitizes inside `extract_page_text`; the pdftotext fallback copied poppler's
// stdout straight into the page text, so a file the primary child died on
// shipped whatever controls poppler emitted.
//
// The receipt is BS_EN_13670-2009.pdf. `pdftotext BS_EN_13670-2009.pdf -`
// emits 112 U+0003 (ETX) in the contents dot leaders and one U+F020; the
// delivered markdown carried exactly those 112 ETX. The fixtures below use
// that shape, not an invented one.

use super::{SandboxOutput, decode_child_pages};
use crate::services::pdf::pdf_page_graphics::{PageGraphics, PageLayout};
use crate::services::pdf::pdf_page_reading::PageReading;

/// One page as a child reports it, with default graphics: these tests are
/// about the text crossing the door, not about what the page draws.
fn page(page_number: u32, text: &str) -> PageReading {
    PageReading {
        page_number,
        text: text.to_string(),
        graphics: PageGraphics::default(),
        layout: PageLayout::default(),
        rotation: 0,
    }
}

/// The agreed wire format, encoded the way `emit_pages_or_die` writes it.
fn child_stdout(pages: Vec<PageReading>) -> Vec<u8> {
    serde_json::to_vec(&SandboxOutput { pages }).expect("encode the agreed child output")
}

/// The proven leak: poppler's ETX in a contents dot leader must not reach the
/// reading. Before the guard sat at this door the fallback path delivered it.
#[test]
fn poppler_dot_leader_etx_does_not_cross_the_child_door() {
    let leader = "Foreword .......................................................5\u{3}";
    let stdout = child_stdout(vec![page(4, leader)]);

    let pages = decode_child_pages(&stdout).expect("agreed child output");

    assert_eq!(pages.len(), 1);
    assert!(
        !pages[0].text.contains('\u{3}'),
        "ETX survived the door: {:?}",
        pages[0].text
    );
    assert_eq!(
        pages[0].text,
        "Foreword .......................................................5"
    );
}

/// The guard's policy at the door: tab and newline are the only controls kept.
/// NUL, every other C0, DEL and the C1 range go.
#[test]
fn every_control_but_tab_and_newline_is_removed_at_the_door() {
    let dirty = "a\0b\u{3}c\td\ne\u{b}f\u{1b}g\u{7f}h\u{85}i";
    let stdout = child_stdout(vec![page(1, dirty)]);

    let pages = decode_child_pages(&stdout).expect("agreed child output");

    assert_eq!(pages[0].text, "abc\td\nefghi");
}

/// Private-use glyphs are deliberately NOT stripped here. They are the
/// evidence the readability gate needs to route the page to vision; removing
/// them would hide the broken font map and ship a page with its symbols
/// silently missing. U+F020 is the one BS_EN_13670-2009.pdf actually emits.
#[test]
fn private_use_glyphs_cross_the_door_so_the_gate_can_see_them() {
    let stdout = child_stdout(vec![page(39, "gamma \u{f020} = 1.35")]);

    let pages = decode_child_pages(&stdout).expect("agreed child output");

    assert_eq!(pages[0].text, "gamma \u{f020} = 1.35");
}

/// Legitimate text, including the Greek and the tab/newline the markdown layout
/// uses, is untouched, and every page in the payload is cleaned, not just the
/// first.
#[test]
fn clean_pages_are_unchanged_and_every_page_is_guarded() {
    let clean = "BS EN 1991-1-7\tActions\n\u{3b3} = 1.35";
    let stdout = child_stdout(vec![page(1, clean), page(2, "Scope\u{3}"), page(3, clean)]);

    let pages = decode_child_pages(&stdout).expect("agreed child output");

    assert_eq!(pages[0].text, clean);
    assert_eq!(pages[1].text, "Scope");
    assert_eq!(pages[2].text, clean);
    assert_eq!(
        pages.iter().map(|p| p.page_number).collect::<Vec<_>>(),
        vec![1, 2, 3],
        "page order and numbering must survive the door"
    );
}

/// The door still refuses anything that is not the agreed JSON. Sanitizing
/// must not turn a decode failure into an empty reading: the caller falls back
/// to vision on `Unavailable`, and a silently empty layer would instead look
/// like a scanned document.
#[test]
fn output_that_is_not_the_agreed_json_is_still_an_error() {
    assert!(decode_child_pages(b"not json at all").is_err());
    assert!(decode_child_pages(b"{\"pages\": \"not an array\"}").is_err());
}
