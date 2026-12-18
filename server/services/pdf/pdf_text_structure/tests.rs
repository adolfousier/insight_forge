// Real-code tests for the structure rules in `pdf_text_structure`.
//
// Geometry here is the shape a text layer actually produces, not invented
// column positions: a table cell starts where the previous cell's text ends
// plus a column gap, and the same x starts every row. Each rule has a test
// that goes RED when the rule is removed, because a structure test that passes
// against a module that emits plain text is worse than no test.

use super::{Cell, LaidOutLine, body_font_size, document_body_font_size, markdown_with_body};

/// One laid-out line whose cells are given as `(start, end, text)`.
fn line(text: &str, font_size: f64, cells: &[(f64, f64, &str)]) -> LaidOutLine {
    LaidOutLine {
        text: text.to_string(),
        font_size,
        cross: 0.0,
        blank_before: false,
        cells: cells
            .iter()
            .map(|(start, end, text)| Cell {
                start: *start,
                end: *end,
                text: text.to_string(),
            })
            .collect(),
    }
}

/// One laid-out line on a measured baseline, for the column re-read.
fn line_at(text: &str, font_size: f64, cross: f64, cells: &[(f64, f64, &str)]) -> LaidOutLine {
    LaidOutLine {
        cross,
        ..line(text, font_size, cells)
    }
}

/// A line of prose: one cell covering the whole line.
fn prose(text: &str, font_size: f64) -> LaidOutLine {
    let width = text.chars().count() as f64 * 4.0;
    line(text, font_size, &[(50.0, 50.0 + width, text)])
}

/// The alphanumeric characters of `text`, in order.
fn letters(text: &str) -> String {
    text.chars().filter(|c| c.is_alphanumeric()).collect()
}

/// Render one test page using its own body size, as the old layout tests do.
fn markdown(lines: &[LaidOutLine]) -> String {
    markdown_with_body(lines, body_font_size(lines))
}

// --- tables ----------------------------------------------------------------

#[test]
fn a_table_of_aligned_cells_becomes_a_markdown_table() {
    // Three rows, two columns, the second column starting at the same x in
    // every row. This is the shape of the "Source of movement / Type of
    // structure" table on page 20 of BS_8298-2.
    let lines = vec![
        line(
            "Source of movement Type of structure",
            8.0,
            &[
                (50.0, 145.0, "Source of movement"),
                (200.0, 290.0, "Type of structure"),
            ],
        ),
        line(
            "Deflection Concrete",
            8.0,
            &[(50.0, 105.0, "Deflection"), (200.0, 245.0, "Concrete")],
        ),
        line(
            "Wind load Steel",
            8.0,
            &[(50.0, 90.0, "Wind load"), (200.0, 230.0, "Steel")],
        ),
    ];

    assert_eq!(
        markdown(&lines),
        "| Source of movement | Type of structure |\n\
         | --- | --- |\n\
         | Deflection | Concrete |\n\
         | Wind load | Steel |"
    );
}

#[test]
fn unicode_cells_and_a_single_cell_continuation_stay_in_one_table() {
    // Measured glyph geometry from Table 3 on page 20 of BS_8298-2. The check
    // mark is the private-use character produced by the PDF's symbol font.
    let check = "\u{f0fc}";
    let lines = vec![
        line(
            "Source of movement Type of structure",
            9.0,
            &[
                (122.74, 206.65, "Source of movement"),
                (255.55, 326.65, "Type of structure"),
            ],
        ),
        line(
            " Steel framed Concrete Concrete and Fired clay",
            9.0,
            &[
                (122.74, 124.72, " "),
                (255.55, 357.33, "Steel framed Concrete "),
                (388.23, 444.42, "Concrete and "),
                (476.66, 518.88, "Fired clay "),
            ],
        ),
        line("masonry", 9.0, &[(388.23, 424.67, "masonry")]),
        line(
            "Elastic deformation \u{f0fc} \u{f0fc} \u{f0fc} \u{f0fc}",
            9.0,
            &[
                (122.74, 197.84, "Elastic deformation"),
                (255.55, 262.62, check),
                (318.74, 325.81, check),
                (388.23, 395.30, check),
                (476.66, 483.73, check),
            ],
        ),
        line(
            "Thermal movement \u{f0fc} \u{f0fc} \u{f0fc} \u{f0fc}",
            9.0,
            &[
                (122.74, 198.28, "Thermal movement"),
                (255.55, 262.62, check),
                (318.74, 325.81, check),
                (388.23, 395.30, check),
                (476.66, 483.73, check),
            ],
        ),
    ];

    assert_eq!(
        markdown(&lines),
        "| Source of movement | Type of structure |  |  |  |\n\
         | --- | --- | --- | --- | --- |\n\
         |  | Steel framed Concrete |  | Concrete and | Fired clay |\n\
         |  |  |  | masonry |  |\n\
         | Elastic deformation | \u{f0fc} | \u{f0fc} | \u{f0fc} | \u{f0fc} |\n\
         | Thermal movement | \u{f0fc} | \u{f0fc} | \u{f0fc} | \u{f0fc} |"
    );
}

#[test]
fn a_paragraph_with_one_wide_word_gap_is_not_a_table() {
    // Two lines, two cells each, but the second cell starts at a different x
    // on each line, so no column repeats. This is a paragraph whose lines
    // happen to contain a stretched space, and reading it as a table would put
    // a `|` between two words of one sentence.
    let lines = vec![
        line(
            "The wall must achieve sixty minutes fire resistance",
            8.0,
            &[
                (50.0, 240.0, "The wall must achieve"),
                (330.0, 420.0, "sixty minutes fire resistance"),
            ],
        ),
        line(
            "and be protected on every exposed face",
            8.0,
            &[
                (50.0, 190.0, "and be protected"),
                (260.0, 360.0, "on every exposed face"),
            ],
        ),
    ];

    let out = markdown(&lines);
    assert!(!out.contains('|'), "prose read as a table: {out}");
}

