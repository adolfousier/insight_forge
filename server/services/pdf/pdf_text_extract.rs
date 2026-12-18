// services/pdf/pdf_text_extract.rs - layout-preserving extraction of a PDF's text layer.
//
// The assessment path rasterises every page at 72 DPI and asks a vision model
// to read it. Dimensions, title blocks and schedule rows that sit in the file
// as exact, addressable text are therefore re-read off a low-resolution image.
// This module reads them straight out of the file instead.
//
// `pdf_extract::extract_text_from_mem` is not usable for that. Its writer emits
// a newline only when the pen moves left AND down, and a space only on a small
// forward jump, so on a CAD sheet - where consecutive text operators land
// anywhere - a whole column of dimension callouts arrives as one fused token
// ("...44753075headroom5845"). Feeding that to a model does not remove the
// digit-corruption risk, it relocates it: the model then has to guess digit
// boundaries. So we drive the crate's `OutputDev` seam ourselves and do the
// layout reconstruction here.
//
// Five properties do the work, and each one was added because its absence
// produced visible corruption on the real corpus:
//
//   1. The baseline direction comes from the text-rendering matrix, not the
//      page axis. Without it, rotated title-block text is shredded into one
//      character per line.
//   2. Lines are grouped by a font-size-compatible neighbourhood, not by a
//      band index scaled by each glyph's own font size. Without it, a
//      large-font watermark interleaves with body text character by character
//      ("IaNndF teOchRnicMalA suTbImOissNion").
//   3. Runs that flow forward in drawing order stay welded into one segment,
//      and only whole segments are re-ordered by position. Real documents
//      place columns that overlap: one register page puts the "O" of
//      "Organisation" 3pt to the LEFT of the final "n" of "Revision", which a
//      glyph sort renders "RevisioOnrganisation" and a run sort renders
//      "Revisio O n rganisation", because kerning splits both words across
//      several show-text operations.
//   4. A space is inserted on an along-axis gap, and always at a segment
//      boundary - a backwards jump is a new column, not kerning.
//   5. A large vertical gap between lines becomes a blank line. Ordinary
//      wrapped lines stay in one paragraph, while separate paragraphs keep
//      the boundary that citation identity depends on.
//
// `pdf_extract` panics on malformed font programs, so nothing here may be
// called in-process on an untrusted upload. Go through
// `services::pdf::pdf_text_sandbox`, which runs this module in a child process
// and turns an abort, a hang or a blow-up into a "fall back to the raster
// path" answer instead of a dead API.

use crate::services::pdf::pdf_text_structure::{
    Cell, LaidOutLine, PARAGRAPH_GAP_RATIO, document_body_font_size, markdown_with_body,
};
use anyhow::{Result, anyhow};
use log::warn;
use pdf_extract::{Document, MediaBox, OutputDev, OutputError, Transform};
use serde::{Deserialize, Serialize};
use std::borrow::Cow;

/// Width of a rotation bucket, in degrees. Glyphs whose baselines point in
/// different directions never share a line.
const ROTATION_BUCKET_DEGREES: f64 = 15.0;

/// Two runs may share a line only if their font sizes are within this ratio.
/// This is what keeps a watermark off a body-text baseline; it is deliberately
/// loose enough that a heading and its inline superscript stay together.
const LINE_FONT_SIZE_RATIO: f64 = 1.5;

/// Cross-axis distance, as a fraction of the SMALLER of the two font sizes,
/// within which a run joins an existing line.
const LINE_CROSS_TOLERANCE: f64 = 0.5;

/// Along-axis gap, as a fraction of the font size, that becomes a space.
const WORD_GAP_RATIO: f64 = 0.25;

/// Along-axis gap, as a fraction of the font size, that separates two cells of
/// a table row rather than two words of one cell.
///
/// Six times `WORD_GAP_RATIO`, so a cell boundary is always already a word
/// boundary and splitting on it can never weld two words or cut one in half.
const CELL_GAP_RATIO: f64 = 1.5;

