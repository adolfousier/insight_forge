// services/pdf/pdf_page_graphics.rs - what is drawn on a PDF page, beside its text.
//
// The text layer alone cannot decide whether a page still needs a vision call.
// A census of the 484-page regulatory corpus showed 292 pages (60.3%) carrying
// BOTH a real text layer and real graphics: skipping vision wherever text
// exists would silently drop the drawing off most of the document set. What
// separates a page that is genuinely text-only from one that merely has a
// caption is the graphics, so they have to be counted.
//
// Two signals, both taken from the page's own content stream:
//
//   * `path_ops` - path-construction operators. A CAD sheet is vector ink, not
//     an image: `Lift-Drawings.pdf` holds 269,588 path operators against four
//     image XObjects, and those four are one title-block logo repeated. Count
//     the paths or a drawing looks empty.
//   * `image_coverage` - the fraction of the page covered by image draws,
//     measured UNDER THE CTM. The area matters, not the count: a letterhead
//     logo and a full-bleed photograph are both "one image", and only one of
//     them is worth a vision call.
//
// `pdf_extract`'s `OutputDev` cannot supply either. It exposes `stroke`/`fill`
// but has no image callback at all, and its `Do` handler recurses into every
// XObject as if it were a Form - an Image XObject's compressed samples get
// parsed as operators, so anything counted downstream of it is noise. This
// module therefore does its own walk with `lopdf`, which also gets us inline
// images (`BI`), the one image form that never appears in the XObject dict.
use log::warn;
use lopdf::content::Content;
use lopdf::{Dictionary, Document, Object, ObjectId};
use serde::{Deserialize, Serialize};
use std::borrow::Cow;
use std::collections::HashSet;
use std::sync::LazyLock;

/// How deep Form XObjects may nest before the walk stops descending. Forms
/// can reference each other, and a cycle would otherwise recurse forever.
const MAX_FORM_DEPTH: u8 = 8;

/// How far up the page tree an inherited `/MediaBox` is looked for.
const MAX_PAGE_TREE_DEPTH: u8 = 32;

/// Path-construction operators. `h` (closepath) is included because a closed
/// rectangle drawn as `m l l l h` is one path either way; what is being
/// counted is drawing volume, not distinct subpaths.
const PATH_OPERATORS: [&str; 7] = ["m", "l", "c", "v", "y", "re", "h"];

/// What is drawn on one page, beside its text.
#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize, Deserialize)]
pub struct PageGraphics {
    /// Path-construction operators, including those inside Form XObjects.
    pub path_ops: u32,
    /// Image XObject and inline-image draws.
    pub image_draws: u32,
    /// Page area covered by those draws, 0.0 to 1.0. Overlapping images are
    /// summed and then clamped, so this is an upper bound on the ink: a page
    /// reported below a threshold is genuinely below it.
    pub image_coverage: f64,
    /// As `image_coverage`, but only counting draws whose compressed samples
    /// carry enough bytes per pixel to hold real detail.
    ///
    /// Area is not ink. Three of the five classification errors in a
    /// hand-labelled 48-page sample were pages whose only "image" was a
    /// branding template: `Cavity-Barrier` p37 draws a 1240x1754 XObject over
    /// the whole sheet that holds nothing but a logo, a navy bar and a footer
    /// strip, and scores `image_coverage = 1.000`. Filtering on density drops
    /// it to 0.015 and takes sample accuracy from 89.6% to 95.8%.
    pub dense_image_coverage: f64,
    /// Highest compressed bytes-per-pixel seen among this page's image draws.
    pub max_bpp: f64,
}

/// An image XObject as the reader sees it on the rendered page.
///
/// Recorded so a figure can be re-rendered on its own at the resolution it
/// was embedded at. A photograph or a scanned floor plan is routinely stored
/// at 200-330 ppi and drawn onto a page the pipeline renders at 72 DPI, so
/// the page image throws most of it away; the only way to hand the model
/// those pixels is to know where the image sits and how many it has.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct PlacedImage {
    /// Left edge, in points from the rendered page's left edge.
    pub x: f64,
    /// Top edge, in points from the rendered page's top edge.
    pub y: f64,
    pub width: f64,
    pub height: f64,
    /// Samples the image carries, from its `/Width` and `/Height`.
    pub pixel_width: u32,
    pub pixel_height: u32,
    /// Compressed bytes per pixel, as `dense_image_coverage` uses it.
    pub bpp: f64,
}

/// The page's rendered size and the images placed on it.
///
/// "Rendered" means what `pdftoppm` produces: the crop box (the media box
/// when there is none), with `/Rotate` applied, y running down. Every
/// coordinate here is in that space so a crop computed from it lands on the
/// same pixels the renderer draws.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct PageLayout {
    pub width: f64,
    pub height: f64,
    /// Image XObject draws, in content-stream order. Inline images are not
    /// listed: they carry no stable size to re-render from, and in the corpus
    /// they are icons, not figures.
    pub images: Vec<PlacedImage>,
}

impl PageGraphics {
    /// Does this page carry something a reader would lose if it were delivered
    /// as text alone?
    ///
    /// Either signal alone is enough, because the two describe different
    /// documents. A photograph or a rendered floor plan arrives as image area;
    /// a CAD export arrives as vector ink with no meaningful image on it at
    /// all. A rule that demanded both would answer "no" for every drawing in
    /// the corpus.
    ///
    /// This answers *is this page a figure*. It does NOT answer *can we skip
    /// the vision call for this page*, and the two must not be conflated: a
    /// corpus page exists that draws a full-page image at 0.6% ink holding
    /// three lines of rasterised text, with a 40-character text layer. Density
    /// correctly reports it as not-a-figure, and its body text exists nowhere
    /// else, so skipping it would lose the page. A skip predicate needs a
    /// third signal - a real text layer - on top of this one.
    pub fn is_visual(&self) -> bool {
        self.dense_image_coverage >= VISUAL_DENSE_COVERAGE_MIN
            || self.path_ops >= VISUAL_PATH_OPS_MIN
    }