#[test]
fn overlapping_out_of_order_formula_cells_stay_plain_text() {
    // Measured on page 64 of BS_8298-2. Superscripts and symbols are separate
    // runs, so their cell ranges overlap and their starts are not monotonic.
    // Treating this as a table reordered `per °C` and moved numeric tokens.
    let lines = vec![
        line(
            "if per C: α = × ° c 5 10",
            10.0,
            &[
                (152.14, 157.98, "if"),
                (213.67, 244.53, "per C:"),
                (159.11, 190.85, "α = ×"),
                (230.58, 234.58, "°"),
                (166.48, 170.01, "c"),
                (179.95, 201.93, "5 10"),
            ],
        ),
        line(
            "M= − × − − × 1000 30 40 13 10 50 20 5 10 [( ) ( ) ]",
            10.0,
            &[
                (171.54, 186.50, "M="),
                (232.39, 237.88, "−"),
                (267.48, 272.97, "×"),
                (297.45, 302.94, "−"),
                (321.82, 327.31, "−"),
                (352.63, 358.12, "×"),
                (188.38, 285.54, "1000 30 40 13 10"),
                (308.66, 370.70, "50 20 5 10"),
            ],
        ),
    ];

    assert_eq!(
        markdown(&lines),
        "if per C: α = × ° c 5 10\n\
         M= − × − − × 1000 30 40 13 10 50 20 5 10 [( ) ( ) ]"
    );
}

#[test]
fn a_single_row_of_aligned_cells_is_not_a_table() {
    // One row cannot show that a column repeats.
    let lines = vec![line(
        "Pit Depth 4475",
        8.0,
        &[(50.0, 110.0, "Pit Depth"), (200.0, 240.0, "4475")],
    )];

    let out = markdown(&lines);
    assert_eq!(out, "Pit Depth 4475");
}

#[test]
fn a_pipe_inside_a_cell_cannot_end_the_cell() {
    let lines = vec![
        line(
            "A | B Value",
            8.0,
            &[(50.0, 100.0, "A | B"), (200.0, 260.0, "Value")],
        ),
        line(
            "C D Second",
            8.0,
            &[(50.0, 90.0, "C D"), (200.0, 270.0, "Second")],
        ),
    ];

    let out = markdown(&lines);
    assert!(out.contains("A \\| B"), "pipe not escaped: {out}");
    // An escaped pipe must not read as a cell boundary. Unescaped pipes here:
    // 3 per row for 2 rows, plus 3 in the separator row.
    assert_eq!(
        out.matches('|').count() - out.matches("\\|").count(),
        2 * 3 + 3,
        "an escaped pipe was counted as a cell boundary: {out}"
    );
}

// --- headings --------------------------------------------------------------

#[test]
fn a_line_set_larger_than_the_body_is_a_heading() {
    let lines = vec![
        prose("6 Fire resistance", 12.0),
        prose("6.1 General", 10.0),
        prose(
            "The building shall be designed so that fire resistance is",
            8.0,
        ),
        prose("achieved for the required period.", 8.0),
    ];

    assert_eq!(
        markdown(&lines),
        "## 6 Fire resistance\n\n\
         ### 6.1 General\n\n\
         The building shall be designed so that fire resistance is\n\
         achieved for the required period."
    );
}

#[test]
fn small_measured_size_differences_still_identify_headings() {
    // BS_8298-2 uses 11pt sections and 10.5pt subsections over 10pt body.
    let mut section = prose(" 5.3 Deflection limits", 11.0);
    section.blank_before = true;
    let mut subsection = prose(" 5.4.1 Wind loads", 10.5);
    subsection.blank_before = true;
    let lines = vec![
        section,
        prose(
            "The detailing of the stone fixing supports shall allow movement.",
            10.0,
        ),
        prose("The deflection shall not exceed the permitted limit.", 10.0),
        subsection,
        prose("Cladding shall be designed to resist wind loads.", 10.0),
    ];

    assert_eq!(
        markdown(&lines),
        "### 5.3 Deflection limits\n\n\
         The detailing of the stone fixing supports shall allow movement.\n\
         The deflection shall not exceed the permitted limit.\n\n\
         ### 5.4.1 Wind loads\n\n\
         Cladding shall be designed to resist wind loads."
    );
}

#[test]
fn a_note_heavy_page_uses_the_documents_body_size() {
    // Page 20 of BS_8298-2 has more 9pt table and note characters than 10pt
    // body characters. The rest of the document establishes 10pt as body.
    let page = vec![
        prose("5.3 Deflection limits", 11.0),
        prose(
            "The detailing of the stone fixing supports should be such that the deflection is limited.",
            10.0,
        ),
        prose(
            "The deflection of any supporting structure should not exceed the permitted limit.",
            10.0,
        ),
        prose(
            "NOTE 1 The assessment of movement is complex and includes the supporting structure and cladding.",
            9.0,
        ),
        prose(
            "NOTE 2 The magnitude of such forces in combination can only be estimated approximately here.",
            9.0,
        ),
        prose(
            "NOTE 3 Annex B gives a worked example of the calculation of thermal movement in the cladding.",
            9.0,
        ),
    ];
    let other_page = (0..8)
        .map(|_| {
            prose(
                "Cladding should be designed to resist wind loads with project specific values derived for the building.",
                10.0,
            )
        })
        .collect();
    let pages = vec![page, other_page];

    let body = document_body_font_size(&pages);
    assert_eq!(body, 10.0);
    let out = markdown_with_body(&pages[0], body);
    assert!(out.starts_with("### 5.3 Deflection limits"), "{out}");
    assert!(!out.contains("### The detailing"), "{out}");
    assert!(!out.contains("### The deflection"), "{out}");
}