/// How far behind the previous run a new run may start and still be treated as
/// kerning rather than a column boundary, as a fraction of the font size.
const RUN_OVERLAP_TOLERANCE: f64 = 0.15;

/// Font size floor, in points, so a degenerate text matrix cannot collapse the
/// tolerances above to zero and put every run on its own line.
const MIN_FONT_SIZE: f64 = 0.5;

/// One positioned glyph, already projected onto its own baseline axes.
///
/// `along` runs with the baseline and `cross` perpendicular to it, so a
/// callout rotated 90 degrees on a drawing sheet is laid out in its own frame
/// rather than being smeared across the page's.
#[derive(Debug, Clone)]
pub struct Glyph {
    /// Index of the show-text operation this glyph came from. Glyphs sharing a
    /// run are emitted in order and are never interleaved with another run.
    pub run: usize,
    pub along: f64,
    pub cross: f64,
    /// Advance width of this glyph in page points.
    pub advance: f64,
    pub font_size: f64,
    /// Baseline direction quantised into `ROTATION_BUCKET_DEGREES` buckets.
    pub rotation_bucket: i64,
    pub text: String,
}

/// The text layer of one page, keyed by the page number `lopdf` reports.
///
/// Serialisable because it is the payload the extraction child hands back to
/// the server over a pipe (see `pdf_text_sandbox`).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PageText {
    pub page_number: u32,
    pub text: String,
    /// Clockwise degrees (0, 90, 180, 270) to rotate this page's render so the
    /// text carrying most of its characters reads upright. 0 for an upright
    /// page. See [`dominant_rotation`].
    pub rotation: u16,
}

/// Collects positioned glyphs for a single page.
#[derive(Default)]
struct GlyphCollector {
    glyphs: Vec<Glyph>,
    page_height: f64,
    run: usize,
}

impl OutputDev for GlyphCollector {
    fn begin_page(
        &mut self,
        _page_num: u32,
        media_box: &MediaBox,
        _art_box: Option<(f64, f64, f64, f64)>,
    ) -> Result<(), OutputError> {
        self.page_height = media_box.ury - media_box.lly;
        Ok(())
    }

    fn end_page(&mut self) -> Result<(), OutputError> {
        Ok(())
    }

    fn output_character(
        &mut self,
        trm: &Transform,
        width: f64,
        _spacing: f64,
        font_size: f64,
        text: &str,
    ) -> Result<(), OutputError> {
        // The text-rendering matrix carries both the font scale and any
        // rotation. Take the scale from its determinant so `font_size` is
        // expressed in page points.
        let scale = (trm.m11 * trm.m22 - trm.m12 * trm.m21).abs().sqrt();
        let font_size = (font_size * scale).max(MIN_FONT_SIZE);

        // PDF y grows upward; flip it so `cross` increases down the page and
        // lines come out in reading order.
        let x = trm.m31;
        let y = self.page_height - trm.m32;

        // Baseline direction, not the page axis. This is property (1).
        let (bx, by) = (trm.m11, -trm.m12);
        let norm = (bx * bx + by * by).sqrt();
        let (ux, uy) = if norm > f64::EPSILON {
            (bx / norm, by / norm)
        } else {
            (1.0, 0.0)
        };

        self.glyphs.push(Glyph {
            run: self.run,
            along: x * ux + y * uy,
            cross: -x * uy + y * ux,
            advance: width * font_size,
            font_size,
            rotation_bucket: (uy.atan2(ux).to_degrees() / ROTATION_BUCKET_DEGREES).round() as i64,
            text: text.to_string(),
        });
        Ok(())
    }

    fn begin_word(&mut self) -> Result<(), OutputError> {
        self.run += 1;
        Ok(())
    }

    fn end_word(&mut self) -> Result<(), OutputError> {
        Ok(())
    }

    fn end_line(&mut self) -> Result<(), OutputError> {
        Ok(())
    }
}

/// A contiguous show-text run. Kerning splits one visual word across several
/// of these, so a run is NOT the unit that gets re-ordered; a segment is.
struct Run {
    rotation_bucket: i64,
    cross: f64,
    font_size: f64,
    start: f64,
    end: f64,
    glyphs: Vec<Glyph>,
}