    /// Is this page a raster sheet rather than born-digital typesetting?
    ///
    /// At least half the sheet is image draws and the page is not a vector
    /// drawing. On such a page the embedded text layer is a baked overlay on
    /// the scan, not the publisher's own text: it scores readable (median
    /// 0.850 across the en_ corpus) while mangling every subscript,
    /// superscript and Greek symbol, so the readability term cannot catch it
    /// (#8). Vision reads the sheet, and its transcription is the reading.
    ///
    /// Raw area, not `dense_image_coverage`. The en_ scans log "images cover
    /// 83.0% of the page", the branch that fires only once density is already
    /// below `VISUAL_DENSE_COVERAGE_MIN`: a scan of mostly white paper
    /// compresses to almost nothing per pixel, so the density proxy calls it
    /// sparse ink and would never flag it.
    ///
    /// Known cost, measured on the 118-page corpus: two branding templates
    /// draw a full-page logo XObject and land on this side of the threshold,
    /// losing layer authority they could have kept. The path term keeps
    /// vector drawings out.
    pub fn is_scan(&self) -> bool {
        self.image_coverage >= TEXT_ONLY_MAX_IMAGE_COVERAGE && self.path_ops < VISUAL_PATH_OPS_MIN
    }

    /// Is everything on this page already in its text layer, so that reading
    /// it visually would learn nothing?
    ///
    /// This is the question `is_visual` deliberately does not answer, and it
    /// needs every term. Text length alone skips the drawing off the 292
    /// corpus pages that are text-dense *and* graphical. `is_visual` alone
    /// skips a page whose only content is rasterised text, because sparse ink
    /// is correctly not a figure.
    ///
    /// The raw-area term is the one that looks redundant beside
    /// `dense_image_coverage` and is not. Density is a proxy - compressed
    /// bytes per pixel, never a decode - and a sparse rasterised drawing sits
    /// on the wrong side of it. Once half the sheet is image, the proxy is no
    /// longer worth trusting and the vision call is kept. On the corpus that
    /// costs two pages of saving out of 118, both of them branding templates
    /// that would in fact have been safe to skip.
    ///
    /// The caption term is the one no ink measurement can replace. Both the
    /// path count and the image area are proxies for the ink the counter could
    /// reach, and on the encrypted BSI files it reaches far less of it than
    /// the page holds: page 42 of BS_EN_1090-3 is a hatched weld detail that
    /// poppler renders as 267 paths, and this module counts 8 operators on it.
    /// A page whose own text labels a figure is a figure page whatever the
    /// counter managed to see, so it is never skipped.
    ///
    /// The table term is the caption term's sibling, and the ink rules need it
    /// for the same reason. A ruled table draws far fewer paths than a
    /// drawing: sheets 19 to 24 of BSI_PD_6705-3 caption Tables 6 to 10 and
    /// carry 164 to 498 operators, all below the drawing floor, so the ink
    /// rules skipped them and delivered the text layer's flattened grid
    /// (`h G 0,2t` for `h ≤ 0,2t`) as the page's sole reading. A page whose
    /// own text labels a table is a table page whatever the counter managed
    /// to see, so it is never skipped either.
    ///
    /// The readability term catches a text layer that exists but cannot be
    /// read. BS EN 197-2:2000 embeds fonts with no ToUnicode map, so
    /// pdf-extract emits Caesar-shifted garble (`)RUHZRUG` for Foreword,
    /// `6FRSH` for Scope) that is long enough to pass the character floor and
    /// labels no figure. Without this term that garble is kept as the page's
    /// sole reading and the vision call that would recover the real text is
    /// skipped. The error budget is asymmetric: a false positive costs one
    /// vision call, a false negative leaves unreadable text as the only
    /// reading, so the term abstains below [`READABILITY_MIN_TOKENS`] tokens
    /// rather than guess on a short page.
    ///
    /// The same term also fails a layer carrying characters no reader can
    /// read: private-use glyphs, stray controls, U+FFFD. Those are invisible to
    /// the word score (they are not alphabetic, so they are token separators),
    /// and they are positive evidence of a broken font map rather than an
    /// absence of evidence, so that half never abstains on a short page.
    pub fn carries_only_text(&self, page_text: &str) -> bool {
        page_text.trim().chars().count() >= TEXT_ONLY_MIN_CHARS
            && figure_caption(page_text).is_none()
            && table_caption(page_text).is_none()
            && !self.is_visual()
            && self.image_coverage < TEXT_ONLY_MAX_IMAGE_COVERAGE
            && text_is_readable(page_text)
    }

    /// Why a page with a text layer still gets a vision call, or `None` when
    /// it carries only text.
    ///
    /// Names the first rule of `carries_only_text` that fails, in the order a
    /// reader checks them, with the measurement behind it. A page sent to
    /// vision used to log nothing, so a call on a near-empty page could not be
    /// told from one on a drawing (#297).
    pub fn vision_reason(&self, page_text: &str) -> Option<String> {
        if let Some(caption) = figure_caption(page_text) {
            return Some(format!("the text layer captions a figure: {caption}"));
        }
        if let Some(caption) = table_caption(page_text) {
            return Some(format!("the text layer captions a table: {caption}"));
        }
        if self.path_ops >= VISUAL_PATH_OPS_MIN {
            return Some(format!("{} path ops, a drawing", self.path_ops));
        }
        if self.dense_image_coverage >= VISUAL_DENSE_COVERAGE_MIN {
            return Some(format!(
                "dense image covers {:.1}% of the page",
                self.dense_image_coverage * 100.0
            ));
        }
        if self.image_coverage >= TEXT_ONLY_MAX_IMAGE_COVERAGE {
            return Some(format!(
                "images cover {:.1}% of the page",
                self.image_coverage * 100.0
            ));
        }
        let text_len = page_text.trim().chars().count();
        if text_len < TEXT_ONLY_MIN_CHARS {
            return Some(format!("text layer holds only {} chars", text_len));
        }
        if !text_is_readable(page_text) {
            let unreadable = unreadable_char_count(page_text);
            if unreadable > 0 {
                return Some(format!(
                    "text layer is unreadable: {unreadable} characters no reader can read \
                     (private-use glyphs, controls or replacement chars)"
                ));
            }
            let scored = without_licence_notice(page_text);
            let (hits, tokens) = readability_score(&scored);
            let (hit_chars, alpha_chars) = readability_char_score(&scored);
            return Some(format!(
                "text layer is unreadable: {hits}/{tokens} tokens ({:.0}%) and \
                 {hit_chars}/{alpha_chars} characters ({:.0}%) are English words",
                hits as f64 / tokens as f64 * 100.0,
                hit_chars as f64 / alpha_chars as f64 * 100.0
            ));
        }
        None
    }
}

/// English words used to judge whether a text layer is readable, lowercased.
///
/// The google-10000-english-usa frequency list, vendored so the gate needs no
/// network and no runtime asset. A text layer whose tokens are mostly real
/// words can be trusted as the page's reading; one whose tokens are mostly not
/// is garble from a font with no ToUnicode map.
static READABILITY_WORDS: LazyLock<HashSet<&'static str>> = LazyLock::new(|| {
    include_str!("text_readability_words.txt")
        .lines()
        .map(str::trim)
        .filter(|w| !w.is_empty())
        .collect()
});