#[test]
fn body_text_of_one_size_is_never_a_heading() {
    let mut access = prose(
        "Vehicle access must be within eighteen metres of the entrance. The",
        9.0,
    );
    access.blank_before = true;
    let lines = vec![
        prose(
            "The building shall be designed so that fire resistance",
            9.0,
        ),
        prose("is achieved for the required period.", 9.0),
        access,
        prose("gate must remain unobstructed.", 9.0),
    ];

    assert_eq!(
        markdown(&lines),
        "The building shall be designed so that fire resistance\n\
         is achieved for the required period.\n\n\
         Vehicle access must be within eighteen metres of the entrance. The\n\
         gate must remain unobstructed."
    );
}

#[test]
fn a_page_number_on_the_heading_baseline_does_not_demote_the_heading() {
    // The heading carries most of the characters, so the line is 12pt even
    // though the page number on the same baseline is 8pt.
    let lines = vec![
        line(
            "6 Fire resistance 34",
            12.0,
            &[(50.0, 140.0, "6 Fire resistance"), (520.0, 540.0, "34")],
        ),
        prose("The building shall be designed so that fire", 8.0),
        prose("resistance is achieved for the required period.", 8.0),
    ];

    let out = markdown(&lines);
    assert!(
        out.starts_with("## 6 Fire resistance 34"),
        "a 12pt heading was demoted by its page number: {out}"
    );
}

#[test]
fn a_sentence_set_above_the_body_is_not_a_heading() {
    // Page 28 of BSI_PD_6705-3, measured off the source PDF with
    // `pdftotext -bbox-layout`: the back matter sets its opening paragraph at
    // 14.4pt and 20.16pt over 7.68pt body. All four sentences cleared the
    // chapter ratio and reached the reader as `##`. Only the title is a
    // heading.
    let lines = vec![
        prose("British Standards Institution (BSI)", 32.4),
        prose(
            "BSI is the independent national body responsible for preparing British Standards.",
            14.4,
        ),
        prose(
            "It presents the UK view on standards in Europe and at the international level.",
            14.4,
        ),
        prose("It is incorporated by Royal Charter.", 20.16),
        prose(
            "British Standards are updated by amendment or revision. Users of British",
            7.68,
        ),
        prose(
            "Standards should make sure that they possess the latest amendments or",
            7.68,
        ),
        prose(
            "editions. Various BSI electronic information services are also available",
            7.68,
        ),
    ];

    let out = markdown(&lines);
    assert!(
        out.starts_with("## British Standards Institution (BSI)"),
        "the title lost its heading: {out}"
    );
    assert!(!out.contains("## BSI is the independent"), "{out}");
    assert!(!out.contains("## It presents the UK view"), "{out}");
    assert!(!out.contains("## It is incorporated"), "{out}");
    assert!(
        out.contains(
            "\nBSI is the independent national body responsible for preparing British Standards.\n"
        ),
        "the sentence did not survive as prose: {out}"
    );
}

#[test]
fn a_detached_full_stop_still_ends_a_sentence() {
    // A layer that positions its punctuation as its own run reads
    // `Royal Charter .` with a space before the mark.
    let lines = vec![
        prose("It is incorporated by Royal Charter .", 20.16),
        prose(
            "British Standards are updated by amendment or revision. Users of British",
            7.68,
        ),
        prose(
            "Standards should make sure that they possess the latest amendments or",
            7.68,
        ),
        prose(
            "editions. Various BSI electronic information services are also available",
            7.68,
        ),
    ];

    let out = markdown(&lines);
    assert!(!out.contains("## It is incorporated"), "{out}");
}

#[test]
fn a_heading_ending_in_an_initialism_keeps_its_marker() {
    // `Annex A.` is a label with a trailing initialism, not a sentence.
    let lines = vec![
        prose("Annex A.", 17.35),
        prose(
            "British Standards are updated by amendment or revision. Users of British",
            7.68,
        ),
        prose(
            "Standards should make sure that they possess the latest amendments or",
            7.68,
        ),
        prose(
            "editions. Various BSI electronic information services are also available",
            7.68,
        ),
    ];

    assert!(
        markdown(&lines).starts_with("## Annex A."),
        "a trailing initialism cost the heading its marker"
    );
}

#[test]
fn two_column_headings_on_one_baseline_stay_separate() {
    // Page 28 of BSI_PD_6705-3: `Revisions` at x=65.8 and `Information on
    // standards` at x=326.9 share the baseline at y=323.78, both 17.35pt over
    // 7.68pt body. Fused they named nothing.
    let lines = vec![
        line(
            "Revisions Information on standards",
            17.35,
            &[
                (65.81, 129.13, "Revisions"),
                (326.93, 506.05, "Information on standards"),
            ],
        ),
        prose(
            "British Standards are updated by amendment or revision. Users of British",
            7.68,
        ),
        prose(
            "Standards should make sure that they possess the latest amendments or",
            7.68,
        ),
        prose(
            "editions. Various BSI electronic information services are also available",
            7.68,
        ),
    ];

    let out = markdown(&lines);
    assert!(
        out.starts_with("## Revisions\n\n## Information on standards\n"),
        "the two column headings stayed fused: {out}"
    );
    assert!(!out.contains("Revisions Information on standards"), "{out}");
}