/// A line under construction: its anchor position and the font size that
/// decides which later runs are allowed to join it.
struct Line {
    cross: f64,
    font_size: f64,
    runs: Vec<Run>,
}

fn group_into_runs(glyphs: Vec<Glyph>) -> Vec<Run> {
    let mut runs: Vec<Run> = Vec::new();
    for glyph in glyphs {
        match runs.last_mut() {
            Some(run) if run.glyphs[0].run == glyph.run => {
                run.font_size = run.font_size.max(glyph.font_size);
                run.start = run.start.min(glyph.along);
                run.end = run.end.max(glyph.along + glyph.advance);
                run.glyphs.push(glyph);
            }
            _ => runs.push(Run {
                rotation_bucket: glyph.rotation_bucket,
                cross: glyph.cross,
                font_size: glyph.font_size,
                start: glyph.along,
                end: glyph.along + glyph.advance,
                glyphs: vec![glyph],
            }),
        }
    }
    runs
}

/// The page's lines, each with the geometry that decides what kind of line it
/// is.
///
/// Exposed so tests can drive the layout rules directly, without needing a PDF
/// that produces the exact glyph geometry under test.
pub fn layout_lines(glyphs: Vec<Glyph>) -> Vec<LaidOutLine> {
    if glyphs.is_empty() {
        return Vec::new();
    }

    let mut runs = group_into_runs(glyphs);

    // Rotation buckets first, largest first, so the body text of a drawing
    // sheet precedes its rotated title block instead of being interleaved with
    // it. Ties break on the bucket index so the output is deterministic.
    let mut buckets: Vec<i64> = runs.iter().map(|r| r.rotation_bucket).collect();
    buckets.sort_unstable();
    buckets.dedup();
    let mut ordered_buckets: Vec<(usize, i64)> = buckets
        .iter()
        .map(|bucket| {
            let weight = runs
                .iter()
                .filter(|r| r.rotation_bucket == *bucket)
                .map(|r| r.glyphs.len())
                .sum();
            (weight, *bucket)
        })
        .collect();
    ordered_buckets.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));

    // Cross-ascending, so lines are created in reading order and the search
    // below only ever has to look backwards.
    runs.sort_by(|a, b| {
        a.cross
            .partial_cmp(&b.cross)
            .unwrap_or(std::cmp::Ordering::Equal)
    });

    let mut laid_out: Vec<LaidOutLine> = Vec::new();
    for (_, bucket) in ordered_buckets {
        let mut lines: Vec<Line> = Vec::new();

        for run in runs.iter_mut().filter(|r| r.rotation_bucket == bucket) {
            let mut best: Option<(usize, f64)> = None;
            for (index, line) in lines.iter().enumerate().rev() {
                let distance = (run.cross - line.cross).abs();
                // Tolerance can never exceed half this run's font size, so once
                // we are past that the remaining (lower-cross) lines are all
                // out of reach.
                if distance > LINE_CROSS_TOLERANCE * run.font_size {
                    break;
                }
                // Property (2): compatible size, not just compatible position.
                let ratio = run.font_size.max(line.font_size) / run.font_size.min(line.font_size);
                if ratio > LINE_FONT_SIZE_RATIO {
                    continue;
                }
                if distance > LINE_CROSS_TOLERANCE * run.font_size.min(line.font_size) {
                    continue;
                }
                if best.is_none_or(|(_, best_distance)| distance < best_distance) {
                    best = Some((index, distance));
                }
            }

            let taken = Run {
                rotation_bucket: run.rotation_bucket,
                cross: run.cross,
                font_size: run.font_size,
                start: run.start,
                end: run.end,
                glyphs: std::mem::take(&mut run.glyphs),
            };
            match best {
                Some((index, _)) => lines[index].runs.push(taken),
                None => lines.push(Line {
                    cross: taken.cross,
                    font_size: taken.font_size,
                    runs: vec![taken],
                }),
            }
        }

        let mut previous_line: Option<(f64, f64)> = None;
        for line in &mut lines {
            let blank_before = previous_line.is_some_and(|(previous_cross, previous_font_size)| {
                line.cross - previous_cross
                    > PARAGRAPH_GAP_RATIO * line.font_size.min(previous_font_size)
            });
            let (text, cells) = render_line(&mut line.runs);
            laid_out.push(LaidOutLine {
                font_size: dominant_font_size(&line.runs),
                text,
                cross: line.cross,
                blank_before,
                cells,
            });
            previous_line = Some((line.cross, line.font_size));
        }
    }

    laid_out
}

