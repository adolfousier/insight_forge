// handlers/pdf_reading_blocks/pdf_text_only_tests.rs
//
// The decision to send a page to the model without a vision reading, and the
// one pass that supplies the two signals it is made from. Ported from TrueLens
// `tests/services/pdf_text_only_tests.rs`.
//
// Three seams are reachable from a test and are all covered here:
// `PageGraphics::carries_only_text` (the rule), `read_pages` (text and
// graphics arriving joined on the page number), and `text_only_reading_block`
// (what a skipped page looks like to the model). The `if` that will consult
// them lives in the scraper's vision loop once the hybrid orchestration
// lands, and is not reachable from a test.
//
// Not ported: the test that pins TrueLens rendering a page on demand, since
// nothing here renders on demand.
//
// Every assertion here was confirmed to go RED when the rule it guards is
// removed from the module it guards.

use crate::handlers::pdf_reading_blocks::text_only_reading_block;
use crate::services::pdf::pdf_page_graphics::{
    PageGraphics, TEXT_ONLY_MAX_IMAGE_COVERAGE, TEXT_ONLY_MIN_CHARS, VISUAL_DENSE_COVERAGE_MIN,
    VISUAL_PATH_OPS_MIN,
};
use crate::services::pdf::pdf_page_reading::read_pages;
use crate::services::pdf::pdf_text_sandbox::{PageFit, fit_pages};
use lopdf::{Document, Object, Stream, dictionary};

/// Plenty of text by any reading of the floor.
const PLENTY: usize = TEXT_ONLY_MIN_CHARS * 10;

/// A page with nothing drawn on it at all.
fn blank() -> PageGraphics {
    PageGraphics::default()
}

// --- the rule --------------------------------------------------------------

/// The page the feature exists for: a specification page, all text, nothing
/// drawn. 116 of the 484 corpus pages look like this.
#[test]
fn a_page_of_text_with_nothing_drawn_on_it_is_text_only() {
    assert!(blank().carries_only_text(PLENTY));
}

/// The floor is a floor, not a preference. A page whose entire text layer is a
/// stamped header must not be mistaken for a page whose content is text - its
/// content is in the render, and the render is the only place it exists.
#[test]
fn a_page_whose_text_is_just_a_header_keeps_its_vision_call() {
    assert!(!blank().carries_only_text(TEXT_ONLY_MIN_CHARS - 1));
    assert!(blank().carries_only_text(TEXT_ONLY_MIN_CHARS));
}

/// The failure that costs a customer their drawing: a page that is text-dense
/// AND graphical. 292 of the 484 corpus pages are this shape, so a rule that
/// looked only at text length would drop the figure off 60% of the corpus.
#[test]
fn a_dense_figure_under_a_wall_of_text_keeps_its_vision_call() {
    let figure = PageGraphics {
        dense_image_coverage: VISUAL_DENSE_COVERAGE_MIN,
        image_coverage: VISUAL_DENSE_COVERAGE_MIN,
        ..PageGraphics::default()
    };
    assert!(!figure.carries_only_text(PLENTY));
}

/// The same failure on the documents that matter most. A CAD sheet has no
/// meaningful image on it at all - `Lift-Drawings.pdf` holds 269,588 path
/// operators against four image XObjects, and those four are one title-block
/// logo - so image area alone would call a drawing sheet text-only.
#[test]
fn a_vector_drawing_under_a_wall_of_text_keeps_its_vision_call() {
    let drawing = PageGraphics {
        path_ops: VISUAL_PATH_OPS_MIN,
        ..PageGraphics::default()
    };
    assert!(!drawing.carries_only_text(PLENTY));
}

/// The page that opened the gap, pinned so the gap cannot reopen silently.
///
/// BS_8298-3 page 14: 924 path operators, 1,543 characters of text, and a
/// real drawing - "Figure 1 - Water run-off and management", a throat profile
/// and a sill coping with hatching, callouts and millimetre dimensions. At
/// the old floor of 1,000 it was called text-only and the figure was lost out
/// of the document, while the pages that needed it were paid for. The floor
/// is 600 now; this test is the statement of why.
#[test]
fn the_drawing_page_that_used_to_be_skipped_keeps_its_vision_call() {
    let page = PageGraphics {
        path_ops: 924,
        ..PageGraphics::default()
    };
    assert!(page.is_visual());
    assert!(!page.carries_only_text(1543));
    let reason = page.vision_reason(1543).expect("a drawing needs vision");
    assert!(reason.contains("924 path ops"), "{reason}");
}