/// Tokens below which the readability term abstains and trusts the text layer.
///
/// A short page (a stamped header, a contents line, a page number) has too few
/// tokens for a hit rate to mean anything, so it is never called unreadable on
/// this signal alone. The character floor in [`TEXT_ONLY_MIN_CHARS`] already
/// keeps the shortest pages out of the text-only path.
pub const READABILITY_MIN_TOKENS: usize = 60;

/// Word hit rate below which a text layer is called unreadable.
///
/// Swept over all 4,835 text-layer pages of the 74-file scraped corpus. The 25
/// garbled pages of BS EN 197-2:2000 (its body fonts carry no ToUnicode, so
/// pdf-extract emits Caesar-shifted text) span hit rates 0.208 to 0.409; the
/// lowest genuine readable page is a bibliography of German author names at
/// 0.540. 0.50 sits in that gap and separates the two with margin on both
/// sides. A 0.30 cut flags only the 14 lowest-rate garble pages and leaves 11
/// garbled pages as their own sole reading. The error budget is asymmetric: a
/// false positive costs one vision call, a false negative leaves garble as the
/// only reading, so the cut is set to miss no garble.
pub const READABILITY_MIN_HIT_RATE: f64 = 0.50;

/// Character-weighted word hit rate below which a text layer is unreadable.
///
/// The token rate gives one long Caesar run the same single vote as the word
/// "the". BS EN 197-2:2000 page 28 is pure garble
/// (`DXWRFRQWUROWHVWLQJ`, `FRQWLQXDOWHVWLQJE\WKHPDQXIDFWXUHUR`) and still
/// scores 0.716 on tokens across 183 of them, because the short real words
/// around the garble carry the vote. Weighted by characters it scores 0.435.
/// Fused words behave the same way: BS EN 1993-1-6 page 67 scores 0.762 on
/// tokens and 0.479 on characters.
///
/// Swept over the 1,756 text-layer pages of the 30 hybrid-labelled files in the
/// delivered corpus. That corpus holds 93 markdown files; the other 62 carry no
/// labelled reading blocks, so this census does not measure them. The highest
/// character rate among the 12 defective pages is 0.479 (BS_EN_1993-1-6 page
/// 67); the lowest among the 458 pages of the 14 files carrying no defect is
/// 0.581 (BS_8500-2-2023 page 13). 0.50 sits in that gap with margin on both
/// sides: it flags 12 pages and 0 pages of the clean files. The token rate alone
/// rejects 0 pages of the 1,756, so this term is the one doing the work on
/// garble that keeps its word boundaries.
///
/// Abstains below [`READABILITY_MIN_TOKENS`] exactly as the token rate does: a
/// short page has too few characters for this ratio to mean anything either.
pub const READABILITY_MIN_CHAR_HIT_RATE: f64 = 0.50;

/// The alphabetic tokens of a text layer: maximal runs of alphabetic characters.
///
/// Digits, punctuation and markdown decoration separate words without becoming
/// tokens themselves. Both readability scores walk this one iterator, so they
/// can never disagree about what a token is.
fn alphabetic_tokens(page_text: &str) -> impl Iterator<Item = &str> {
    page_text
        .split(|c: char| !c.is_alphabetic())
        .filter(|token| !token.is_empty())
}

/// Count the alphabetic tokens of a text layer and how many are English words.
///
/// Matching is case-insensitive against [`READABILITY_WORDS`].
fn readability_score(page_text: &str) -> (usize, usize) {
    let mut hits = 0;
    let mut tokens = 0;
    for token in alphabetic_tokens(page_text) {
        tokens += 1;
        if READABILITY_WORDS.contains(token.to_lowercase().as_str()) {
            hits += 1;
        }
    }
    (hits, tokens)
}

/// Count the alphabetic characters of a text layer and how many sit inside
/// English words: `(hit_chars, alpha_chars)`.
///
/// Same tokens as [`readability_score`], weighted by length instead of by vote,
/// so one long garble run cannot hide behind a crowd of short real words.
fn readability_char_score(page_text: &str) -> (usize, usize) {
    let mut hit_chars = 0;
    let mut alpha_chars = 0;
    for token in alphabetic_tokens(page_text) {
        let len = token.chars().count();
        alpha_chars += len;
        if READABILITY_WORDS.contains(token.to_lowercase().as_str()) {
            hit_chars += len;
        }
    }
    (hit_chars, alpha_chars)
}

/// Characters in a text layer that no reader can read, counted.
///
/// Three classes, all of them positive evidence that the layer is not a
/// faithful reading of the sheet:
///
///   * private use (Unicode category Co), the shape a font with no ToUnicode
///     map leaves behind when the extractor cannot resolve a glyph name;
///   * control characters (Cc) other than tab, newline and carriage return;
///   * U+FFFD REPLACEMENT CHARACTER.
///
/// The word-hit-rate score cannot see any of them. It tokenizes on
/// `!char::is_alphabetic()`, and none of these codepoints is alphabetic, so
/// they are separators: they contribute zero tokens and zero misses. Measured
/// on the 1,756 text-layer pages of the 30 hybrid-labelled files in the
/// delivered corpus, 261 pages across 16 files carry them and **261 of 261 pass
/// the hit-rate gate**.
/// BS_8500-1-2015 page 53 holds 80 private-use glyphs and still scores 0.599.
///
/// Zero tolerance is the measured budget, not a guess. A false positive costs
/// one vision call; a false negative ships a page whose symbols are gone. On
/// this corpus the term costs 204 vision calls that the skip gate previously
/// avoided (of 1,353 skipped pages) and takes text authority away on 57 pages
/// that already went to vision, so no extra call there.
fn unreadable_char_count(page_text: &str) -> usize {
    page_text
        .chars()
        .filter(|c| {
            // The three controls markdown legitimately carries.
            if matches!(c, '\t' | '\n' | '\r') {
                return false;
            }
            if c.is_control() || *c == '\u{fffd}' {
                return true;
            }
            // Co: the BMP private-use area and planes 15 and 16.
            matches!(c, '\u{e000}'..='\u{f8ff}')
                || matches!(c, '\u{f0000}'..='\u{ffffd}')
                || matches!(c, '\u{100000}'..='\u{10fffd}')
        })
        .count()
}

/// The anchor every distributor licence notice in this corpus starts with.
const LICENCE_NOTICE_ANCHOR: &str = "Copyright British Standards Institution";