/// The font size carrying most of a line's characters.
///
/// A heading's baseline often also carries a page number set at body size, and
/// taking the first or the largest run would let that page number decide
/// whether the line is a heading.
fn dominant_font_size(runs: &[Run]) -> f64 {
    let mut buckets: Vec<(i64, usize)> = Vec::new();
    for run in runs {
        let chars: usize = run
            .glyphs
            .iter()
            .map(|glyph| glyph.text.trim().chars().count())
            .sum();
        let key = (run.font_size * 10.0).round() as i64;
        match buckets.iter_mut().find(|(size, _)| *size == key) {
            Some((_, total)) => *total += chars,
            None => buckets.push((key, chars)),
        }
    }
    buckets
        .into_iter()
        .max_by(|a, b| a.1.cmp(&b.1).then(b.0.cmp(&a.0)))
        .map(|(size, _)| size as f64 / 10.0)
        .unwrap_or(0.0)
}

/// Order one line's content along its own baseline, insert spaces on gaps, and
/// report where the column boundaries fell.
///
/// Runs are first welded into segments in DRAWING order - a segment ends only
/// where the pen jumps backwards - and then the segments, not the runs, are
/// sorted by position. Property (3).
fn render_line(runs: &mut [Run]) -> (String, Vec<Cell>) {
    runs.sort_by_key(|run| run.glyphs[0].run);

    let mut segments: Vec<Vec<&Run>> = Vec::new();
    let mut pen = f64::NEG_INFINITY;
    for run in runs.iter() {
        let backwards = pen.is_finite() && run.start < pen - RUN_OVERLAP_TOLERANCE * run.font_size;
        if segments.is_empty() || backwards {
            segments.push(Vec::new());
        }
        segments
            .last_mut()
            .expect("a segment was just pushed if none existed")
            .push(run);
        pen = run.end;
    }
    segments.sort_by(|a, b| {
        a[0].start
            .partial_cmp(&b[0].start)
            .unwrap_or(std::cmp::Ordering::Equal)
    });

    let mut out = String::new();
    // A cell open at `out.len()`, holding the x range it has covered so far.
    let mut open_cell: Option<(f64, f64, usize)> = None;
    let mut cells: Vec<Cell> = Vec::new();
    let mut pen = f64::NEG_INFINITY;
    for (index, segment) in segments.iter().enumerate() {
        let mut first_in_segment = index > 0;
        for run in segment.iter() {
            for glyph in run.glyphs.iter() {
                // Property (4). Only ever adds a separator; it never removes
                // one the document itself encoded.
                let gap = glyph.along - pen;
                let separated =
                    first_in_segment || (pen.is_finite() && gap > WORD_GAP_RATIO * glyph.font_size);
                let new_cell =
                    first_in_segment || (pen.is_finite() && gap > CELL_GAP_RATIO * glyph.font_size);

                if new_cell && let Some((start, end, start_byte)) = open_cell.take() {
                    cells.push(Cell {
                        start,
                        end,
                        text: out[start_byte..].to_string(),
                    });
                }

                if separated
                    && !out.is_empty()
                    && !out.ends_with(char::is_whitespace)
                    && !glyph.text.starts_with(char::is_whitespace)
                {
                    out.push(' ');
                }
                let advance = glyph.along + glyph.advance;
                match open_cell.as_mut() {
                    Some((_, end, _)) => *end = advance,
                    None => open_cell = Some((glyph.along, advance, out.len())),
                }
                out.push_str(&glyph.text);
                pen = advance;
                first_in_segment = false;
            }
        }
    }
    if let Some((start, end, start_byte)) = open_cell {
        cells.push(Cell {
            start,
            end,
            text: out[start_byte..].to_string(),
        });
    }

    (out.trim_end().to_string(), cells)
}