#[test]
fn a_stretched_word_gap_inside_a_heading_is_not_a_column() {
    // Justification stretched one word gap wide enough to split the heading
    // into two cells. Three times the font size is a word gap, not a gutter.
    let lines = vec![
        line(
            "6 Fire resistance",
            12.0,
            &[(50.0, 100.0, "6 Fire"), (136.0, 200.0, "resistance")],
        ),
        prose(
            "The building shall be designed so that fire resistance is",
            8.0,
        ),
        prose("achieved for the required period.", 8.0),
    ];

    let out = markdown(&lines);
    assert!(
        out.starts_with("## 6 Fire resistance\n"),
        "one heading was split in two: {out}"
    );
}

// --- lists -----------------------------------------------------------------

#[test]
fn a_bullet_glyph_becomes_a_markdown_list_item() {
    let lines = vec![
        prose("The following applies:", 8.0),
        prose("• Fire doors shall be self-closing", 8.0),
        prose("• Frames shall be bedded in intumescent", 8.0),
    ];

    assert_eq!(
        markdown(&lines),
        "The following applies:\n\n\
         - Fire doors shall be self-closing\n\
         - Frames shall be bedded in intumescent"
    );
}

#[test]
fn a_clause_number_is_not_a_list_marker() {
    // `6.1.2` is a clause number. Markdown only reads `1.` as a list when a
    // space follows the full stop, so this must stay prose.
    let lines = vec![prose("6.1.2 The wall shall be of class A1.", 8.0)];

    assert_eq!(markdown(&lines), "6.1.2 The wall shall be of class A1.");
}

#[test]
fn a_run_of_footnote_references_is_not_a_list_item() {
    // PD 6705-3:2009 Table 7 puts these in its footnote-reference column. They
    // are cells, not a list: every token is itself a bare marker, so bulleting
    // them invented markup the document never had (#10).
    for row in ["A) B), C)", "B) E)", "G) G)"] {
        assert_eq!(markdown(&[prose(row, 8.0)]), row);
    }
}

#[test]
fn a_lettered_item_with_prose_keeps_its_bullet() {
    // The other direction. A real enumerated clause still becomes a list item,
    // so the marker-column rule cannot swallow the footnote list below a table.
    let lines = vec![
        prose("The footnotes apply:", 8.0),
        prose(
            "A) The three digit designation includes all sub-categories.",
            8.0,
        ),
    ];

    assert_eq!(
        markdown(&lines),
        "The footnotes apply:\n\n\
         - A) The three digit designation includes all sub-categories."
    );
}

#[test]
fn a_numbered_item_with_prose_keeps_its_bullet() {
    let lines = vec![
        prose("The following applies:", 8.0),
        prose("2) The acceptance criteria in Table 7 apply.", 8.0),
    ];

    assert_eq!(
        markdown(&lines),
        "The following applies:\n\n- 2) The acceptance criteria in Table 7 apply."
    );
}

#[test]
fn a_multi_cell_row_is_not_a_list_item() {
    // Page 20 of BSI_PD_6705-3 carries rows whose first cell is the footnote
    // reference `G)` and whose later cells are prose. The columns do not line
    // up, so `table_at` declines the block, and the row must then fall to
    // prose. Bulleting it invented a list the table never had (#10).
    let lines = vec![
        line(
            "G) to determine",
            8.0,
            &[(50.0, 62.0, "G)"), (200.0, 260.0, "to determine")],
        ),
        line(
            "G) the throat thickness",
            8.0,
            &[(50.0, 62.0, "G)"), (400.0, 500.0, "the throat thickness")],
        ),
    ];

    let out = markdown(&lines);
    assert!(!out.contains("- G)"), "a table row became a bullet: {out}");
    assert!(out.contains("to determine"), "lost the row: {out}");
    assert!(out.contains("the throat thickness"), "lost the row: {out}");
}

// --- the character contract ------------------------------------------------

#[test]
fn the_markup_never_changes_a_character() {
    // The page's own characters must survive the markup in the order the file
    // wrote them. `#`, `|`, `---` and the list dash are ours; everything else
    // is the document's.
    let lines = vec![
        prose("6 Fire resistance", 12.0),
        prose("The building shall be designed so that", 8.0),
        line(
            "Source of movement Type of structure Unique",
            8.0,
            &[
                (50.0, 145.0, "Source of movement"),
                (200.0, 290.0, "Type of structure"),
                (400.0, 430.0, "Unique"),
            ],
        ),
        line(
            "Deflection Concrete",
            8.0,
            &[(50.0, 105.0, "Deflection"), (200.0, 245.0, "Concrete")],
        ),
        prose("• Fire doors shall be self-closing", 8.0),
        prose("4475 3075 5845", 8.0),
    ];

    let out = markdown(&lines);
    let expected: String = lines.iter().map(|line| letters(&line.text)).collect();

    assert_eq!(
        letters(&out),
        expected,
        "markup changed the document's characters: {out}"
    );
}

#[test]
fn a_page_with_no_structure_is_byte_for_byte_the_plain_text() {
    let mut lines = vec![
        prose(
            "The building shall be designed so that fire resistance",
            9.0,
        ),
        prose("is achieved for the required period.", 9.0),
        prose("Vehicle access must be within eighteen metres.", 9.0),
    ];
    lines[2].blank_before = true;

    assert_eq!(
        markdown(&lines),
        "The building shall be designed so that fire resistance\n\
         is achieved for the required period.\n\n\
         Vehicle access must be within eighteen metres."
    );
}

#[test]
fn a_paragraph_line_that_starts_with_a_hash_cannot_open_a_heading() {
    let lines = vec![prose("#4 mesh at 200 centres", 8.0)];

    assert_eq!(markdown(&lines), "\\#4 mesh at 200 centres");
}

#[test]
fn an_empty_page_is_empty() {
    assert_eq!(markdown(&[]), "");
}