/// The phrases that end a licence notice. A notice carrying neither is a bare
/// anchor line, and the rest of that line goes with it.
const LICENCE_NOTICE_ENDS: [&str; 2] = ["from Accuris", "from IHS"];

/// The page text with the distributor's licence notice removed, for SCORING
/// ONLY. The delivered text keeps the notice: it is a licence, not noise this
/// scraper is entitled to delete.
///
/// The notice is not content, and it votes. Measured on
/// `part-a-hybrid-last2/structured_markdown` (85 files, 3,903 page blocks, 2,415
/// of them stamped): the full notice donates 35 tokens of which 26 are English
/// words, and on 99 pages that donation alone carries the page over the
/// [`READABILITY_MIN_TOKENS`] abstain floor. BSI_PD_6705-3 page 1 holds 26
/// content tokens and 61 with the notice, so a front cover of empty headings
/// and bullet floods gets judged as if it were prose.
///
/// Scoring without it newly rejects 6 pages and un-rejects 0.
///
/// Removal is line-scoped and bounded: text before the anchor stays, text after
/// the terminating phrase stays, and a notice with no terminator costs only the
/// rest of its own line. All 2,420 notice lines in that corpus were checked:
/// 2,411 start at the line start, and none of the 527 without a terminator
/// carries prose after them.
fn without_licence_notice(page_text: &str) -> Cow<'_, str> {
    if !page_text.contains(LICENCE_NOTICE_ANCHOR) {
        return Cow::Borrowed(page_text);
    }
    let mut out = String::with_capacity(page_text.len());
    for line in page_text.split_inclusive('\n') {
        let Some(start) = line.find(LICENCE_NOTICE_ANCHOR) else {
            out.push_str(line);
            continue;
        };
        out.push_str(&line[..start]);
        let notice = &line[start..];
        let end = LICENCE_NOTICE_ENDS
            .iter()
            .filter_map(|phrase| notice.find(phrase).map(|at| at + phrase.len()))
            .min();
        match end {
            Some(at) => out.push_str(&notice[at..]),
            None => {
                if line.ends_with('\n') {
                    out.push('\n');
                }
            }
        }
    }
    Cow::Owned(out)
}

/// Is the text layer readable enough to be the page's sole reading?
///
/// `false` when the layer carries any character no reader can read
/// ([`unreadable_char_count`]), whatever its word score: that is evidence of a
/// broken font map, not an absence of evidence. That check runs on the WHOLE
/// layer, licence notice included, so a broken font map inside the notice still
/// disqualifies the page.
///
/// Otherwise `true` when the page is too short to judge (below
/// [`READABILITY_MIN_TOKENS`]), or when at least [`READABILITY_MIN_HIT_RATE`] of
/// its tokens AND at least [`READABILITY_MIN_CHAR_HIT_RATE`] of its alphabetic
/// characters are English words. `false` for a long text layer that is mostly
/// not words either way: the garble a font with no ToUnicode map produces,
/// which must not skip vision. Both rates are needed because a long garble run
/// is one token but hundreds of characters.
///
/// Both rates score the layer with the distributor's licence notice removed
/// ([`without_licence_notice`]): the notice is 26 English words on every page
/// and is not the document's prose.
pub fn text_is_readable(page_text: &str) -> bool {
    if unreadable_char_count(page_text) > 0 {
        return false;
    }
    let scored = without_licence_notice(page_text);
    let (hits, tokens) = readability_score(&scored);
    if tokens < READABILITY_MIN_TOKENS {
        return true;
    }
    let (hit_chars, alpha_chars) = readability_char_score(&scored);
    hits as f64 / tokens as f64 >= READABILITY_MIN_HIT_RATE
        && hit_chars as f64 / alpha_chars as f64 >= READABILITY_MIN_CHAR_HIT_RATE
}

/// The caption of a figure labelled on this page, trimmed, or `None` when the
/// page labels no figure.
///
/// A caption is a line that *starts* with `Figure 7`, `Fig. 3` or `Figure A.1`
/// and then stops or continues with a title. A sentence that merely points at
/// a figure - `(see Figure 1)`, `Figure 7 shows the joint`, `Figures 1 and 2`
/// - is prose about a figure that lives somewhere else, and is rejected.
///
/// A page that lists figures carries many of them: page 3 of every BSI
/// document is the list of figures, with 4 to 22 caption lines and no ink
/// worth a call. More than [`MAX_FIGURE_CAPTIONS`] lines reads as a list, and
/// the page falls back to the ink rules.
pub fn figure_caption(page_text: &str) -> Option<&str> {
    let mut captions = page_text.lines().filter_map(figure_caption_line);
    let first = captions.next()?;
    let others = captions.count();
    (others < MAX_FIGURE_CAPTIONS).then_some(first)
}

/// Return a caption on a plain line, a markdown list item or inside a table
/// cell. Standalone bold captions lose their decoration. Counting every shape
/// keeps structured contents pages subject to the same list cap.
fn figure_caption_line(line: &str) -> Option<&str> {
    let line = caption_text(line);
    if is_figure_caption(line) {
        return Some(line);
    }
    if !line.starts_with('|') {
        return None;
    }
    line.split('|')
        .map(caption_text)
        .find(|cell| is_figure_caption(cell))
}

/// Text inside the markdown decoration a structurer may put around a caption.
fn caption_text(line: &str) -> &str {
    let line = line.trim();
    let line = line.strip_prefix("- ").unwrap_or(line).trim_start();
    line.strip_prefix("**")
        .and_then(|bold| bold.strip_suffix("**"))
        .map(str::trim)
        .unwrap_or(line)
}

/// Is this line the caption of a figure, rather than prose that names one?
fn is_figure_caption(line: &str) -> bool {
    let line = line.trim_start();
    // `figure` is tried first so that `Figures 1 and 2` is left as `s 1 ...`
    // and fails the separator check below.
    let Some(rest) = strip_prefix_ci(line, "figure").or_else(|| strip_prefix_ci(line, "fig"))
    else {
        return false;
    };
    let rest = rest.strip_prefix('.').unwrap_or(rest);
    let rest = rest.trim_start_matches([' ', '\t']);
    let Some(label_len) = caption_label_len(rest) else {
        return false;
    };
    let tail = &rest[label_len..];
    let trimmed = tail.trim_start();
    if trimmed.is_empty() {
        return true;
    }
    // A dash, a colon or a full stop separates the number from its title. The
    // first byte of the en dash and the em dash is 0xE2 in UTF-8.
    if matches!(trimmed.as_bytes()[0], b'-' | b':' | b'.' | 0xE2) {
        return true;
    }
    // The text layer lays a list of figures out in columns, so the caption and
    // its page number arrive separated by a tab or a run of spaces.
    if tail.starts_with('\t') || tail.starts_with("  ") {
        return true;
    }
    // `Figure 7 Birdsmouth joint`, with the title capitalised. A single space
    // and a lowercase word is a sentence that names a figure.
    tail.starts_with(' ') && tail.as_bytes()[1].is_ascii_uppercase()
}

