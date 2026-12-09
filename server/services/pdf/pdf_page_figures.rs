// services/pdf/pdf_page_figures.rs - reading an embedded figure at the
// resolution it was embedded with.
//
// The pipeline renders every page at 72 DPI, and a figure on that page gets
// whatever share of those pixels its box covers. Figures are routinely
// embedded far denser than that: the Appendix A floor plans in
// `Smoke-Ventilation-System-Shaft-Analysis.pdf` are 2325x1300 samples drawn
// into 760x425 points, 220 ppi, and their text layer is header and footer
// only, so every dimension on them exists only as pixels. #274 measured it on
// the primary vision model: 16 of 44 callouts read off the page render, 44 of
// 44 off the same figure re-rendered alone at its native resolution.
//
// A figure is re-rendered from its box rather than extracted from the file.
// On the primary model the re-render beat the raw XObject (44 vs 37 of 44),
// it needs no decoder for each image filter, and it draws whatever vector
// annotation was laid over the raster, which extraction would drop.
use crate::services::pdf::pdf_page_graphics::{MIN_IMAGE_BPP, PageLayout, PlacedImage};
use base64::{Engine as _, engine::general_purpose};
use log::warn;
use pdf2image::{Crop, DPI, PDF, Pages, RenderOptionsBuilder};
use std::io::Cursor;

/// Provider long edge ceiling, in pixels. Anything past it is resized away
/// before the model reads it, so detail past this edge is not worth paying
/// for. Same value the sheet tiles use.
pub const PROVIDER_LONG_EDGE_CEILING_PX: u32 = 1500;

/// Share of the page a figure must cover to be read on its own.
///
/// The floor that keeps letterhead out. On the 14-document corpus, dense
/// images that would gain detail from a re-render split by page share into
/// 91 under 1% (logos: the Smoke-Vent letterhead is 395x208 samples at
/// 332 ppi and passes every other test at 0.8%), 46 at 1-3% (product
/// thumbnails, certification marks, QR codes), and 430 at 3% and above,
/// where the software screenshots and product photographs start - the
/// Smoke-Vent p11 Hevacomp screenshots sit at 4.9%. It is the same share at
/// which `is_visual` calls a page a figure.
pub const FIGURE_MIN_PAGE_FRACTION: f64 = 0.03;

/// How much more detail a figure must be able to deliver than the page
/// render already gives it before a second vision call is worth paying for.
/// Measured on the long edge, with the figure capped at the provider ceiling,
/// since detail past the ceiling is resized away before it is read.
pub const FIGURE_MIN_DETAIL_GAIN: f64 = 1.5;

/// A figure's box, in pixels on the page rendered at `dpi`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FigureCrop {
    pub dpi: u32,
    pub x: u32,
    pub y: u32,
    pub width: u32,
    pub height: u32,
}

/// Pixel size of a `data:image/...;base64,` URL, read from the image header
/// alone. `None` for anything that is not a decodable image URL, which the
/// caller treats as "do not re-read figures": the page render still stands.
pub fn data_url_dimensions(data_url: &str) -> Option<(u32, u32)> {
    let (_, encoded) = data_url.split_once(";base64,")?;
    let bytes = general_purpose::STANDARD.decode(encoded).ok()?;
    image::ImageReader::new(Cursor::new(bytes))
        .with_guessed_format()
        .ok()?
        .into_dimensions()
        .ok()
}