/// Strip control characters from a finalized text layer, at the boundary
/// before block assembly. Tab and newline are the only controls legitimate
/// in scraped markdown; every other C0, DEL and C1 control goes.
///
/// The NUL this removes is traced, not masked. `pdf_extract`'s simple-font
/// `decode_char` falls back to `to_utf8(encoding, ..)` for a code with no
/// ToUnicode entry. Its encoding table stores `0` for any glyph name it
/// cannot resolve (`encoding_to_unicode_table`), and `to_utf8` renders that
/// `0` sentinel as a literal U+0000 rather than dropping it. The NUL rides
/// `output_character` -> `Glyph.text` -> `render_line` into the page text.
/// Poppler maps unmapped glyphs to nothing, so `pdftotext` emits none on the
/// same files. The crate is a dependency we do not patch; this guard
/// neutralizes its sentinel at the text-layer boundary. 709 NUL bytes across
/// 9 files in the Dec 10-11 hybrid set came from here (#6).
///
/// The distributor licence notice's punctuation tail is stripped at the same
/// door ([`without_punctuation_tail`]), and the InDesign production slug with
/// it ([`without_production_slug`]). The font's ligature glyphs and exotic
/// spaces are folded back to plain letters and spaces here too
/// ([`normalize_ligatures_and_spaces`]), before either stripper reads a line.
pub(crate) fn sanitize_text_layer(mut text: String) -> String {
    text.retain(|c| !c.is_control() || c == '\t' || c == '\n');
    let text = match normalize_ligatures_and_spaces(&text) {
        Cow::Borrowed(_) => text,
        Cow::Owned(folded) => folded,
    };
    let text = match without_punctuation_tail(&text) {
        Cow::Borrowed(_) => text,
        Cow::Owned(stripped) => stripped,
    };
    match without_production_slug(&text) {
        Cow::Borrowed(_) => text,
        Cow::Owned(stripped) => stripped,
    }
}

/// The text with the font's ligature glyphs and exotic spaces folded back to
/// the letters and spaces they stand for.
///
/// Both classes reach the reader looking like normal text and break a search
/// of it. A grep for `refined` does not match `reﬁned`, and a grep for
/// `BS 8298` does not match the same two words joined by an EM SPACE. Measured
/// on the 1,417 delivered markdown files under `server/data/scrape_content`,
/// 358 of them affected:
///
/// * 1,666 ligature glyphs: U+FB01 `ﬁ` 1,571 and U+FB02 `ﬂ` 95. Page 25 of
///   BS_8298-3 carries 5 of them, in `reﬁned`, `ﬁnd` and `beneﬁt`.
/// * 1,187,030 exotic spaces: EM SPACE 1,177,402, IDEOGRAPHIC SPACE 9,171,
///   EN SPACE 301, NARROW NO-BREAK SPACE 129, NO-BREAK SPACE 19, THIN SPACE 8.
///   Most come from vision, which indents a transcription with EM SPACE:
///   `part-a-latest/raw_html/BS_8298-4.md` alone holds 127,049.
///
/// Three deliberate limits:
///
/// * Not NFKC. A whole-text compatibility fold would also flatten `m²` to
///   `m2` and every superscript and fraction the standards carry. Only the
///   two classes above are touched.
/// * Not `char::is_whitespace`. That property includes U+2028 LINE SEPARATOR
///   and U+2029 PARAGRAPH SEPARATOR, and folding those to a space would join
///   two lines into one. The space set is the Zs category written out, so a
///   line break is never turned into a space.
/// * Not `œ`, `æ` or `ĳ`. Those are letters in French, Danish and Dutch, not
///   presentation forms. Only U+FB00..U+FB06 are, and they exist solely to
///   carry a font's joined glyph.
///
/// Tab is left alone. It is layout the markdown keeps, and it renders as a
/// space already.
pub(crate) fn normalize_ligatures_and_spaces(text: &str) -> Cow<'_, str> {
    if !text.chars().any(needs_typographic_fold) {
        return Cow::Borrowed(text);
    }
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        match ligature_letters(c) {
            Some(letters) => out.push_str(letters),
            None => out.push(if is_exotic_space(c) { ' ' } else { c }),
        }
    }
    Cow::Owned(out)
}