/// The term that guards the proxy. `dense_image_coverage` judges an image by
/// its compressed bytes per pixel and never decodes it, and a sparse
/// rasterised drawing sits on the wrong side of that. Once half the sheet is
/// image the proxy stops being worth trusting, whatever it says.
#[test]
fn a_page_buried_under_a_sparse_raster_keeps_its_vision_call() {
    let sparse_raster = PageGraphics {
        image_coverage: TEXT_ONLY_MAX_IMAGE_COVERAGE,
        dense_image_coverage: 0.0,
        ..PageGraphics::default()
    };
    assert!(!sparse_raster.carries_only_text(PLENTY));

    let letterhead = PageGraphics {
        image_coverage: TEXT_ONLY_MAX_IMAGE_COVERAGE - 0.01,
        dense_image_coverage: 0.0,
        ..PageGraphics::default()
    };
    assert!(letterhead.carries_only_text(PLENTY));
}

// --- one pass, two signals -------------------------------------------------

/// A two-page PDF: page 1 draws a quarter-page image over a line of text,
/// page 2 is text only.
fn two_page_pdf() -> Vec<u8> {
    let mut doc = Document::with_version("1.5");
    let pages_id = doc.new_object_id();

    let font_id = doc.add_object(dictionary! {
        "Type" => "Font",
        "Subtype" => "Type1",
        "BaseFont" => "Helvetica",
    });
    let image_id = doc.add_object(Stream::new(
        dictionary! {
            "Type" => "XObject",
            "Subtype" => "Image",
            "Width" => 100,
            "Height" => 100,
        },
        vec![0u8; 4_000],
    ));

    let with_image = doc.add_object(dictionary! {
        "Font" => dictionary! { "F1" => font_id },
        "XObject" => dictionary! { "Im1" => image_id },
    });
    let text_only = doc.add_object(dictionary! {
        "Font" => dictionary! { "F1" => font_id },
    });

    let page_one_content = doc.add_object(Stream::new(
        dictionary! {},
        b"BT /F1 10 Tf 1 0 0 1 50 700 Tm (Figure 1 - shaft section) Tj ET\n\
          q 306 0 0 396 0 0 cm /Im1 Do Q\n"
            .to_vec(),
    ));
    let page_two_content = doc.add_object(Stream::new(
        dictionary! {},
        b"BT /F1 10 Tf 1 0 0 1 50 700 Tm (Pit Depth 4475) Tj ET\n".to_vec(),
    ));

    let page_one = doc.add_object(dictionary! {
        "Type" => "Page",
        "Parent" => pages_id,
        "Contents" => page_one_content,
        "Resources" => with_image,
    });
    let page_two = doc.add_object(dictionary! {
        "Type" => "Page",
        "Parent" => pages_id,
        "Contents" => page_two_content,
        "Resources" => text_only,
    });

    doc.objects.insert(
        pages_id,
        Object::Dictionary(dictionary! {
            "Type" => "Pages",
            "Kids" => vec![Object::from(page_one), Object::from(page_two)],
            "Count" => 2,
            "MediaBox" => vec![0.into(), 0.into(), 612.into(), 792.into()],
        }),
    );
    let catalog_id = doc.add_object(dictionary! {
        "Type" => "Catalog",
        "Pages" => pages_id,
    });
    doc.trailer.set("Root", catalog_id);

    let mut buf = Vec::new();
    doc.save_to(&mut buf).expect("serialize test pdf");
    buf
}

/// The point of reading both in one pass: the graphics a page reports are the
/// graphics of the page whose text it reports. Measured separately, page 2's
/// emptiness could decide page 1, and nothing in the output would show it.
#[test]
fn a_page_reports_its_own_text_and_its_own_graphics() {
    let pages = read_pages(&two_page_pdf()).expect("fixture is a readable PDF");
    assert_eq!(pages.len(), 2);

    assert_eq!(pages[0].page_number, 1);
    assert!(pages[0].text.contains("shaft section"));
    assert_eq!(pages[0].graphics.image_draws, 1);
    assert!(
        pages[0].graphics.dense_image_coverage > 0.0,
        "the quarter-page photograph on page 1 was not measured"
    );

    assert_eq!(pages[1].page_number, 2);
    assert!(pages[1].text.contains("4475"));
    assert_eq!(pages[1].graphics.image_draws, 0);
}

/// And the decision those two signals exist for, taken end to end on a real
/// file rather than on a hand-built struct.
#[test]
fn the_figure_page_is_kept_and_the_text_page_is_skippable() {
    let pages = read_pages(&two_page_pdf()).expect("fixture is a readable PDF");
    assert!(
        !pages[0].graphics.carries_only_text(PLENTY),
        "a page drawing a quarter-page photograph is not text-only"
    );
    assert!(pages[1].graphics.carries_only_text(PLENTY));
}

/// Pairing with the rendered pages must not throw the graphics away: the fit
/// is the last thing standing between the measurement and the decision.
#[test]
fn pairing_keeps_the_graphics_it_was_given() {
    let pages = read_pages(&two_page_pdf()).expect("fixture is a readable PDF");
    match fit_pages(pages, 2) {
        PageFit::Usable(paired) => {
            assert_eq!(paired[0].graphics.image_draws, 1);
            assert_eq!(paired[1].graphics.image_draws, 0);
        }
        other => panic!("two extracted pages against two rendered pages: {other:?}"),
    }
}