#[test]
fn captions_survive_without_promoting_same_size_prose_to_headings() {
    let mut publishing = prose("Publishing and copyright information", 10.0);
    publishing.blank_before = true;
    let mut published = prose("Published by BSI Standards Limited 2020", 10.0);
    published.blank_before = true;
    let mut amendments = prose("Amendments/corrigenda issued since publication", 10.0);
    amendments.blank_before = true;
    let mut date = prose("Date Text affected", 10.0);
    date.blank_before = true;
    let mut caption = prose("Table 3 — Origins of movement in structures", 10.0);
    caption.blank_before = true;
    let lines = vec![
        publishing,
        published,
        amendments,
        date,
        caption,
        prose("Source of movement", 9.0),
    ];

    assert_eq!(
        markdown(&lines),
        "Publishing and copyright information\n\n\
         Published by BSI Standards Limited 2020\n\n\
         Amendments/corrigenda issued since publication\n\n\
         Date Text affected\n\n\
         **Table 3 — Origins of movement in structures**\n\n\
         Source of movement"
    );
}

#[test]
fn lettered_and_numbered_lists_keep_their_markers_and_continuations() {
    let lines = vec![
        prose("It covers:", 10.0),
        prose(
            "a) the sampling of stone for testing and production control",
            10.0,
        ),
        line("testing (PCT);", 10.0, &[(70.0, 140.0, "testing (PCT);")]),
        prose(
            "b) the provisions necessary for the cladding to perform",
            10.0,
        ),
        line(
            "its function satisfactorily;",
            10.0,
            &[(70.0, 190.0, "its function satisfactorily;")],
        ),
        prose("1) the stone to be used;", 10.0),
        prose("2) the thickness and face area of the stone units.", 10.0),
        prose(
            "Wherever anchor slots are cast into concrete, show them",
            10.0,
        ),
        prose("on a builder's work drawing.", 10.0),
    ];

    assert_eq!(
        markdown(&lines),
        concat!(
            "It covers:\n\n",
            "- a) the sampling of stone for testing and production control\n",
            "  testing (PCT);\n",
            "- b) the provisions necessary for the cladding to perform\n",
            "  its function satisfactorily;\n",
            "- 1) the stone to be used;\n",
            "- 2) the thickness and face area of the stone units.\n\n",
            "Wherever anchor slots are cast into concrete, show them\n",
            "on a builder's work drawing."
        )
    );
}

#[test]
fn notes_become_blockquotes_without_losing_the_note_number() {
    let mut note = prose("NOTE 1 If, for whatever reason, a project-specific", 9.0);
    note.blank_before = true;
    let lines = vec![
        prose("Cladding should be designed to resist wind loads.", 10.0),
        note,
        prose(
            "wind load calculation cannot be completed, the indicative",
            9.0,
        ),
        prose("wind loading presented in Table D.1 may be used.", 9.0),
    ];

    assert_eq!(
        markdown_with_body(&lines, 10.0),
        "Cladding should be designed to resist wind loads.\n\n\
         > **NOTE 1** If, for whatever reason, a project-specific\n\
         > wind load calculation cannot be completed, the indicative\n\
         > wind loading presented in Table D.1 may be used."
    );
}

#[test]
fn contents_entries_become_a_list_not_a_sparse_table() {
    let lines = vec![
        line(
            "5.12 Methods of attachment and support 26",
            10.0,
            &[
                (50.0, 300.0, "5.12 Methods of attachment and support"),
                (520.0, 535.0, "26"),
            ],
        ),
        line(
            "Figure 3 — Loadbearing fixing 27",
            10.0,
            &[
                (100.0, 330.0, "Figure 3 — Loadbearing fixing"),
                (520.0, 535.0, "27"),
            ],
        ),
        line(
            "Figure 4 — Restraint fixing at compression joint 29",
            10.0,
            &[
                (
                    100.0,
                    390.0,
                    "Figure 4 — Restraint fixing at compression joint",
                ),
                (520.0, 535.0, "29"),
            ],
        ),
        line(
            "5.13 Jointing and pointing 44",
            10.0,
            &[
                (50.0, 250.0, "5.13 Jointing and pointing"),
                (520.0, 535.0, "44"),
            ],
        ),
    ];

    assert_eq!(
        markdown(&lines),
        "- 5.12 Methods of attachment and support 26\n\
         - Figure 3 — Loadbearing fixing 27\n\
         - Figure 4 — Restraint fixing at compression joint 29\n\
         - 5.13 Jointing and pointing 44"
    );
}

#[test]
fn numeric_dimension_callouts_are_not_contents_entries() {
    let lines = vec![line(
        "4475 3075 5845",
        8.0,
        &[
            (100.0, 120.0, "4475"),
            (400.0, 420.0, "3075"),
            (700.0, 720.0, "5845"),
        ],
    )];

    assert_eq!(markdown(&lines), "4475 3075 5845");
}

// --- headings with nothing to show -----------------------------------------

/// The cover of BSI_PD_6705-3 decodes through a font with no ToUnicode map, so
/// its decorative glyphs arrive as U+0000 (#6). `trim` does not remove a NUL,
/// so the line passed the empty check, earned `##`, and reached the reader as
/// `## ` once `sanitize_text_layer` dropped the NULs. Four such lines sit on
/// page 1 of that file in `part-a-hybrid-1218`.
#[test]
fn a_line_of_nuls_never_earns_a_heading_marker() {
    let lines = vec![
        prose("\0\0\0\0\0", 24.0),
        prose("BSI British Standards", 24.0),
        prose(
            "NO COPYING WITHOUT BSI PERMISSION EXCEPT AS PERMITTED BY COPYRIGHT LAW",
            8.0,
        ),
    ];
    let out = markdown(&lines);

    assert!(!out.contains('\0'), "a NUL line must not reach the output");
    assert!(
        out.lines()
            .all(|l| !l.starts_with('#') || !l.trim_start_matches('#').trim().is_empty()),
        "every heading marker must carry text: {out}"
    );
    assert!(out.contains("## BSI British Standards"));
}