/// Whether one character is a ligature glyph or an exotic space.
fn needs_typographic_fold(c: char) -> bool {
    ligature_letters(c).is_some() || is_exotic_space(c)
}

/// The letters a ligature presentation form stands for, or `None`.
///
/// U+FB05 and U+FB06 are the long-s forms `ﬅ` and `ﬆ`. Both fold to `st`,
/// which is what a reader searches for. The long s is not a letter modern
/// text uses.
fn ligature_letters(c: char) -> Option<&'static str> {
    match c {
        '\u{fb00}' => Some("ff"),
        '\u{fb01}' => Some("fi"),
        '\u{fb02}' => Some("fl"),
        '\u{fb03}' => Some("ffi"),
        '\u{fb04}' => Some("ffl"),
        '\u{fb05}' | '\u{fb06}' => Some("st"),
        _ => None,
    }
}

/// Whether one character is a Unicode space separator (category Zs) other
/// than U+0020. Written out rather than derived from a whitespace property,
/// so U+2028 and U+2029 stay line breaks. See
/// [`normalize_ligatures_and_spaces`].
fn is_exotic_space(c: char) -> bool {
    matches!(
        c,
        '\u{00a0}' | '\u{1680}' | '\u{2000}'..='\u{200a}' | '\u{202f}' | '\u{205f}' | '\u{3000}'
    )
}

/// The text layer with the InDesign production slug removed.
///
/// The slug is printing-house metadata printed outside the trim box:
/// `WB9423_BSI_StandardColCov_noK_AW:BSI FRONT COVERS  5/9/08  12:55  Page 1`.
/// It names the job file, the cover stock, and the date and time the sheet was
/// made. None of it is the standard's text, and it reaches the reader on the
/// cover of every document that carries it: 10 lines across the delivered
/// corpora, 2 of them in `part-a-hybrid-1218`.
///
/// Three terms together, so a real reference is not eaten: a job token with an
/// underscore and no space before the first colon, a `Page <number>` suffix,
/// and a `m/d/yy h:mm` timestamp between them. `BSI_EN_1993:Annex Page 12` has
/// no timestamp and stays.
fn without_production_slug(text: &str) -> Cow<'_, str> {
    if !text.lines().any(is_production_slug) {
        return Cow::Borrowed(text);
    }
    let mut out = String::with_capacity(text.len());
    for line in text.split_inclusive('\n') {
        let bare = line.strip_suffix('\n').unwrap_or(line);
        if !is_production_slug(bare) {
            out.push_str(line);
        }
    }
    Cow::Owned(out)
}

/// Whether one line is a production slug. See [`without_production_slug`].
fn is_production_slug(line: &str) -> bool {
    let line = line.trim();
    let Some((job, rest)) = line.split_once(':') else {
        return false;
    };
    if job.is_empty() || !job.contains('_') || job.chars().any(char::is_whitespace) {
        return false;
    }
    let Some((head, page)) = rest.trim_end().rsplit_once(" Page ") else {
        return false;
    };
    if page.is_empty() || !page.chars().all(|c| c.is_ascii_digit()) {
        return false;
    }
    let Some((before_clock, clock)) = head.trim_end().rsplit_once(' ') else {
        return false;
    };
    let Some((_, date)) = before_clock.trim_end().rsplit_once(' ') else {
        return false;
    };
    is_slug_date(date) && is_slug_clock(clock)
}

/// `h:mm` or `hh:mm`, as the slug prints the time the sheet was made.
fn is_slug_clock(text: &str) -> bool {
    let Some((hours, minutes)) = text.split_once(':') else {
        return false;
    };
    !hours.is_empty()
        && hours.len() <= 2
        && minutes.len() == 2
        && hours.chars().all(|c| c.is_ascii_digit())
        && minutes.chars().all(|c| c.is_ascii_digit())
}