/// The caption of a table labelled on this page, trimmed, or `None` when the
/// page labels no table.
///
/// A caption is a line that *starts* with `Table 7`, `Tab. 3` or `Table A.1`
/// and then stops or continues with a title. A sentence that merely points at
/// a table - `See Table 8`, `as per Table 7`, `Table 7 and Table 8` - is prose
/// about a table that lives somewhere else, and is rejected.
///
/// The text layer of a table page arrives flattened, its columns interleaved
/// into prose and its symbols garbled (`h G 0,2t` for `h ≤ 0,2t`), and the ink
/// rules cannot rescue it: a ruled table draws far fewer paths than a drawing.
/// Sheets 19 to 24 of BSI_PD_6705-3 caption Tables 6 to 10 and carry 164 to 498
/// operators, all below the drawing floor, so they were skipped and delivered
/// the flattened grid as the page's sole reading. A page whose own text labels
/// a table is a table page whatever the counter managed to see.
///
/// A page that lists tables carries many of them: the list of tables at the
/// front of a standard, with one caption line per table and no ink worth a
/// call. More than [`MAX_TABLE_CAPTIONS`] lines reads as a list, and the page
/// falls back to the ink rules, exactly as the list of figures does.
pub fn table_caption(page_text: &str) -> Option<&str> {
    let mut captions = page_text.lines().filter_map(table_caption_line);
    let first = captions.next()?;
    let others = captions.count();
    (others < MAX_TABLE_CAPTIONS).then_some(first)
}

/// Return a caption on a plain line, a markdown list item or inside a table
/// cell, the same shapes [`figure_caption_line`] reads. Counting every shape
/// keeps structured contents pages subject to the same list cap.
fn table_caption_line(line: &str) -> Option<&str> {
    let line = caption_text(line);
    if is_table_caption(line) {
        return Some(line);
    }
    if !line.starts_with('|') {
        return None;
    }
    line.split('|')
        .map(caption_text)
        .find(|cell| is_table_caption(cell))
}

/// Is this line the caption of a table, rather than prose that names one?
fn is_table_caption(line: &str) -> bool {
    let line = line.trim_start();
    // `table` is tried first so that `Tables 7 and 8` is left as `s 7 ...`
    // and fails the label check below.
    let Some(rest) = strip_prefix_ci(line, "table").or_else(|| strip_prefix_ci(line, "tab"))
    else {
        return false;
    };
    let rest = rest.strip_prefix('.').unwrap_or(rest);
    let rest = rest.trim_start_matches([' ', '\t']);
    let Some(label_len) = caption_label_len(rest) else {
        return false;
    };
    let tail = &rest[label_len..];
    let trimmed = tail.trim_start();
    if trimmed.is_empty() {
        return true;
    }
    // A dash, a colon or a full stop separates the number from its title. The
    // first byte of the en dash and the em dash is 0xE2 in UTF-8.
    if matches!(trimmed.as_bytes()[0], b'-' | b':' | b'.' | 0xE2) {
        return true;
    }
    // The text layer lays a list of tables out in columns, so the caption and
    // its page number arrive separated by a tab or a run of spaces.
    if tail.starts_with('\t') || tail.starts_with("  ") {
        return true;
    }
    // `Table 9 Weld acceptance criteria`, with the title capitalised. A single
    // space and a lowercase word is a sentence that names a table.
    tail.starts_with(' ') && tail.as_bytes()[1].is_ascii_uppercase()
}

/// Byte length of a figure or table label at the start of `text`: `1`, `12a`,
/// `4.1`, `C.1`, `12-3`.
fn caption_label_len(text: &str) -> Option<usize> {
    let bytes = text.as_bytes();
    let mut i = 0;
    // An annex prefix: `A.1`. Only a letter that is followed by the rest of a
    // label, or `Figures`/`Tables` would be read as the singular plus a label.
    if bytes.first().is_some_and(u8::is_ascii_uppercase) {
        match bytes.get(1) {
            Some(b'.') => i = 2,
            Some(next) if next.is_ascii_digit() => i = 1,
            _ => return None,
        }
    }
    let digits = i;
    while bytes.get(i).is_some_and(u8::is_ascii_digit) {
        i += 1;
    }
    if i == digits {
        return None;
    }
    // `4.1`, `12-3`.
    while matches!(bytes.get(i), Some(b'.' | b'-'))
        && bytes.get(i + 1).is_some_and(u8::is_ascii_digit)
    {
        i += 1;
        while bytes.get(i).is_some_and(u8::is_ascii_digit) {
            i += 1;
        }
    }
    // `12a`.
    if bytes.get(i).is_some_and(u8::is_ascii_lowercase) {
        i += 1;
    }
    Some(i)
}

/// `Some(rest)` when `text` starts with `prefix`, ASCII case-insensitive.
fn strip_prefix_ci<'a>(text: &'a str, prefix: &str) -> Option<&'a str> {
    let head = text.get(..prefix.len())?;
    head.eq_ignore_ascii_case(prefix)
        .then(|| &text[prefix.len()..])
}

/// Caption lines above which a page is read as a list of figures rather than a
/// page that labels one.
///
/// Page 3 of every BSI document is the list of figures and carries between 4
/// and 22 of them, with too little ink to be worth a call. Every page measured
/// on the corpus that labelled a figure *and* was still skipped held at most
/// three caption lines, so the cap sits above all of them and below every list
/// page found.
pub const MAX_FIGURE_CAPTIONS: usize = 3;

/// Caption lines above which a page is read as a list of tables rather than a
/// page that labels one.
///
/// The list of tables at the front of a standard carries one line per table
/// and no ink worth a call, exactly as the list of figures does. The cap
/// mirrors [`MAX_FIGURE_CAPTIONS`]: a page that labels up to three tables is
/// still a table page, the fourth caption makes it a list.
pub const MAX_TABLE_CAPTIONS: usize = 3;