// --- what a skipped page looks like ----------------------------------------

/// A page that arrives with one reading and no explanation is
/// indistinguishable from a page whose vision call failed, and the two want
/// opposite responses. The label has to say the page was measured.
#[test]
fn a_skipped_page_says_it_was_measured_rather_than_going_quiet() {
    let block = text_only_reading_block(7, "Pit Depth 4475");
    assert!(block.contains("Page 7"));
    assert!(
        block.contains("measured to carry no drawing"),
        "a skipped page must say why it has no visual reading: {block}"
    );
    assert!(block.contains("Pit Depth 4475"));
}

/// The page number is on the block because the blocks are concatenated into
/// one document-long string, where a page that names no number cannot be
/// cited back.
#[test]
fn every_skipped_page_names_its_own_number() {
    assert!(text_only_reading_block(1, "one").contains("Page 1"));
    assert!(text_only_reading_block(42, "forty two").contains("Page 42"));
}

/// The text layer of a page often starts and ends with the blank lines the
/// layout pass emitted for its margins. They are noise in a prompt and they
/// are noise in a diff.
#[test]
fn the_text_of_a_skipped_page_is_trimmed() {
    let block = text_only_reading_block(3, "\n\n  Pit Depth 4475  \n\n");
    assert!(block.ends_with("Pit Depth 4475"), "not trimmed: {block:?}");
}

// --- why a page goes to vision (#297) ----------------------------------------

/// A page that is text only has no reason to give, and the loop never asks.
#[test]
fn a_text_only_page_gives_no_reason_to_call_vision() {
    assert_eq!(blank().vision_reason(PLENTY), None);
}

/// A CAD sheet is vector ink. The reason names the operator count, which is
/// what separates it from a page of table rules.
#[test]
fn a_drawing_is_sent_for_its_path_ops() {
    let sheet = PageGraphics {
        path_ops: VISUAL_PATH_OPS_MIN,
        ..PageGraphics::default()
    };
    let reason = sheet.vision_reason(PLENTY).expect("a drawing needs vision");
    assert!(
        reason.contains(&VISUAL_PATH_OPS_MIN.to_string()),
        "{reason}"
    );
    assert!(reason.contains("path ops"), "{reason}");
}

/// A photograph under a wall of text: the reason is the dense image, measured.
#[test]
fn a_figure_is_sent_for_its_dense_image() {
    let page = PageGraphics {
        dense_image_coverage: 0.25,
        image_coverage: 0.25,
        ..PageGraphics::default()
    };
    let reason = page.vision_reason(PLENTY).expect("a figure needs vision");
    assert!(reason.contains("dense image covers 25.0%"), "{reason}");
}

/// A full-page scan whose ink reads as sparse is still kept, and the reason
/// has to say it was the area, not the density, or the log reads as a
/// contradiction of the detector.
#[test]
fn a_mostly_image_page_is_sent_for_its_image_area() {
    let page = PageGraphics {
        image_coverage: TEXT_ONLY_MAX_IMAGE_COVERAGE,
        ..PageGraphics::default()
    };
    let reason = page.vision_reason(PLENTY).expect("a scan needs vision");
    assert!(reason.contains("images cover 50.0%"), "{reason}");
}

/// Nothing drawn and almost no text: the content is in the render, so the
/// page is sent, and the reason is the short text layer.
#[test]
fn a_page_with_too_little_text_is_sent_for_it() {
    let reason = blank()
        .vision_reason(TEXT_ONLY_MIN_CHARS - 1)
        .expect("a near-empty text layer needs vision");
    assert!(
        reason.contains(&format!("only {} chars", TEXT_ONLY_MIN_CHARS - 1)),
        "{reason}"
    );
}

/// The reason and the rule must never disagree: a page skipped by
/// `carries_only_text` has no reason, and every page it keeps has one.
#[test]
fn a_reason_exists_exactly_when_the_page_is_not_text_only() {
    let pages = [
        blank(),
        PageGraphics {
            path_ops: VISUAL_PATH_OPS_MIN - 1,
            ..PageGraphics::default()
        },
        PageGraphics {
            path_ops: VISUAL_PATH_OPS_MIN,
            ..PageGraphics::default()
        },
        PageGraphics {
            dense_image_coverage: VISUAL_DENSE_COVERAGE_MIN,
            ..PageGraphics::default()
        },
        PageGraphics {
            image_coverage: TEXT_ONLY_MAX_IMAGE_COVERAGE,
            ..PageGraphics::default()
        },
    ];
    for page in pages {
        for text_len in [0, TEXT_ONLY_MIN_CHARS - 1, TEXT_ONLY_MIN_CHARS, PLENTY] {
            assert_eq!(
                page.vision_reason(text_len).is_some(),
                !page.carries_only_text(text_len),
                "{page:?} at {text_len} chars"
            );
        }
    }
}