/// `m/d/yy`, as the slug prints the date the sheet was made.
fn is_slug_date(text: &str) -> bool {
    let parts: Vec<&str> = text.split('/').collect();
    parts.len() == 3
        && parts
            .iter()
            .all(|p| !p.is_empty() && p.len() <= 4 && p.chars().all(|c| c.is_ascii_digit()))
}

/// The shortest punctuation run that is stripped. Every measured licence tail
/// is 50, 54 or 55 characters; six is a conservative floor, not a tuned one.
const PUNCTUATION_TAIL_MIN_RUN: usize = 6;

/// A run must mix all three tail characters: backtick, comma and hyphen.
const PUNCTUATION_TAIL_CLASSES: u8 = 0b111;

/// The class bit of a tail character, or 0 for every other character.
fn punctuation_tail_class(c: char) -> u8 {
    match c {
        '`' => 0b001,
        ',' => 0b010,
        '-' => 0b100,
        _ => 0,
    }
}

/// The text layer with the licence notice's punctuation tail removed.
///
/// The tail is a font-map artefact riding on the end of the distributor
/// licence sentence. On page 1 of BSI_PD_6705-3 it is 55 characters, 25
/// backticks, 23 commas and 7 hyphens, and not one alphabetic character. The
/// exact 55-character string is a fixture in this module's tests.
/// That file carries 28 such runs; the delivered corpus carries 6,750 across
/// 170 files, every one on a line that names the licence.
///
/// No readability term can see it. The token and character rates count
/// alphabetic characters only, and `unreadable_char_count` counts controls,
/// U+FFFD and private use. Backtick, comma and hyphen are none of those, so
/// the tail is invisible to the score and only ever reaches the reader. This
/// is a delivered-text fix, not a scoring fix.
///
/// All three classes must be present, and that is measured, not taste. A run
/// of six or more drawn only from these characters is not always noise: the
/// same corpus holds 4,630 pure-hyphen runs, 4,029 of them markdown table
/// rules, 112 horizontal rules or setext underlines, and the rest table rows
/// and figure-caption leader lines. Stripping on length alone would delete
/// every one of them. A pure-backtick run is a long code fence. Requiring the
/// mixture leaves all 4,630 intact and still removes all 6,750 tails.
///
/// 36 further runs mix only comma and hyphen. They are figure hatching inside
/// lines a broken font map already garbled, a different defect, and they are
/// left alone. A tail that ever drops one of the three classes survives this
/// rule; none is present in the corpus today.
fn without_punctuation_tail(text: &str) -> Cow<'_, str> {
    // Every measured tail carries a backtick. A page with none cannot have one.
    if !text.contains('`') {
        return Cow::Borrowed(text);
    }
    let mut out = String::with_capacity(text.len());
    let mut run_start: Option<usize> = None;
    let mut classes: u8 = 0;
    let mut stripped = false;
    for c in text.chars() {
        let bit = punctuation_tail_class(c);
        if bit != 0 {
            if run_start.is_none() {
                run_start = Some(out.len());
                classes = 0;
            }
            classes |= bit;
            out.push(c);
            continue;
        }
        if let Some(start) = run_start.take() {
            stripped |= drop_punctuation_tail(&mut out, start, classes);
        }
        out.push(c);
    }
    if let Some(start) = run_start {
        stripped |= drop_punctuation_tail(&mut out, start, classes);
    }
    if stripped {
        Cow::Owned(out)
    } else {
        Cow::Borrowed(text)
    }
}

/// Drop the run that just ended when it is a licence tail, and the space it
/// was separated from the sentence by. Returns whether anything was dropped.
///
/// `start` is the byte offset in `out` where the run began. Every tail
/// character is ASCII, so that offset is a run length in characters too.
fn drop_punctuation_tail(out: &mut String, start: usize, classes: u8) -> bool {
    if classes != PUNCTUATION_TAIL_CLASSES || out.len() - start < PUNCTUATION_TAIL_MIN_RUN {
        return false;
    }
    out.truncate(start);
    let kept = out.trim_end_matches([' ', '\t']).len();
    out.truncate(kept);
    true
}

