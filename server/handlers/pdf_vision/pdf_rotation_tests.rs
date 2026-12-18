//! Rotating a rendered page upright before vision reads it.
//!
//! Page 19 of BSI_PD_6705-3 draws its NDT table at a quarter turn with /Rotate
//! 0, so the render is sideways and the model shredded the last row. Turning
//! the render 90 degrees clockwise read all 11 rows cell for cell. These pin
//! the clockwise turn on a real JPEG (dimensions swap at a quarter turn) and
//! the no-op / failure paths that must never eat a page.

use std::io::Cursor;

use image::{DynamicImage, ImageFormat, RgbaImage};

use super::PdfVisionProcessor;

/// A real 40x100 JPEG: taller than wide, so a quarter turn swaps to 100x40.
fn tall_jpeg() -> Vec<u8> {
    let img = DynamicImage::ImageRgba8(RgbaImage::new(40, 100));
    let mut buf = Vec::new();
    img.write_to(&mut Cursor::new(&mut buf), ImageFormat::Jpeg)
        .unwrap();
    buf
}

fn dimensions(bytes: &[u8]) -> (u32, u32) {
    image::ImageReader::new(Cursor::new(bytes))
        .with_guessed_format()
        .unwrap()
        .into_dimensions()
        .unwrap()
}

#[test]
fn a_quarter_turn_swaps_the_page_dimensions() {
    let bytes = tall_jpeg();
    assert_eq!(dimensions(&bytes), (40, 100));

    let turned = PdfVisionProcessor::upright_page_image(&bytes, 90, 19);
    assert_eq!(dimensions(&turned), (100, 40));
}

#[test]
fn three_quarter_turns_also_swap_the_dimensions() {
    let bytes = tall_jpeg();
    let turned = PdfVisionProcessor::upright_page_image(&bytes, 270, 19);
    assert_eq!(dimensions(&turned), (100, 40));
}

#[test]
fn a_half_turn_keeps_the_dimensions() {
    let bytes = tall_jpeg();
    let turned = PdfVisionProcessor::upright_page_image(&bytes, 180, 19);
    assert_eq!(dimensions(&turned), (40, 100));
}

#[test]
fn an_upright_page_is_returned_byte_identical() {
    // No re-encode when nothing turns: the render reaches vision untouched.
    let bytes = tall_jpeg();
    assert_eq!(PdfVisionProcessor::upright_page_image(&bytes, 0, 19), bytes);
}

#[test]
fn an_undecodable_page_is_returned_unchanged_not_dropped() {
    // A failure to rotate must not eat the page: it still reaches vision.
    let bytes = b"not an image".to_vec();
    assert_eq!(
        PdfVisionProcessor::upright_page_image(&bytes, 90, 19),
        bytes
    );
}