/// Characters of text layer below which a page is never called text-only.
///
/// A floor, not a measure of how much text a page holds: its whole job is to
/// keep a page whose text layer is a stamped header or a page number from
/// being mistaken for a page whose content is text. Swept on the 484-page
/// corpus, the skip share moves from 25.0% at 100 characters to 24.0% here
/// and 19.0% at 800, so the rule is not sensitive to the exact value and 200
/// is the point where a page has said something rather than been labelled.
pub const TEXT_ONLY_MIN_CHARS: usize = 200;

/// Raw page area covered by image draws at or above which the vision call is
/// kept regardless of how little detail those draws appear to hold.
pub const TEXT_ONLY_MAX_IMAGE_COVERAGE: f64 = 0.5;

/// Dense image coverage at or above which a page is called visual.
///
/// Swept against 48 randomly drawn corpus pages labelled by eye (30 visual,
/// 18 text). At 0.03 the rule scores 95.8% accuracy with recall at 100% and
/// precision at 93.8%; raising it to 0.05 trades three points of recall for
/// three of precision, which is the wrong trade here. The error budget is
/// asymmetric: a false positive keeps a vision call that is made today, so it
/// costs one missed saving, while a false negative drops a drawing out of the
/// assessment entirely. The threshold is set to miss nothing.
///
/// The recall figure to quote is the Wilson 95% lower bound, **88.6%**, not
/// the 100% point estimate off 30 labelled pages.
pub const VISUAL_DENSE_COVERAGE_MIN: f64 = 0.03;

/// Path-construction operators at or above which a page is called visual.
///
/// This is the signal that carries the CAD sheets. The original 1,000 was set
/// on the belief that the corpus had nothing between 1,000 and 5,000 and that
/// the band was therefore flat. It was not flat. A page of vector drawing
/// sits far lower: page 14 of BS_8298-3 is "Figure 1 - Water run-off and
/// management", a throat profile and a sill coping with hatching, callouts
/// and millimetre dimensions, and it was skipped at 924 operators, with the
/// figure lost out of the document.
///
/// Fifty pages of the corpus were rendered and judged by hand to move the
/// number: 31 carried a drawing and 19 did not. The two classes overlap - a
/// drawing sits at 360 operators and a table at 995 - so no floor inside
/// 300-1,000 separates them and this stays a floor, not a classifier. What
/// the sample does show is where the odds turn. Above 600 operators, 27 of
/// the 31 drawings in the sample sit at or above it while nearly every
/// text page stays below, and the missed pages cost far more than the extra
/// vision calls: a false positive keeps a call that is made today, a false
/// negative drops a figure out of the assessment entirely. 600 is the floor
/// that keeps the BS_8298-3 case in, and `pdf_page_graphics_threshold_test`
/// pins it there.
pub const VISUAL_PATH_OPS_MIN: u32 = 600;

/// Compressed bytes per pixel below which an image XObject is treated as
/// decoration rather than content.
///
/// Measured on the 484-page regulatory corpus: letterhead bands and blank
/// page templates sit at 0.006 to 0.019, while the smallest genuine figure
/// (a 193x347 section drawing) is at 0.108 and photographs run past 0.5. The
/// floor sits in the empty band between them, nearer the decoration side so
/// that a borderline image is kept rather than discarded.
pub const MIN_IMAGE_BPP: f64 = 0.02;

/// Compressed bytes per pixel of an image XObject, without decoding it.
///
/// The compressed length is the point: it is entropy, and it is already in
/// hand. Decoding every image to measure its ink would cost more than the
/// vision call the measurement is trying to avoid. An image that declares no
/// dimensions reports infinity, which keeps it, because an unmeasurable image
/// must not be the reason a drawing is dropped.
fn stream_bpp(stream: &lopdf::Stream) -> f64 {
    let w = stream
        .dict
        .get(b"Width")
        .ok()
        .and_then(as_f64)
        .unwrap_or(0.0);
    let h = stream
        .dict
        .get(b"Height")
        .ok()
        .and_then(as_f64)
        .unwrap_or(0.0);
    let px = w * h;
    if px <= 0.0 {
        return f64::INFINITY;
    }
    stream.content.len() as f64 / px
}

/// An image draw in user space, before the page box and rotation are applied.
struct DrawnImage {
    /// `[x0, y0, x1, y1]`, y up.
    bounds: [f64; 4],
    pixel_width: u32,
    pixel_height: u32,
    bpp: f64,
}

/// Bounding box of the unit square under `m`, as `[x0, y0, x1, y1]`.
fn unit_square_bounds(m: Matrix) -> [f64; 4] {
    let corners = [(0.0, 0.0), (1.0, 0.0), (0.0, 1.0), (1.0, 1.0)];
    let mut bounds = [
        f64::INFINITY,
        f64::INFINITY,
        f64::NEG_INFINITY,
        f64::NEG_INFINITY,
    ];
    for (u, v) in corners {
        let x = m[0] * u + m[2] * v + m[4];
        let y = m[1] * u + m[3] * v + m[5];
        bounds[0] = bounds[0].min(x);
        bounds[1] = bounds[1].min(y);
        bounds[2] = bounds[2].max(x);
        bounds[3] = bounds[3].max(y);
    }
    bounds
}

/// A PDF transformation matrix, `[a b c d e f]`.
type Matrix = [f64; 6];

const IDENTITY: Matrix = [1.0, 0.0, 0.0, 1.0, 0.0, 0.0];

/// `m` applied first, then `n` - the order the `cm` operator composes in.
fn concat(m: Matrix, n: Matrix) -> Matrix {
    [
        m[0] * n[0] + m[1] * n[2],
        m[0] * n[1] + m[1] * n[3],
        m[2] * n[0] + m[3] * n[2],
        m[2] * n[1] + m[3] * n[3],
        m[4] * n[0] + m[5] * n[2] + n[4],
        m[4] * n[1] + m[5] * n[3] + n[5],
    ]
}

/// Area of the unit square once `m` has been applied to it, in page points.
/// The determinant is signed - a flipped image is still ink - so take the
/// absolute value.
fn unit_square_area(m: Matrix) -> f64 {
    (m[0] * m[3] - m[1] * m[2]).abs()
}

fn as_f64(object: &Object) -> Option<f64> {
    match object {
        Object::Integer(i) => Some(*i as f64),
        Object::Real(r) => Some(*r as f64),
        _ => None,
    }
}

fn operands_to_matrix(operands: &[Object]) -> Option<Matrix> {
    if operands.len() != 6 {
        return None;
    }
    let mut matrix = IDENTITY;
    for (slot, operand) in matrix.iter_mut().zip(operands) {
        *slot = as_f64(operand)?;
    }
    Some(matrix)
}

