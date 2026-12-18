// Real-code tests for the layout rules in `pdf_text_extract`. Each property
// has a test that was confirmed to go RED when that property is removed from
// the module, because a layout test that passes against a broken layout engine
// is worse than no test.
//
// Geometry in the unit-level tests is taken from the real corpus
// (~/Downloads/reg-libraries), not invented: the overlapping-column numbers
// are the actual glyph positions from the register page of
// Windows-Doors-And-AOV-Technical-Submission.pdf.

use super::{Glyph, extract_page_text, layout_lines, sanitize_text_layer};
use crate::services::pdf::pdf_text_structure::{document_body_font_size, markdown_with_body};
use lopdf::{Document, Object, Stream, dictionary};

/// Render one test page against its own document-wide body size.
fn layout(glyphs: Vec<Glyph>) -> String {
    let lines = layout_lines(glyphs);
    let body = document_body_font_size(std::slice::from_ref(&lines));
    markdown_with_body(&lines, body)
}

/// Build one show-text run: `text` laid out from `along` at a fixed advance.
fn run(
    run_id: usize,
    text: &str,
    along: f64,
    cross: f64,
    font_size: f64,
    advance: f64,
) -> Vec<Glyph> {
    text.chars()
        .enumerate()
        .map(|(index, character)| Glyph {
            run: run_id,
            along: along + index as f64 * advance,
            cross,
            advance,
            font_size,
            rotation_bucket: 0,
            text: character.to_string(),
        })
        .collect()
}

/// Same, but on a different baseline direction.
fn rotated_run(
    run_id: usize,
    text: &str,
    along: f64,
    cross: f64,
    font_size: f64,
    advance: f64,
    rotation_bucket: i64,
) -> Vec<Glyph> {
    run(run_id, text, along, cross, font_size, advance)
        .into_iter()
        .map(|glyph| Glyph {
            rotation_bucket,
            ..glyph
        })
        .collect()
}

// --- property 2: font-size-compatible line grouping ------------------------

#[test]
fn a_large_watermark_does_not_interleave_with_body_text() {
    // A 40pt stamp sitting on almost the same baseline as 9pt body text. Both
    // start at the same place, so nothing but the font-size test separates
    // them. Without it the output is "IaNndF teOchRnicMalA suTbImOissNion".
    let mut glyphs = run(1, "And technical submission", 50.0, 400.0, 9.0, 5.0);
    glyphs.extend(run(2, "INFORMATION", 50.0, 400.6, 40.0, 22.0));

    let text = layout(glyphs);
    let lines: Vec<&str> = text.lines().collect();

    assert_eq!(
        lines,
        vec!["And technical submission", "", "## INFORMATION"],
        "a large-font watermark must get its own line, not share the body baseline"
    );
}

#[test]
fn a_heading_keeps_its_inline_superscript() {
    // The size test must not be so tight that ordinary typography splits. 9pt
    // body and a 7pt marker on the same baseline stay on one line.
    let mut glyphs = run(1, "Class A", 50.0, 400.0, 9.0, 5.0);
    glyphs.extend(run(2, "2", 85.0, 400.0, 7.0, 4.0));

    let text = layout(glyphs);

    assert_eq!(text.lines().count(), 1, "split onto two lines: {text:?}");
    assert_eq!(text, "Class A2");
}

// --- property 3: forward-flowing runs weld into a segment ------------------

#[test]
fn overlapping_columns_keep_their_reading_order() {
    // Real geometry from the register page of
    // Windows-Doors-And-AOV-Technical-Submission.pdf: kerning splits both
    // headers across two show-text runs, and "Organisation" starts 3pt to the
    // LEFT of where "Revision" ends. Sorting glyphs by position yields
    // "RevisioOnrganisation"; sorting runs yields "Revisio O n rganisation".
    let mut glyphs = run(1, "Revisio", 387.480, 171.960, 7.44, 7.446);
    glyphs.extend(run(2, "n", 439.661, 171.960, 7.44, 7.44));
    glyphs.extend(run(3, "O", 436.800, 171.960, 7.44, 7.44));
    glyphs.extend(run(4, "rganisation", 444.240, 171.960, 7.44, 7.44));

    assert_eq!(layout(glyphs), "Revision Organisation");
}