/// Every control character, not just NUL. A line of them is not a label at any
/// font size, so it cannot open a heading.
#[test]
fn a_control_only_line_is_not_a_heading_at_any_size() {
    let lines = vec![
        prose("\u{1}\u{7}\u{8}\u{b}", 30.0),
        prose(
            "NO COPYING WITHOUT BSI PERMISSION EXCEPT AS PERMITTED BY COPYRIGHT LAW",
            8.0,
        ),
    ];
    let out = markdown(&lines);

    assert!(
        !out.contains('#'),
        "no marker for a line with no text: {out}"
    );
}

/// The guard must not eat a heading that has real text alongside the NULs.
/// Sanitizing removes the NULs later; the visible words stay.
#[test]
fn a_heading_with_real_text_beside_nuls_keeps_its_words() {
    let lines = vec![
        prose("BSI\0\0", 24.0),
        prose(
            "NO COPYING WITHOUT BSI PERMISSION EXCEPT AS PERMITTED BY COPYRIGHT LAW",
            8.0,
        ),
    ];
    let out = markdown(&lines);

    assert!(
        out.contains("## BSI"),
        "the visible text keeps its heading: {out}"
    );
}

// --- bullet decoration ------------------------------------------------------

/// Page 1 of BSI_PD_6705-3 sets `•••••` in the cover's large font, so the size
/// rule promoted it to `## •••••`. It is decoration, not a heading and not a
/// list: there are no words in it.
#[test]
fn a_run_of_bullets_with_no_words_is_not_a_heading() {
    let lines = vec![
        prose("•••••", 24.0),
        prose(
            "NO COPYING WITHOUT BSI PERMISSION EXCEPT AS PERMITTED BY COPYRIGHT LAW",
            8.0,
        ),
    ];
    let out = markdown(&lines);

    assert!(
        !out.contains('•'),
        "decoration must not reach the reader: {out}"
    );
    assert!(
        !out.contains('#'),
        "decoration must not earn a heading: {out}"
    );
}

/// The same cover carries `••   • • •`. Spaces between the glyphs do not make
/// it content.
#[test]
fn a_spaced_bullet_run_is_decoration_too() {
    let lines = vec![
        prose("••   • • •", 24.0),
        prose(
            "NO COPYING WITHOUT BSI PERMISSION EXCEPT AS PERMITTED BY COPYRIGHT LAW",
            8.0,
        ),
    ];
    let out = markdown(&lines);

    assert!(
        !out.contains('•'),
        "a spaced run is still decoration: {out}"
    );
}

/// A single bullet is ambiguous: the layout can put a list marker on its own
/// line with the text below it. 85 of the 89 bullet-only lines measured across
/// the delivered corpora are one glyph, so the rule must not eat them.
#[test]
fn a_single_bullet_line_is_left_alone() {
    let lines = vec![
        prose("•", 24.0),
        prose(
            "NO COPYING WITHOUT BSI PERMISSION EXCEPT AS PERMITTED BY COPYRIGHT LAW",
            8.0,
        ),
    ];
    let out = markdown(&lines);

    assert!(
        out.contains('•'),
        "a lone bullet may be a list marker: {out}"
    );
}

/// Words make it content, whatever the marker looks like.
#[test]
fn a_bullet_run_followed_by_words_is_content() {
    let lines = vec![prose("•• Fire resistance", 8.0)];
    let out = markdown(&lines);

    assert!(
        out.contains("Fire resistance"),
        "the words must survive: {out}"
    );
}

// --- newspaper columns ------------------------------------------------------