/// Every resource dictionary that applies to a page, nearest first.
///
/// `/Resources` is inheritable through the page tree, so a page that declares
/// none still has the ones its parent node declares.
fn page_resource_dicts(document: &Document, page_id: ObjectId) -> Vec<&Dictionary> {
    let mut dicts = Vec::new();
    if let Ok((own, inherited)) = document.get_page_resources(page_id) {
        if let Some(dict) = own {
            dicts.push(dict);
        }
        for id in inherited {
            if let Ok(dict) = document.get_dictionary(id) {
                dicts.push(dict);
            }
        }
    }
    dicts
}

/// Resolve an XObject name against the resource dictionaries in scope.
fn lookup_xobject<'a>(
    document: &'a Document,
    resources: &[&'a Dictionary],
    name: &[u8],
) -> Option<&'a lopdf::Stream> {
    for dict in resources {
        let xobjects = dict
            .get(b"XObject")
            .ok()
            .and_then(|object| match object {
                Object::Reference(id) => document.get_object(*id).ok(),
                other => Some(other),
            })
            .and_then(|object| object.as_dict().ok());
        let Some(xobjects) = xobjects else { continue };
        if let Ok(object) = xobjects.get(name) {
            let resolved = match object {
                Object::Reference(id) => document.get_object(*id).ok(),
                other => Some(other),
            };
            if let Some(stream) = resolved.and_then(|object| object.as_stream().ok()) {
                return Some(stream);
            }
        }
    }
    None
}

/// Walk one content stream, accumulating into `graphics`.
///
/// `ctm` is the transform in force where this stream is invoked, so a Form
/// XObject's contents are measured in the parent's coordinate space rather
/// than its own.
fn walk(
    document: &Document,
    content: &[u8],
    resources: &[&Dictionary],
    ctm: Matrix,
    depth: u8,
    graphics: &mut PageGraphics,
    images: &mut Vec<DrawnImage>,
) {
    // Defensive: lopdf 0.42 returns Ok with unparseable tokens silently
    // dropped rather than erroring, so this arm is not the path a corrupt page
    // takes today and no test can reach it. It is kept against a change in
    // that contract, and it logs, because a page that stopped being measured
    // without saying so would look exactly like a page with nothing on it.
    let decoded = match Content::decode(content) {
        Ok(decoded) => decoded,
        Err(error) => {
            warn!(
                "[PDF Graphics] Content stream would not decode, page measured as empty: {error}"
            );
            return;
        }
    };

    let mut current = ctm;
    let mut stack: Vec<Matrix> = Vec::new();

    for operation in &decoded.operations {
        match operation.operator.as_str() {
            "q" => stack.push(current),
            "Q" => current = stack.pop().unwrap_or(ctm),
            "cm" => {
                if let Some(matrix) = operands_to_matrix(&operation.operands) {
                    current = concat(matrix, current);
                }
            }
            // An inline image draws the unit square exactly as `Do` does, but
            // it never appears in the XObject dictionary, so a walk that only
            // resolves names would miss it entirely.
            "BI" => {
                graphics.image_draws += 1;
                graphics.image_coverage += unit_square_area(current);
                graphics.dense_image_coverage += unit_square_area(current);
            }
            "Do" => {
                let Some(name) = operation.operands.first().and_then(|o| o.as_name().ok()) else {
                    continue;
                };
                let Some(stream) = lookup_xobject(document, resources, name) else {
                    continue;
                };
                match stream.dict.get(b"Subtype").and_then(|s| s.as_name()) {
                    Ok(b"Image") => {
                        graphics.image_draws += 1;
                        let area = unit_square_area(current);
                        graphics.image_coverage += area;
                        let bpp = stream_bpp(stream);
                        if bpp > graphics.max_bpp {
                            graphics.max_bpp = bpp;
                        }
                        if bpp >= MIN_IMAGE_BPP {
                            graphics.dense_image_coverage += area;
                        }
                        let dimension = |key: &[u8]| {
                            stream.dict.get(key).ok().and_then(as_f64).unwrap_or(0.0) as u32
                        };
                        images.push(DrawnImage {
                            bounds: unit_square_bounds(current),
                            pixel_width: dimension(b"Width"),
                            pixel_height: dimension(b"Height"),
                            bpp,
                        });
                    }
                    Ok(b"Form") if depth < MAX_FORM_DEPTH => {
                        // A form carries its own optional /Matrix, applied
                        // before the CTM in force at the `Do`.
                        let form_matrix = stream
                            .dict
                            .get(b"Matrix")
                            .ok()
                            .and_then(|o| o.as_array().ok())
                            .and_then(|a| operands_to_matrix(a))
                            .unwrap_or(IDENTITY);
                        let mut form_resources = Vec::new();
                        if let Some(own) = stream
                            .dict
                            .get(b"Resources")
                            .ok()
                            .and_then(|object| match object {
                                Object::Reference(id) => document.get_object(*id).ok(),
                                other => Some(other),
                            })
                            .and_then(|object| object.as_dict().ok())
                        {
                            form_resources.push(own);
                        }
                        // A form that declares no resources of its own
                        // inherits the page's, so keep those in scope too.
                        form_resources.extend_from_slice(resources);
                        let contents = stream
                            .decompressed_content()
                            .unwrap_or_else(|_| stream.content.clone());
                        walk(
                            document,
                            &contents,
                            &form_resources,
                            concat(form_matrix, current),
                            depth + 1,
                            graphics,
                            images,
                        );
                    }
                    _ => {}
                }
            }
            other if PATH_OPERATORS.contains(&other) => graphics.path_ops += 1,
            _ => {}
        }
    }
}

/// Measure the graphics on one page.
///
/// Never fails: an unreadable page reports zero graphics, which is the answer
/// that KEEPS the vision call rather than skipping it, so it degrades towards
/// the existing behaviour instead of dropping content from the assessment.
///
/// The reachable failure is `get_page_content` - a missing `/Contents` object
/// or a stream that will not decompress. `Content::decode` below does not
/// error on malformed operators: it returns `Ok` with whatever it could not
/// parse silently dropped, so its error arm is defensive against a future
/// change in that contract rather than a path corrupt PDFs take today.
/// Only the test modules reach this thin wrapper; production measures pages
/// directly through `measure_page`.
#[cfg(test)]
pub fn page_graphics(document: &Document, page_id: ObjectId) -> PageGraphics {
    measure_page(document, page_id).0
}