#[test]
fn a_column_drawn_out_of_order_is_still_read_left_to_right() {
    // Cell content emitted right-to-left must come back in position order.
    let mut glyphs = run(1, "Century Facades", 300.0, 200.0, 8.0, 5.0);
    glyphs.extend(run(2, "GW2", 50.0, 200.0, 8.0, 5.0));

    assert_eq!(layout(glyphs), "GW2 Century Facades");
}

// --- property 4: gap-based spacing -----------------------------------------

#[test]
fn separate_callouts_on_one_baseline_do_not_fuse_into_one_number() {
    // The defect this module exists to prevent: a column of dimension callouts
    // arriving as one token the model then has to re-split.
    let mut glyphs = run(1, "4475", 100.0, 500.0, 8.0, 4.5);
    glyphs.extend(run(2, "3075", 400.0, 500.0, 8.0, 4.5));
    glyphs.extend(run(3, "5845", 700.0, 500.0, 8.0, 4.5));

    let text = layout(glyphs);

    assert_eq!(text, "4475 3075 5845");
    assert!(
        !text.contains("44753075"),
        "callouts fused into one token: {text}"
    );
}

#[test]
fn a_kerning_split_inside_one_word_does_not_become_a_space() {
    // Two runs that continue exactly where the previous stopped are one word.
    let mut glyphs = run(1, "Revisio", 387.480, 171.960, 7.44, 7.446);
    glyphs.extend(run(2, "n", 439.602, 171.960, 7.44, 7.44));

    assert_eq!(layout(glyphs), "Revision");
}

// --- property 5: vertical paragraph gaps -----------------------------------

#[test]
fn ordinary_and_double_line_spacing_stay_within_one_paragraph() {
    for second_cross in [114.0, 120.0] {
        let mut glyphs = run(1, "first wrapped line", 50.0, 100.0, 10.0, 5.0);
        glyphs.extend(run(2, "second wrapped line", 50.0, second_cross, 10.0, 5.0));

        assert_eq!(layout(glyphs), "first wrapped line\nsecond wrapped line");
    }
}

#[test]
fn a_visible_vertical_gap_preserves_the_paragraph_boundary() {
    let mut glyphs = run(1, "first paragraph", 50.0, 100.0, 10.0, 5.0);
    glyphs.extend(run(2, "second paragraph", 50.0, 128.0, 10.0, 5.0));

    assert_eq!(layout(glyphs), "first paragraph\n\nsecond paragraph");
}

// --- rotation bucketing ----------------------------------------------------

#[test]
fn rotated_title_block_text_does_not_interleave_with_body_text() {
    // Same cross coordinate in each baseline's own frame. Only the rotation
    // bucket keeps them apart.
    let mut glyphs = run(1, "Keyplan", 50.0, 300.0, 8.0, 5.0);
    glyphs.extend(rotated_run(2, "Section A-A", 50.0, 300.0, 8.0, 5.0, 6));

    let text = layout(glyphs);
    let lines: Vec<&str> = text.lines().collect();

    assert_eq!(lines, vec!["Section A-A", "Keyplan"]);
}

#[test]
fn layout_of_nothing_is_empty() {
    assert_eq!(layout(Vec::new()), "");
}

// --- end to end, through a real PDF ----------------------------------------