#[test]
fn a_two_column_back_matter_page_is_read_down_each_column() {
    // Page 28 of BSI_PD_6705-3, measured off the source PDF with
    // `pdftotext -bbox-layout` and merged by the layout's own rules: two prose
    // bands at x=65.81 and x=326.93, a 13.1pt gutter, 7.68pt body, 32 baselines
    // and no blank boundary anywhere in the block. Read across, the columns
    // interleave mid-sentence and `table_at` renders 24 rows of pipes whose
    // cells are unrelated halves of different paragraphs.
    let block = vec![
        line_at(
            "British Standards are updated by amendment or revision. Users of British BSI provides a wide range of information on national, European and",
            7.68,
            343.64,
            &[
                (
                    65.81,
                    307.94,
                    "British Standards are updated by amendment or revision. Users of British",
                ),
                (
                    326.93,
                    555.09,
                    "BSI provides a wide range of information on national, European and",
                ),
            ],
        ),
        line_at(
            "Standards should make sure that they possess the latest amendments or international standards through its Library.",
            7.68,
            352.64,
            &[
                (
                    65.81,
                    307.91,
                    "Standards should make sure that they possess the latest amendments or",
                ),
                (
                    326.93,
                    467.98,
                    "international standards through its Library.",
                ),
            ],
        ),
        line_at(
            "editions. Various BSI electronic information services are also available which give",
            7.68,
            361.64,
            &[
                (65.81, 93.99, "editions."),
                (
                    326.93,
                    569.91,
                    "Various BSI electronic information services are also available which give",
                ),
            ],
        ),
        line_at(
            "It is the constant aim of BSI to improve the quality of our products and details on all its products and services. Contact the Information Centre.",
            7.68,
            373.47,
            &[
                (
                    65.81,
                    305.88,
                    "It is the constant aim of BSI to improve the quality of our products and",
                ),
                (
                    326.93,
                    571.04,
                    "details on all its products and services. Contact the Information Centre.",
                ),
            ],
        ),
        line_at(
            "services. We would be grateful if anyone finding an inaccuracy or Tel: +44 (0)20 8996 7111",
            7.68,
            382.47,
            &[
                (
                    65.81,
                    287.71,
                    "services. We would be grateful if anyone finding an inaccuracy or",
                ),
                (326.93, 417.10, "Tel: +44 (0)20 8996 7111"),
            ],
        ),
        line_at(
            "ambiguity while using this British Standard would inform the Secretary of Fax: +44 (0)20 8996 7048 Email: info@bsigroup.com",
            7.68,
            391.47,
            &[
                (
                    65.81,
                    313.83,
                    "ambiguity while using this British Standard would inform the Secretary of",
                ),
                (
                    326.93,
                    522.23,
                    "Fax: +44 (0)20 8996 7048 Email: info@bsigroup.com",
                ),
            ],
        ),
        line_at(
            "the technical committee responsible, the identity of which can be found",
            7.68,
            400.47,
            &[(
                65.81,
                310.06,
                "the technical committee responsible, the identity of which can be found",
            )],
        ),
        line_at(
            "on the inside front cover. Subscribing members of BSI are kept up to date with standards",
            7.68,
            406.14,
            &[
                (65.81, 150.47, "on the inside front cover."),
                (
                    326.93,
                    543.96,
                    "Subscribing members of BSI are kept up to date with standards",
                ),
            ],
        ),
        line_at(
            "developments and receive substantial discounts on the purchase price",
            7.68,
            415.14,
            &[(
                326.93,
                565.73,
                "developments and receive substantial discounts on the purchase price",
            )],
        ),
        line_at(
            "Tel: +44 (0)20 8996 9000 Fax: +44 (0)20 8996 7400 of standards. For details of these and other benefits contact Membership",
            7.68,
            421.31,
            &[
                (
                    65.81,
                    253.71,
                    "Tel: +44 (0)20 8996 9000 Fax: +44 (0)20 8996 7400",
                ),
                (
                    326.93,
                    571.41,
                    "of standards. For details of these and other benefits contact Membership",
                ),
            ],
        ),
        line_at(
            "BSI offers members an individual updating service called PLUS which Administration.",
            7.68,
            433.14,
            &[
                (
                    65.81,
                    300.08,
                    "BSI offers members an individual updating service called PLUS which",
                ),
                (326.93, 377.49, "Administration."),
            ],
        ),
        line_at(
            "ensures that subscribers automatically receive the latest editions of Tel: +44 (0)20 8996 7002 Fax: +44 (0)20 8996 7001",
            7.68,
            442.14,
            &[
                (
                    65.81,
                    293.91,
                    "ensures that subscribers automatically receive the latest editions of",
                ),
                (
                    326.93,
                    508.28,
                    "Tel: +44 (0)20 8996 7002 Fax: +44 (0)20 8996 7001",
                ),
            ],
        ),
        line_at(
            "standards. Email: membership@bsigroup.com",
            7.68,
            451.14,
            &[
                (65.81, 100.78, "standards."),
                (326.93, 452.19, "Email: membership@bsigroup.com"),
            ],
        ),
        line_at(
            "Buying standards",
            17.36,
            464.55,
            &[(65.81, 186.19, "Buying standards")],
        ),
        line_at(
            "Information regarding online access to British Standards via British",
            7.68,
            465.81,
            &[(
                326.93,
                553.13,
                "Information regarding online access to British Standards via British",
            )],
        ),
        line_at(
            "Standards Online can be found at www.bsigroup.com/BSOL",
            7.68,
            474.81,
            &[(
                326.93,
                541.73,
                "Standards Online can be found at www.bsigroup.com/BSOL",
            )],
        ),
        line_at(
            "Orders for all BSI, international and foreign standards publications Further information about BSI is available on the BSI website at",
            7.68,
            484.41,
            &[
                (
                    65.81,
                    291.72,
                    "Orders for all BSI, international and foreign standards publications",
                ),
                (
                    326.93,
                    543.34,
                    "Further information about BSI is available on the BSI website at",
                ),
            ],
        ),
        line_at(
            "should be addressed to BSI Customer Services. www.bsigroup.com",
            7.68,
            493.41,
            &[
                (
                    65.81,
                    225.22,
                    "should be addressed to BSI Customer Services.",
                ),
                (326.93, 400.99, "www.bsigroup.com"),
            ],
        ),
        line_at(
            "Tel: +44 (0)20 8996 9001 Fax: +44 (0)20 8996 7001",
            7.68,
            505.25,
            &[(
                65.81,
                251.27,
                "Tel: +44 (0)20 8996 9001 Fax: +44 (0)20 8996 7001",
            )],
        ),
        line_at("Copyright", 12.73, 508.87, &[(326.93, 377.63, "Copyright")]),
        line_at(
            "Email: orders@bsigroup.com",
            7.68,
            514.25,
            &[(65.81, 172.12, "Email: orders@bsigroup.com")],
        ),
        line_at(
            "You may also buy directly using a debit/credit card from the BSI Shop Copyright subsists in all BSI publications. BSI also holds the copyright, in the UK, of the",
            5.76,
            524.49,
            &[
                (
                    65.81,
                    302.69,
                    "You may also buy directly using a debit/credit card from the BSI Shop",
                ),
                (
                    326.93,
                    550.75,
                    "Copyright subsists in all BSI publications. BSI also holds the copyright, in the UK, of the",
                ),
            ],
        ),
        line_at(
            "publications of the international standardization bodies. Except as permitted under the",
            5.76,
            531.49,
            &[(
                326.93,
                549.90,
                "publications of the international standardization bodies. Except as permitted under the",
            )],
        ),
        line_at(
            "on the website www.bsigroup.com/shop",
            7.68,
            535.08,
            &[(65.81, 211.19, "on the website www.bsigroup.com/shop")],
        ),
        line_at(
            "Copyright, Designs and Patents Act 1988 no extract may be reproduced, stored in a retrieval",
            5.76,
            538.49,
            &[(
                326.93,
                565.14,
                "Copyright, Designs and Patents Act 1988 no extract may be reproduced, stored in a retrieval",
            )],
        ),
        line_at(
            "In response to orders for international standards, it is BSI policy to system or transmitted in any form or by any means – electronic, photocopying, recording or",
            5.76,
            545.49,
            &[
                (
                    65.81,
                    291.49,
                    "In response to orders for international standards, it is BSI policy to",
                ),
                (
                    326.93,
                    563.23,
                    "system or transmitted in any form or by any means – electronic, photocopying, recording or",
                ),
            ],
        ),
        line_at(
            "otherwise – without prior written permission from BSI.",
            5.76,
            552.49,
            &[(
                326.93,
                466.96,
                "otherwise – without prior written permission from BSI.",
            )],
        ),
        line_at(
            "supply the BSI implementation of those that have been published",
            7.68,
            555.92,
            &[(
                65.81,
                290.02,
                "supply the BSI implementation of those that have been published",
            )],
        ),
        line_at(
            "This does not preclude the free use, in the course of implementing the standard of necessary",
            5.76,
            559.49,
            &[(
                326.93,
                566.08,
                "This does not preclude the free use, in the course of implementing the standard of necessary",
            )],
        ),
        line_at(
            "as British Standards, unless otherwise requested. details such as symbols, and size, type or grade designations. If these details are to be used for",
            5.76,
            564.92,
            &[
                (
                    65.81,
                    231.96,
                    "as British Standards, unless otherwise requested.",
                ),
                (
                    326.93,
                    570.97,
                    "details such as symbols, and size, type or grade designations. If these details are to be used for",
                ),
            ],
        ),
        line_at(
            "any other purpose than implementation then the prior written permission of BSI must be",
            5.76,
            573.49,
            &[(
                326.93,
                555.74,
                "any other purpose than implementation then the prior written permission of BSI must be",
            )],
        ),
        line_at(
            "obtained. Details and advice can be obtained from the Copyright & Licensing Manager.",
            5.76,
            580.49,
            &[(
                326.93,
                551.26,
                "obtained. Details and advice can be obtained from the Copyright & Licensing Manager.",
            )],
        ),
    ];

    let out = markdown(&block);
    assert!(
        !out.contains('|'),
        "the columns were rendered as a table: {out}"
    );
    assert!(
        !out.contains("Users of British BSI provides"),
        "the columns still interleave: {out}"
    );

    // Each column reads as its own running text.
    assert!(
        out.contains(
            "British Standards are updated by amendment or revision. Users of British\n\
             Standards should make sure that they possess the latest amendments or\n\
             editions.\n"
        ),
        "the left column did not read down itself: {out}"
    );
    assert!(
        out.contains(
            "BSI provides a wide range of information on national, European and\n\
             international standards through its Library.\n"
        ),
        "the right column did not read down itself: {out}"
    );

    // The whole left column precedes the whole right column.
    let last_left = out
        .find("as British Standards, unless otherwise requested.")
        .expect("the left column's last line is missing");
    let first_right = out
        .find("BSI provides a wide range of information")
        .expect("the right column's first line is missing");
    assert!(
        last_left < first_right,
        "the columns are not read in turn: {out}"
    );

    // The heading inside each column keeps its own marker.
    assert!(out.contains("## Buying standards\n"), "{out}");
    assert!(out.contains("## Copyright\n"), "{out}");
}