/// Measure the graphics on one page and lay out the images it draws.
///
/// One walk answers both, because the walk is the expensive part: the
/// layout is what the figure reader needs, the graphics are what decide
/// whether it is needed.
pub fn measure_page(document: &Document, page_id: ObjectId) -> (PageGraphics, PageLayout) {
    let mut graphics = PageGraphics::default();
    let page_box = page_box(document, page_id);
    let mut layout = PageLayout::default();
    (layout.width, layout.height) = rendered_size(page_box);

    // As with `Content::decode`: lopdf 0.42 answers Ok with empty content for
    // a missing, dangling or non-stream `/Contents`, so this arm is currently
    // unreachable. It logs rather than returning quietly, so that if the
    // contract ever changes the pages that stop being measured are visible.
    let content = match document.get_page_content(page_id) {
        Ok(content) => content,
        Err(error) => {
            warn!("[PDF Graphics] Page content unavailable, measured as empty: {error}");
            return (graphics, layout);
        }
    };
    let resources = page_resource_dicts(document, page_id);
    let mut drawn = Vec::new();
    walk(
        document,
        &content,
        &resources,
        IDENTITY,
        0,
        &mut graphics,
        &mut drawn,
    );
    layout.images = drawn
        .iter()
        .filter_map(|image| place_image(image, page_box))
        .collect();

    // Coverage is accumulated in page points and only now divided, so an
    // overlapping stack of images cannot be normalised twice.
    let page_area = media_box_area(document, page_id);
    if page_area > f64::EPSILON {
        graphics.image_coverage = (graphics.image_coverage / page_area).min(1.0);
        graphics.dense_image_coverage = (graphics.dense_image_coverage / page_area).min(1.0);
    } else {
        graphics.image_coverage = 0.0;
        graphics.dense_image_coverage = 0.0;
    }
    (graphics, layout)
}

/// The box a page is rendered from and its rotation.
#[derive(Debug, Clone, Copy)]
struct PageBox {
    /// `[x0, y0, x1, y1]` in user space.
    bounds: [f64; 4],
    /// `/Rotate`, normalised to 0, 90, 180 or 270.
    rotate: u16,
}

/// The crop box `pdftoppm` renders, falling back to the media box and then
/// to A4, with the page's rotation. Both boxes and `/Rotate` are inheritable.
fn page_box(document: &Document, page_id: ObjectId) -> PageBox {
    const A4: [f64; 4] = [0.0, 0.0, 595.0, 842.0];

    let bounds = inherited(document, page_id, b"CropBox")
        .and_then(|object| box_bounds(document, object))
        .or_else(|| {
            inherited(document, page_id, b"MediaBox")
                .and_then(|object| box_bounds(document, object))
        })
        .unwrap_or(A4);
    let rotate = inherited(document, page_id, b"Rotate")
        .and_then(as_f64)
        .map(|degrees| (degrees as i64).rem_euclid(360) as u16)
        .filter(|degrees| degrees.is_multiple_of(90))
        .unwrap_or(0);
    PageBox { bounds, rotate }
}

/// A page attribute from the page itself or its nearest ancestor.
fn inherited<'a>(document: &'a Document, page_id: ObjectId, key: &[u8]) -> Option<&'a Object> {
    let mut node = document.get_dictionary(page_id).ok()?;
    for _ in 0..MAX_PAGE_TREE_DEPTH {
        if let Ok(value) = node.get(key) {
            return match value {
                Object::Reference(id) => document.get_object(*id).ok(),
                other => Some(other),
            };
        }
        let parent_id = node.get(b"Parent").and_then(Object::as_reference).ok()?;
        node = document.get_dictionary(parent_id).ok()?;
    }
    None
}

fn box_bounds(document: &Document, object: &Object) -> Option<[f64; 4]> {
    let resolved = match object {
        Object::Reference(id) => document.get_object(*id).ok()?,
        other => other,
    };
    let values: Vec<f64> = resolved
        .as_array()
        .ok()?
        .iter()
        .filter_map(as_f64)
        .collect();
    if values.len() != 4 {
        return None;
    }
    Some([
        values[0].min(values[2]),
        values[1].min(values[3]),
        values[0].max(values[2]),
        values[1].max(values[3]),
    ])
}

/// Width and height of the page once rendered: a quarter turn swaps them.
fn rendered_size(page: PageBox) -> (f64, f64) {
    let width = page.bounds[2] - page.bounds[0];
    let height = page.bounds[3] - page.bounds[1];
    if page.rotate.is_multiple_of(180) {
        (width, height)
    } else {
        (height, width)
    }
}

/// Move an image draw into rendered-page space: clipped to the page box,
/// y flipped to run down, and turned clockwise by `/Rotate` the way a viewer
/// turns it. `None` for a draw that lands entirely off the page or declares
/// no samples, since neither can be re-rendered.
fn place_image(image: &DrawnImage, page: PageBox) -> Option<PlacedImage> {
    if image.pixel_width == 0 || image.pixel_height == 0 {
        return None;
    }
    let [px0, py0, px1, py1] = page.bounds;
    let x0 = image.bounds[0].max(px0) - px0;
    let x1 = image.bounds[2].min(px1) - px0;
    let y0 = image.bounds[1].max(py0) - py0;
    let y1 = image.bounds[3].min(py1) - py0;
    if x1 <= x0 || y1 <= y0 {
        return None;
    }
    let (page_width, page_height) = (px1 - px0, py1 - py0);
    // Unrotated, top-left origin.
    let (left, top, width, height) = (x0, page_height - y1, x1 - x0, y1 - y0);
    let (x, y, width, height) = match page.rotate {
        90 => (page_height - top - height, left, height, width),
        180 => (
            page_width - left - width,
            page_height - top - height,
            width,
            height,
        ),
        270 => (top, page_width - left - width, height, width),
        _ => (left, top, width, height),
    };
    Some(PlacedImage {
        x,
        y,
        width,
        height,
        pixel_width: image.pixel_width,
        pixel_height: image.pixel_height,
        bpp: image.bpp,
    })
}

/// Page area in square points, from the page's own `/MediaBox` or the nearest
/// ancestor that declares one. Falls back to A4.
///
/// The media box, not the crop box the layout uses: coverage thresholds were
/// swept against media-box areas, and moving the denominator would move them.
fn media_box_area(document: &Document, page_id: ObjectId) -> f64 {
    const A4_AREA: f64 = 595.0 * 842.0;

    inherited(document, page_id, b"MediaBox")
        .and_then(|object| box_bounds(document, object))
        .map(|[x0, y0, x1, y1]| (x1 - x0) * (y1 - y0))
        .unwrap_or(A4_AREA)
}

#[cfg(test)]
mod tests;
