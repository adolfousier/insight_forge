// Figure renders are persistent document output, not temporary vision cache.

use super::PdfVisionProcessor;
use std::fs;
use std::path::Path;

#[test]
fn a_captioned_figure_is_written_beside_the_markdown() {
    let markdown = tempfile::tempdir().expect("temporary markdown directory");
    let caption = "Figure 7 - Three-way adjustment of fixings";

    let link = PdfVisionProcessor::save_figure_image(
        markdown.path(),
        "BS_8298-2.pdf",
        6,
        caption,
        b"rendered page bytes",
    )
    .expect("figure image should be saved");

    assert_eq!(
        link,
        "images/BS_8298-2_pdf/figure-7-three-way-adjustment-of-fixings-page-6.jpg"
    );
    assert!(!Path::new(&link).is_absolute(), "link must be portable");
    assert_eq!(
        fs::read(markdown.path().join(&link)).expect("read saved figure"),
        b"rendered page bytes"
    );
}

#[test]
fn repeated_captions_on_different_pages_do_not_overwrite_each_other() {
    let markdown = tempfile::tempdir().expect("temporary markdown directory");
    let caption = "Figure 7 - Three-way adjustment of fixings";

    let first = PdfVisionProcessor::save_figure_image(
        markdown.path(),
        "detail.pdf",
        6,
        caption,
        b"first",
    )
    .expect("first figure");
    let second = PdfVisionProcessor::save_figure_image(
        markdown.path(),
        "detail.pdf",
        7,
        caption,
        b"second",
    )
    .expect("second figure");

    assert_ne!(first, second);
    assert_eq!(
        fs::read(markdown.path().join(first)).expect("first figure"),
        b"first"
    );
    assert_eq!(
        fs::read(markdown.path().join(second)).expect("second figure"),
        b"second"
    );
}

#[test]
fn a_caption_cannot_escape_the_figures_directory() {
    let markdown = tempfile::tempdir().expect("temporary markdown directory");

    let link = PdfVisionProcessor::save_figure_image(
        markdown.path(),
        "detail.pdf",
        6,
        "../../../Figure 7: Birdsmouth joint",
        b"image",
    )
    .expect("figure image should be saved");

    assert_eq!(
        link,
        "images/detail_pdf/figure-7-birdsmouth-joint-page-6.jpg"
    );
    assert!(markdown.path().join(link).is_file());
}