/// Should this image be read on its own, and if so, from which crop?
///
/// `page_long_edge_px` is the long edge of the page image the model is sent
/// today, so the gain is measured against what is actually being read.
/// `None` for anything that would not repay the call: sparse samples, a
/// small box, or a figure the page render already shows at close to its
/// native detail.
pub fn figure_crop(
    image: &PlacedImage,
    layout: &PageLayout,
    page_long_edge_px: u32,
) -> Option<FigureCrop> {
    let page_area = layout.width * layout.height;
    let page_long_pt = layout.width.max(layout.height);
    let long_pt = image.width.max(image.height);
    if page_area <= 0.0 || page_long_pt <= 0.0 || long_pt <= 0.0 {
        return None;
    }
    if image.bpp < MIN_IMAGE_BPP {
        return None;
    }
    if image.width * image.height / page_area < FIGURE_MIN_PAGE_FRACTION {
        return None;
    }

    let shown_px = long_pt * f64::from(page_long_edge_px) / page_long_pt;
    let native_px = f64::from(image.pixel_width.max(image.pixel_height));
    let target_px = native_px.min(f64::from(PROVIDER_LONG_EDGE_CEILING_PX));
    if target_px < shown_px * FIGURE_MIN_DETAIL_GAIN {
        return None;
    }

    // Floored so the crop's long edge never lands past the ceiling.
    let dpi = (target_px / long_pt * 72.0).floor();
    let scale = dpi / 72.0;
    let x = (image.x * scale).floor();
    let y = (image.y * scale).floor();
    Some(FigureCrop {
        dpi: dpi as u32,
        x: x as u32,
        y: y as u32,
        width: (((image.x + image.width) * scale).floor() - x).max(1.0) as u32,
        height: (((image.y + image.height) * scale).floor() - y).max(1.0) as u32,
    })
}

/// Every figure on a page worth reading on its own, in content-stream order.
pub fn figures_to_read(layout: &PageLayout, page_long_edge_px: u32) -> Vec<FigureCrop> {
    layout
        .images
        .iter()
        .filter_map(|image| figure_crop(image, layout, page_long_edge_px))
        .collect()
}

/// `figures_to_read`, asked of the page image the pipeline already rendered.
///
/// A page image whose size cannot be read has its figures left to the page
/// render, and says so when there were figures to lose: a page that quietly
/// stopped being eligible would look exactly like a page that never was.
pub fn page_figures_to_read(page_image: &str, layout: &PageLayout) -> Vec<FigureCrop> {
    if layout.images.is_empty() {
        return Vec::new();
    }
    match data_url_dimensions(page_image) {
        Some((width, height)) => figures_to_read(layout, width.max(height)),
        None => {
            warn!("[PDF Figures] Page image size unreadable, embedded figures not re-read");
            Vec::new()
        }
    }
}

/// Render one figure's box as a PNG data URL.
///
/// `-cropbox` is passed with the crop, so the pixel box is taken on the crop
/// box with `/Rotate` applied - the same space `PageLayout` is measured in.
///
/// Blocking: `pdf2image` runs `pdftoppm` as a child process and waits on it.
/// Call it from `spawn_blocking`.
pub fn render_figure(
    pdf_bytes: &[u8],
    page_number: u32,
    crop: FigureCrop,
) -> anyhow::Result<String> {
    let pdf = PDF::from_bytes(pdf_bytes.to_vec())
        .map_err(|e| anyhow::anyhow!("Failed to open PDF for a figure: {}", e))?;
    let options = RenderOptionsBuilder::default()
        .resolution(DPI::Uniform(crop.dpi))
        .crop(Crop::from_top_left(
            crop.width,
            crop.height,
            (crop.x, crop.y),
        ))
        .build()
        .map_err(|e| anyhow::anyhow!("Failed to build figure options: {}", e))?;
    let figure = pdf
        .render(Pages::Single(page_number), options)
        .map_err(|e| anyhow::anyhow!("Failed to render a figure on page {page_number}: {e}"))?
        .into_iter()
        .next()
        .ok_or_else(|| {
            anyhow::anyhow!("Page {page_number} rendered no figure image")
        })?;
    let mut png = Cursor::new(Vec::new());
    figure
        .write_to(&mut png, image::ImageFormat::Png)
        .map_err(|e| anyhow::anyhow!("Failed to encode figure: {}", e))?;
    Ok(format!(
        "data:image/png;base64,{}",
        general_purpose::STANDARD.encode(png.into_inner())
    ))
}
