// Fixtures for the two defect classes that killed the hybrid batch
// (issue #3). Both span sets are copied from the real files:
//
// - BS_EN_1993-1-1-2005_-_UK_NA.pdf ends with "startxref 824317%%EOF":
//   keyword, one space, value, then %%EOF glued to the value with no
//   line break, and the file stops right there. lopdf calls this an
//   invalid start value.
// - PD_6688-1-1-2011.pdf holds "xref\r 0 124  \r": keyword, CR, then a
//   section header with a leading space and trailing spaces, CR again.
//   lopdf calls this an invalid file trailer.
//
// Both documents render fine in poppler and pdfium. Only lopdf refuses
// them, which is exactly why the hybrid path needs the fallback chain.

use super::{get_pdf_page_count, get_pdf_page_count_with_fallback};

/// Builds a minimal but structurally sound two-page PDF. The defective
/// byte spans are switched on with the flags; everything else stays
/// standard so lenient parsers can read the document without any
/// reconstruction.
fn two_page_pdf(glued_eof: bool, spaced_xref_header: bool) -> Vec<u8> {
    let mut buf: Vec<u8> = Vec::new();
    buf.extend_from_slice(b"%PDF-1.4\n");

    let mut offsets: Vec<usize> = Vec::new();

    offsets.push(buf.len());
    buf.extend_from_slice(b"1 0 obj\n<< /Type /Catalog /Pages 2 0 R >>\nendobj\n");

    offsets.push(buf.len());
    buf.extend_from_slice(b"2 0 obj\n<< /Type /Pages /Kids [3 0 R 4 0 R] /Count 2 >>\nendobj\n");

    for number in 3..=4 {
        offsets.push(buf.len());
        buf.extend_from_slice(
            format!(
                "{number} 0 obj\n<< /Type /Page /Parent 2 0 R /MediaBox [0 0 612 792] >>\nendobj\n"
            )
            .as_bytes(),
        );
    }

    let xref_offset = buf.len();
    if spaced_xref_header {
        // PD_6688-1-1-2011: "xref\r 0 124  \r" with a leading space on the
        // header line and two trailing spaces before the CR.
        buf.extend_from_slice(b"xref\r 0 5  \r");
    } else {
        buf.extend_from_slice(b"xref\n0 5\n");
    }

    buf.extend_from_slice(b"0000000000 65535 f\r\n");
    for offset in &offsets {
        buf.extend_from_slice(format!("{offset:010} 00000 n\r\n").as_bytes());
    }

    buf.extend_from_slice(b"trailer\n<< /Size 5 /Root 1 0 R >>\n");

    if glued_eof {
        // BS_EN_1993-1-1-2005: space after the keyword, value, %%EOF glued
        // straight onto the value, no trailing newline, file ends.
        buf.extend_from_slice(format!("startxref {xref_offset}%%EOF").as_bytes());
    } else {
        buf.extend_from_slice(format!("startxref\n{xref_offset}\n%%EOF\n").as_bytes());
    }

    buf
}

#[test]
fn lopdf_rejects_a_startxref_with_eof_glued_to_the_value() {
    let pdf = two_page_pdf(true, false);
    let err =
        get_pdf_page_count(&pdf).expect_err("lopdf must refuse a startxref value glued to %%EOF");
    assert!(
        err.to_string().contains("Failed to load PDF"),
        "unexpected lopdf error: {err}"
    );
}

#[test]
fn lopdf_rejects_an_xref_header_with_stray_spaces() {
    let pdf = two_page_pdf(false, true);
    let err =
        get_pdf_page_count(&pdf).expect_err("lopdf must refuse an xref header padded with spaces");
    assert!(
        err.to_string().contains("Failed to load PDF"),
        "unexpected lopdf error: {err}"
    );
}

#[test]
fn fallback_chain_counts_pages_when_eof_is_glued_to_startxref() {
    let pdf = two_page_pdf(true, false);
    assert_eq!(
        get_pdf_page_count_with_fallback(&pdf).expect("fallback chain must count this PDF"),
        2
    );
}

#[test]
fn fallback_chain_counts_pages_when_xref_header_has_stray_spaces() {
    let pdf = two_page_pdf(false, true);
    assert_eq!(
        get_pdf_page_count_with_fallback(&pdf).expect("fallback chain must count this PDF"),
        2
    );
}

#[test]
fn lopdf_counts_a_clean_pdf_directly() {
    let pdf = two_page_pdf(false, false);
    assert_eq!(
        get_pdf_page_count(&pdf).expect("lopdf must read a clean PDF without help"),
        2
    );
}

#[test]
fn fallback_chain_counts_a_clean_pdf_through_lopdf() {
    let pdf = two_page_pdf(false, false);
    assert_eq!(
        get_pdf_page_count_with_fallback(&pdf).expect("clean PDF must count on the first tier"),
        2
    );
}

#[test]
fn fallback_chain_names_every_tier_when_input_is_garbage() {
    let err = get_pdf_page_count_with_fallback(b"this is not a pdf at all")
        .expect_err("garbage must fail every tier");
    let message = err.to_string();
    for tier in ["lopdf:", "pdfium:", "pdfinfo:"] {
        assert!(
            message.contains(tier),
            "error must name the {tier} cause, got: {message}"
        );
    }
}