/// Extract the text layer of every page, in the page order `lopdf` reports.
///
/// A page whose content stream cannot be processed yields an empty string
/// rather than being dropped: page numbers here must stay aligned with the
/// `page-{n}.png` files the raster path produces, or a caller cannot pair the
/// two representations of the same page.
pub fn extract_page_text(pdf_bytes: &[u8]) -> Result<Vec<PageText>> {
    let document = Document::load_mem(pdf_bytes)
        .map_err(|e| anyhow!("Failed to parse PDF for text extraction: {}", e))?;

    let page_numbers: Vec<u32> = document.get_pages().keys().copied().collect();
    let mut laid_out_pages = Vec::with_capacity(page_numbers.len());
    let mut rotations = Vec::with_capacity(page_numbers.len());

    for &page_number in &page_numbers {
        let mut collector = GlyphCollector::default();
        let outcome = pdf_extract::output_doc_page(&document, &mut collector, page_number);
        // Read the draw direction before the glyphs move into the layout pass.
        let rotation = dominant_rotation(&collector.glyphs);
        let lines = match outcome {
            Ok(()) => layout_lines(std::mem::take(&mut collector.glyphs)),
            Err(e) => {
                warn!(
                    "[PDF Text] Page {} could not be processed, treating as image-only: {}",
                    page_number, e
                );
                Vec::new()
            }
        };
        laid_out_pages.push(lines);
        rotations.push(rotation);
    }

    let body = document_body_font_size(&laid_out_pages);
    let pages = page_numbers
        .into_iter()
        .zip(laid_out_pages)
        .zip(rotations)
        .map(|((page_number, lines), rotation)| PageText {
            page_number,
            text: sanitize_text_layer(markdown_with_body(&lines, body)),
            rotation,
        })
        .collect();

    Ok(pages)
}

/// Clockwise degrees (0, 90, 180, 270) to rotate a page's rendered image so the
/// text carrying most of its characters reads upright.
///
/// A page whose content is drawn at a quarter turn renders sideways even when
/// `/Rotate` is 0: the renderer honours `/Rotate`, not the direction the glyphs
/// were drawn in. `rotation_bucket` is that draw direction, quantised from the
/// text-rendering matrix in the renderer's own y-down frame, so the dominant
/// bucket says which way the page lies.
///
/// Weighting by character count keeps an upright footer or a small rotated
/// title block from outvoting the body. With no clear majority the page is left
/// alone, which is why an ordinary upright table is never turned.
pub fn dominant_rotation(glyphs: &[Glyph]) -> u16 {
    // Index is the cardinal direction: 0 = 0deg, 1 = 90deg, 2 = 180deg, 3 = 270deg.
    let mut weight = [0usize; 4];
    let mut total = 0usize;
    for glyph in glyphs {
        let chars = glyph.text.trim().chars().count();
        if chars == 0 {
            continue;
        }
        let degrees = glyph.rotation_bucket as f64 * ROTATION_BUCKET_DEGREES;
        let cardinal = (degrees / 90.0).round().rem_euclid(4.0) as usize;
        weight[cardinal] += chars;
        total += chars;
    }
    if total == 0 {
        return 0;
    }
    let (cardinal, dominant) = weight
        .iter()
        .enumerate()
        .max_by_key(|(_, weight)| **weight)
        .map(|(cardinal, weight)| (cardinal, *weight))
        .unwrap_or((0, 0));
    // Upright, or no strict majority: leave the render as it is.
    if cardinal == 0 || dominant * 2 <= total {
        return 0;
    }
    // Turning the image clockwise by the negative of the draw angle brings the
    // baseline back to horizontal: 270deg -> 90, 90deg -> 270, 180deg -> 180.
    ((4 - cardinal) % 4 * 90) as u16
}

#[cfg(test)]
mod tests;