/// A one-page PDF with horizontal body text and a 90-degree rotated callout,
/// both drawn with Helvetica so `pdf_extract` has real glyph metrics.
///
/// The rotated callout is deliberately drawn as TWO show-text operations on
/// one baseline. A single operation would prove nothing: run grouping alone
/// keeps its glyphs together whatever the projection does. Two runs only land
/// on the same line if their cross-axis coordinate is measured along that
/// rotated baseline rather than down the page.
fn make_pdf_with_rotated_text() -> Vec<u8> {
    let content = b"BT /F1 10 Tf 1 0 0 1 50 700 Tm (Pit Depth 4475) Tj ET\n\
                    BT /F1 10 Tf 0 1 -1 0 300 600 Tm (headroom ) Tj (5845) Tj ET\n"
        .to_vec();
    make_pdf(vec![Some(content), None])
}

/// Build a PDF whose pages carry the given content streams (`None` = a page
/// with no text at all).
fn make_pdf(pages_content: Vec<Option<Vec<u8>>>) -> Vec<u8> {
    let mut doc = Document::with_version("1.5");
    let pages_id = doc.new_object_id();

    let font_id = doc.add_object(dictionary! {
        "Type" => "Font",
        "Subtype" => "Type1",
        "BaseFont" => "Helvetica",
    });
    let resources_id = doc.add_object(dictionary! {
        "Font" => dictionary! { "F1" => font_id },
    });

    let count = pages_content.len() as i64;
    let kids: Vec<Object> = pages_content
        .into_iter()
        .map(|content| {
            let content_id =
                doc.add_object(Stream::new(dictionary! {}, content.unwrap_or_default()));
            let page_id = doc.add_object(dictionary! {
                "Type" => "Page",
                "Parent" => pages_id,
                "Contents" => content_id,
                "Resources" => resources_id,
            });
            page_id.into()
        })
        .collect();

    doc.objects.insert(
        pages_id,
        Object::Dictionary(dictionary! {
            "Type" => "Pages",
            "Kids" => kids,
            "Count" => count,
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

#[test]
fn a_rotated_callout_survives_the_whole_pipeline_as_one_token() {
    let pages = extract_page_text(&make_pdf_with_rotated_text()).expect("extract");

    let page_one = &pages[0].text;
    assert!(
        page_one.contains("Pit Depth 4475"),
        "horizontal text lost: {page_one:?}"
    );
    assert!(
        page_one.contains("headroom 5845"),
        "rotated text was not laid out on its own baseline: {page_one:?}"
    );
    assert_eq!(
        page_one.lines().count(),
        2,
        "the two rotated runs should share one line: {page_one:?}"
    );
}

#[test]
fn every_page_is_returned_so_numbering_stays_aligned_with_the_raster_path() {
    // The raster path writes page-{n}.png for every page. A caller can only
    // pair the two representations if a text-free page still appears here.
    let pages = extract_page_text(&make_pdf_with_rotated_text()).expect("extract");

    assert_eq!(pages.len(), 2);
    assert_eq!(pages[0].page_number, 1);
    assert_eq!(pages[1].page_number, 2);
    assert_eq!(pages[1].text, "");
}

#[test]
fn unparseable_bytes_are_an_error_not_a_panic() {
    assert!(extract_page_text(b"not a pdf at all").is_err());
    assert!(extract_page_text(&[]).is_err());
    assert!(extract_page_text(b"%PDF-1.5\ntruncated").is_err());
}

/// Two real PDF paragraphs. The second and fourth lines sit 14pt below their
/// predecessors; the third line sits 28pt below the second, leaving the same
/// visible blank line as the failing live fixture.
fn make_pdf_with_access_distance(distance: &str) -> Vec<u8> {
    let content = format!(
        "BT /F1 10 Tf 1 0 0 1 50 700 Tm \
         (The primary frame must achieve sixty minutes fire resistance. The) Tj ET\n\
         BT /F1 10 Tf 1 0 0 1 50 686 Tm \
         (columns must be protected on every exposed face.) Tj ET\n\
         BT /F1 10 Tf 1 0 0 1 50 658 Tm \
         (Vehicle access must be within {distance} metres of the entrance. The) Tj ET\n\
         BT /F1 10 Tf 1 0 0 1 50 644 Tm \
         (gate must remain unobstructed.) Tj ET\n"
    )
    .into_bytes();
    make_pdf(vec![Some(content)])
}

#[test]
fn extracted_text_keeps_the_paragraph_boundary_the_document_encoded() {
    let pages = extract_page_text(&make_pdf_with_access_distance("eighteen")).expect("pdf");

    let text = &pages[0].text;
    assert!(
        text.contains("face.\n\nVehicle access"),
        "the real extractor discarded the paragraph gap: {text:?}"
    );
}

/// Issue #6: pdf_extract renders an unmapped glyph's `0` encoding sentinel as
/// a literal U+0000, which arrives in the glyph text and rides render_line
/// into the page. The fixture reproduces the leak (raw layout carries the
/// NUL); the boundary guard the production path applies clears it.
#[test]
fn nul_in_extracted_text_is_stripped_at_the_boundary() {
    let glyphs = run(0, "Fore\0word", 0.0, 0.0, 10.0, 6.0);
    let raw = layout(glyphs);
    assert!(
        raw.contains('\0'),
        "fixture must reproduce the NUL leak: {raw:?}"
    );
    let cleaned = sanitize_text_layer(raw);
    assert!(
        !cleaned.contains('\0'),
        "the boundary guard left a NUL: {cleaned:?}"
    );
    assert!(
        cleaned.contains("Foreword"),
        "the reading around the NUL must survive: {cleaned:?}"
    );
}

/// The guard's policy: tab and newline are the only controls kept; NUL and
/// every other C0, DEL and C1 control is removed.
#[test]
fn sanitize_keeps_tab_and_newline_and_drops_other_controls() {
    let input = "a\0b\tc\nd\x0be\x0cf\x1bg\x7fh".to_string();
    assert_eq!(sanitize_text_layer(input), "ab\tc\ndefgh");
}

/// Legitimate text, including non-ASCII symbols and the tab/newline the
/// markdown layout uses, is untouched. The guard must not eat Greek or any
/// other real character (the en_ OCR loss in #8 is a font problem, not this).
#[test]
fn sanitize_leaves_clean_text_untouched() {
    let input = "BS EN 1991-1-7\tActions\nγ = 1.35".to_string();
    assert_eq!(sanitize_text_layer(input.clone()), input);
}

/// The exact 55-character punctuation tail measured on page 1 of
/// BSI_PD_6705-3.md: 25 backticks, 23 commas, 7 hyphens, no alphabetic
/// character. The licensee, user and date that precede it in the real file are
/// private and are not reproduced here.
const LICENCE_TAIL: &str = "--`,,`,,```````,```,,``,,``,``,`-``,,`,,,,-``,,`,,,,---";

/// The generic half of the licence sentence, carrying no licensee.
const LICENCE_SENTENCE: &str =
    "No reproduction or networking permitted without license from Accuris";

/// The tail rides the end of the licence sentence into the delivered markdown.
/// No readability term can see it, because it holds no alphabetic character,
/// so the boundary guard is the only place it can be removed.
#[test]
fn licence_punctuation_tail_is_stripped_at_the_boundary() {
    let raw = format!("{LICENCE_SENTENCE} {LICENCE_TAIL}\n");
    assert_eq!(sanitize_text_layer(raw), format!("{LICENCE_SENTENCE}\n"));
}

/// A tail that ends the page with no newline after it is still stripped. The
/// run is flushed at end of text, not only when a later character closes it.
#[test]
fn licence_punctuation_tail_at_end_of_text_is_stripped() {
    let raw = format!("{LICENCE_SENTENCE} {LICENCE_TAIL}");
    assert_eq!(sanitize_text_layer(raw), LICENCE_SENTENCE);
}

/// Text on both sides of the tail survives, and the space that separated the
/// tail from the sentence is trimmed so the line does not end in whitespace.
#[test]
fn tail_strip_keeps_the_prose_on_both_sides() {
    let raw = format!("before {LICENCE_TAIL} after\n");
    assert_eq!(sanitize_text_layer(raw), "before after\n");
}

/// Markdown's own punctuation is not a tail. A table rule, a setext underline,
/// a horizontal rule, a long code fence, a figure-caption leader line and a
/// comma run are all six or more characters from the same set, and all are
/// single-class. The corpus holds 4,630 pure-hyphen runs; stripping on length
/// alone would delete every one of them.
#[test]
fn markdown_rules_and_code_fences_survive_the_tail_strip() {
    let input = [
        "| Clause | Value |",
        "|--------|-------|",
        "| 3.2 | 1.35 |",
        "Heading",
        "------",
        "---",
        "``````",
        "code inside a long fence",
        "``````",
        "**(a) Unreinforced -------------------- (b) Reinforced**",
        ",,,,,,,",
    ]
    .join("\n");
    assert_eq!(sanitize_text_layer(input.clone()), input);
}

/// A run mixing only two of the three classes is not the licence tail. The 36
/// such runs in the corpus are figure hatching inside lines a broken font map
/// already garbled, a different defect, and this guard leaves them alone. The
/// hatching below is the real BS_EN_1990-2002 line; the inline code around it
/// forces the scan to run instead of taking the no-backtick path.
#[test]
fn two_class_punctuation_runs_are_left_alone() {
    let input = "see `Figure 3` ,-----,---,-----,-----c ----,-----,-------,".to_string();
    assert_eq!(sanitize_text_layer(input.clone()), input);
}

/// Five characters is under the floor. This run mixes all three classes but is
/// shorter than any measured tail, so it stays.
#[test]
fn a_mixed_run_under_the_length_floor_is_kept() {
    let input = "a --`,` b".to_string();
    assert_eq!(sanitize_text_layer(input.clone()), input);
}

// --- the InDesign production slug ------------------------------------------

/// The exact slug on page 1 of BSI_PD_6705-3 in `part-a-hybrid-1218`, double
/// spaces included. Printing-house metadata, not the standard's text.
const PRODUCTION_SLUG: &str =
    "WB9423_BSI_StandardColCov_noK_AW:BSI FRONT COVERS  5/9/08  12:55  Page 1";

#[test]
fn the_production_slug_never_reaches_the_delivered_document() {
    let raw = format!("{PRODUCTION_SLUG}\nBSI British Standards\n");
    assert_eq!(sanitize_text_layer(raw), "BSI British Standards\n");
}

/// Only the slug line goes. The prose on either side keeps its own lines.
#[test]
fn the_prose_around_a_slug_survives_it() {
    let raw = format!("prose one\n{PRODUCTION_SLUG}\nprose two\n");
    assert_eq!(sanitize_text_layer(raw), "prose one\nprose two\n");
}

/// A real cross-reference can carry an underscore, a colon and a page number.
/// Without the timestamp it is content, and it stays.
#[test]
fn a_reference_that_looks_like_a_slug_is_kept() {
    let input = "BSI_EN_1993:Annex Page 12\n".to_string();
    assert_eq!(sanitize_text_layer(input.clone()), input);
}

/// The timestamp is the term that separates a slug from a reference. Take it
/// away and the same job token is no longer a slug.
#[test]
fn a_job_line_with_no_timestamp_is_not_a_slug() {
    let input = "WB9423_BSI_StandardColCov_noK_AW:BSI FRONT COVERS Page 1\n".to_string();
    assert_eq!(sanitize_text_layer(input.clone()), input);
}

/// `Page one` is prose, not the sheet number the slug prints.
#[test]
fn a_slug_page_number_must_be_digits() {
    let input = PRODUCTION_SLUG.replace("Page 1", "Page one");
    assert_eq!(sanitize_text_layer(input.clone()), input);
}