#[test]
fn a_long_two_column_table_of_entries_stays_a_table() {
    // Ten rows, two columns, short entries. A schedule is not a newspaper
    // column: its cells hold an entry, not a line of prose.
    let rows = [
        ("Deflection", "Concrete"),
        ("Wind load", "Steel"),
        ("Thermal movement", "Masonry"),
        ("Elastic deformation", "Timber"),
        ("Shrinkage", "Concrete"),
        ("Creep", "Steel"),
        ("Settlement", "Masonry"),
        ("Vibration", "Timber"),
        ("Impact", "Concrete"),
        ("Fatigue", "Steel"),
    ];
    let lines: Vec<LaidOutLine> = rows
        .iter()
        .map(|(left, right)| {
            line(
                &format!("{left} {right}"),
                8.0,
                &[
                    (50.0, 50.0 + left.chars().count() as f64 * 4.0, left),
                    (200.0, 200.0 + right.chars().count() as f64 * 4.0, right),
                ],
            )
        })
        .collect();

    let out = markdown(&lines);
    assert!(out.starts_with("| Deflection | Concrete |"), "{out}");
    assert_eq!(out.matches("| --- | --- |").count(), 1, "{out}");
}

#[test]
fn two_columns_of_unequal_measure_stay_a_table() {
    // Ten rows of long cells, but the left band measures 224pt and the right
    // 448pt. Newspaper columns share a measure; a requirement-and-guidance
    // table does not, and reading it down the bands would pair the wrong
    // requirement with the wrong guidance.
    let lines: Vec<LaidOutLine> = (0..10)
        .map(|row| {
            let left = format!("Requirement {row} shall be verified on site by the dutyholder");
            let right = format!(
                "Guidance {row} records the evidence the dutyholder must keep for the golden thread of the building and the safety case"
            );
            line(
                &format!("{left} {right}"),
                8.0,
                &[
                    (50.0, 50.0 + left.chars().count() as f64 * 4.0, &left),
                    (324.0, 324.0 + right.chars().count() as f64 * 4.0, &right),
                ],
            )
        })
        .collect();

    let out = markdown(&lines);
    assert!(
        out.starts_with("| Requirement 0 shall be verified on site by the dutyholder |"),
        "{out}"
    );
}
