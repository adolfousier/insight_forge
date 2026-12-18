// services/pdf/pdf_page_graphics/tests.rs
//
// Real-code tests for `services::pdf::pdf_page_graphics`. Every rule here was
// confirmed to go RED when the rule it guards is removed from the module: a
// measurement test that still passes against a broken measurement is worse
// than no test, because it converts "unverified" into "verified".
//
// Page geometry is 100x100 points throughout, so a draw scaled by `50 0 0 50`
// is exactly a quarter of the page and coverage can be asserted as an exact
// value rather than a range.

use lopdf::{Document, Object, Stream, dictionary};

use super::{
    MIN_IMAGE_BPP, PageGraphics, READABILITY_MIN_CHAR_HIT_RATE, READABILITY_MIN_HIT_RATE,
    READABILITY_MIN_TOKENS, TEXT_ONLY_MIN_CHARS, VISUAL_DENSE_COVERAGE_MIN, VISUAL_PATH_OPS_MIN,
    page_graphics, readability_char_score, readability_score, text_is_readable,
    without_licence_notice,
};

/// Page side in points. 100x100 makes coverage arithmetic exact.
const PAGE: i64 = 100;

/// An image XObject of `w` x `h` samples carrying `bytes` of compressed data.
/// Only the ratio matters: `stream_bpp` never decodes.
fn image(w: i64, h: i64, bytes: usize) -> Stream {
    Stream::new(
        dictionary! {
            "Type" => "XObject",
            "Subtype" => "Image",
            "Width" => w,
            "Height" => h,
        },
        vec![0u8; bytes],
    )
}

/// A dense image: 100x100 samples over 4,000 bytes is 0.4 bytes/pixel, the
/// band real photographs occupy.
fn dense_image() -> Stream {
    image(100, 100, 4_000)
}

/// A decorative image: the same 100x100 over 100 bytes is 0.01 bytes/pixel,
/// the band letterhead bands and blank templates occupy.
fn decorative_image() -> Stream {
    image(100, 100, 100)
}

/// A Form XObject wrapping `content`, with an optional `/Matrix`.
fn form(content: &[u8], matrix: Option<Vec<Object>>) -> Stream {
    let mut dict = dictionary! {
        "Type" => "XObject",
        "Subtype" => "Form",
    };
    if let Some(matrix) = matrix {
        dict.set("Matrix", matrix);
    }
    Stream::new(dict, content.to_vec())
}

/// Measure one page whose content stream is `content` and whose `/XObject`
/// resource dictionary holds `xobjects`.
fn measure(content: &[u8], xobjects: Vec<(&str, Stream)>) -> PageGraphics {
    let mut doc = Document::with_version("1.5");
    let mut xobject_dict = dictionary! {};
    for (name, stream) in xobjects {
        let id = doc.add_object(stream);
        xobject_dict.set(name.as_bytes().to_vec(), Object::Reference(id));
    }
    let resources_id = doc.add_object(dictionary! { "XObject" => xobject_dict });
    let content_id = doc.add_object(Stream::new(dictionary! {}, content.to_vec()));

    let pages_id = doc.new_object_id();
    let page_id = doc.add_object(dictionary! {
        "Type" => "Page",
        "Parent" => pages_id,
        "Contents" => content_id,
        "Resources" => resources_id,
        "MediaBox" => vec![0.into(), 0.into(), PAGE.into(), PAGE.into()],
    });
    doc.objects.insert(
        pages_id,
        Object::Dictionary(dictionary! {
            "Type" => "Pages",
            "Kids" => vec![page_id.into()],
            "Count" => 1,
        }),
    );
    let catalog_id = doc.add_object(dictionary! { "Type" => "Catalog", "Pages" => pages_id });
    doc.trailer.set("Root", catalog_id);

    page_graphics(&doc, page_id)
}

fn close(actual: f64, expected: f64) -> bool {
    (actual - expected).abs() < 1e-6
}

// --- path counting ---------------------------------------------------------

#[test]
fn every_path_construction_operator_counts_including_closepath() {
    // One of each: moveto, lineto, two curve forms, the third curve form,
    // rectangle, closepath. A closed rectangle drawn as `m l l l h` is one
    // path either way; what is counted is drawing volume, not subpaths.
    let graphics = measure(
        b"0 0 m 10 0 l 10 10 20 20 30 30 c 40 40 50 50 v 60 60 70 70 y 0 0 5 5 re h S\n",
        vec![],
    );

    assert_eq!(graphics.path_ops, 7, "expected m l c v y re h to all count");
}

#[test]
fn text_and_state_operators_are_not_mistaken_for_drawing() {
    // A page of body text must report zero paths, or every text page in the
    // corpus crosses the path threshold and the detector answers "visual" for
    // the entire document set.
    let graphics = measure(
        b"q 1 0 0 1 0 0 cm BT /F1 10 Tf 1 0 0 1 5 90 Tm (Structural report) Tj ET Q\n",
        vec![],
    );

    assert_eq!(graphics.path_ops, 0, "text operators counted as paths");
}

// --- image coverage is taken under the CTM ---------------------------------

#[test]
fn coverage_comes_from_the_ctm_and_not_from_the_images_own_dimensions() {
    // The same XObject drawn twice at different scales. If coverage were read
    // off /Width and /Height, a title-block logo and a full-bleed photograph
    // would measure identically - which is the entire reason this module
    // exists rather than a call to `pdfimages`.
    let big = measure(
        b"q 50 0 0 50 0 0 cm /Im1 Do Q\n",
        vec![("Im1", dense_image())],
    );
    let small = measure(
        b"q 10 0 0 10 0 0 cm /Im1 Do Q\n",
        vec![("Im1", dense_image())],
    );

    assert_eq!(big.image_draws, small.image_draws, "same number of draws");
    assert!(
        close(big.image_coverage, 0.25),
        "50x50 on a 100x100 page is a quarter, got {}",
        big.image_coverage
    );
    assert!(
        close(small.image_coverage, 0.01),
        "10x10 on a 100x100 page is one percent, got {}",
        small.image_coverage
    );
}

#[test]
fn a_flipped_image_is_still_ink() {
    // PDF images are routinely placed with a negative vertical scale. The
    // determinant is signed; the ink is not.
    let graphics = measure(
        b"q 50 0 0 -50 0 50 cm /Im1 Do Q\n",
        vec![("Im1", dense_image())],
    );

    assert!(
        close(graphics.image_coverage, 0.25),
        "a flipped image reported {} coverage",
        graphics.image_coverage
    );
}

#[test]
fn the_graphics_state_stack_restores_the_ctm() {
    // Without Q restoring the matrix pushed by q, the scale set for the first
    // draw leaks into the second and the page reports far more ink than it
    // has. Second draw is at identity: one square point of a 10,000 point page.
    let graphics = measure(
        b"q 50 0 0 50 0 0 cm /Im1 Do Q /Im1 Do\n",
        vec![("Im1", dense_image())],
    );

    assert_eq!(graphics.image_draws, 2);
    assert!(
        close(graphics.image_coverage, 0.2501),
        "the scaled CTM leaked past Q: {}",
        graphics.image_coverage
    );
}

#[test]
fn overlapping_draws_cannot_report_more_than_a_full_page() {
    // Three full-page draws stacked. Coverage is an upper bound on the ink, so
    // it clamps: a page reported below a threshold is genuinely below it.
    let graphics = measure(
        b"q 100 0 0 100 0 0 cm /Im1 Do /Im1 Do /Im1 Do Q\n",
        vec![("Im1", dense_image())],
    );

    assert_eq!(graphics.image_draws, 3);
    assert!(
        close(graphics.image_coverage, 1.0),
        "coverage exceeded the page: {}",
        graphics.image_coverage
    );
}

#[test]
fn an_inline_image_is_counted() {
    // `BI` never appears in the XObject dictionary, so a walk that only
    // resolves names misses it entirely.
    let graphics = measure(
        b"q 50 0 0 50 0 0 cm BI /W 8 /H 8 /CS /G /BPC 8 ID 0123456789abcdef EI Q\n",
        vec![],
    );

    assert_eq!(graphics.image_draws, 1, "inline image not counted");
    assert!(
        close(graphics.image_coverage, 0.25),
        "inline image coverage: {}",
        graphics.image_coverage
    );
}

// --- form xobjects ---------------------------------------------------------

#[test]
fn a_form_xobject_is_descended_into() {
    // Real producers wrap page furniture and whole drawings in forms. A walk
    // that stops at `Do` sees an empty page.
    let graphics = measure(
        b"/Fm1 Do\n",
        vec![("Fm1", form(b"0 0 m 10 10 l 20 20 re\n", None))],
    );

    assert_eq!(graphics.path_ops, 3, "form contents were not walked");
}

#[test]
fn a_forms_own_matrix_scales_what_it_draws() {
    // /Matrix applies before the CTM in force at the `Do`. The form draws the
    // image at unit scale; its matrix is the only thing making it a quarter of
    // the page. The image sits in the page's resource dictionary, which the
    // form inherits because it declares none of its own.
    let matrix = vec![50.into(), 0.into(), 0.into(), 50.into(), 0.into(), 0.into()];
    let graphics = measure(
        b"/Fm1 Do\n",
        vec![
            ("Fm1", form(b"/Im1 Do\n", Some(matrix))),
            ("Im1", dense_image()),
        ],
    );

    assert_eq!(graphics.image_draws, 1, "the form did not reach the image");
    assert!(
        close(graphics.image_coverage, 0.25),
        "the form's /Matrix was ignored: {}",
        graphics.image_coverage
    );
}

#[test]
fn a_form_that_draws_itself_terminates() {
    // Forms can reference each other, and a cycle would otherwise recurse
    // until the stack goes. The depth cap is what makes an adversarial or
    // merely broken PDF a bounded cost instead of a crashed worker.
    let graphics = measure(b"/Fm1 Do\n", vec![("Fm1", form(b"0 0 m /Fm1 Do\n", None))]);

    assert!(
        graphics.path_ops >= 1 && graphics.path_ops <= 16,
        "a self-referencing form was not bounded: {} paths",
        graphics.path_ops
    );
}

// --- density: area is not ink ----------------------------------------------

#[test]
fn a_decorative_image_covers_area_but_contributes_no_density() {
    // The defect this signal exists for: a branding template that covers the
    // whole sheet and holds a logo, a navy bar and a footer strip. Raw
    // coverage says 1.000; there is nothing on the page to look at.
    let graphics = measure(
        b"q 100 0 0 100 0 0 cm /Im1 Do Q\n",
        vec![("Im1", decorative_image())],
    );

    assert!(
        close(graphics.image_coverage, 1.0),
        "raw coverage should still see the draw: {}",
        graphics.image_coverage
    );
    assert!(
        close(graphics.dense_image_coverage, 0.0),
        "a 0.01 bytes/pixel template was counted as content: {}",
        graphics.dense_image_coverage
    );
    assert!(
        graphics.max_bpp < MIN_IMAGE_BPP,
        "fixture is not below the density floor: {}",
        graphics.max_bpp
    );
}

#[test]
fn a_real_figure_passes_the_density_floor() {
    // The other side of the same threshold, so the test above cannot pass by
    // the filter simply rejecting everything.
    let graphics = measure(
        b"q 50 0 0 50 0 0 cm /Im1 Do Q\n",
        vec![("Im1", dense_image())],
    );

    assert!(
        close(graphics.dense_image_coverage, 0.25),
        "a 0.4 bytes/pixel image was filtered out: {}",
        graphics.dense_image_coverage
    );
}

#[test]
fn an_image_that_declares_no_dimensions_is_kept() {
    // An unmeasurable image must not be the reason a drawing is dropped, so
    // it reports infinite density and survives the filter.
    let graphics = measure(
        b"q 100 0 0 100 0 0 cm /Im1 Do Q\n",
        vec![("Im1", image(0, 0, 10))],
    );

    assert!(
        close(graphics.dense_image_coverage, 1.0),
        "an image with no /Width was discarded: {}",
        graphics.dense_image_coverage
    );
}

// --- degradation -----------------------------------------------------------

#[test]
fn a_page_with_no_readable_content_stream_reports_no_graphics() {
    // The reachable degradation: /Contents points at an object that is not
    // there, so `get_page_content` fails. Zero graphics is the answer that
    // KEEPS the vision call, so an unreadable page degrades towards today's
    // behaviour and never towards dropping the page from the assessment.
    let mut doc = Document::with_version("1.5");
    let pages_id = doc.new_object_id();
    let page_id = doc.add_object(dictionary! {
        "Type" => "Page",
        "Parent" => pages_id,
        "Contents" => Object::Reference((9_999, 0)),
        "MediaBox" => vec![0.into(), 0.into(), PAGE.into(), PAGE.into()],
    });
    doc.objects.insert(
        pages_id,
        Object::Dictionary(dictionary! {
            "Type" => "Pages",
            "Kids" => vec![page_id.into()],
            "Count" => 1,
        }),
    );
    let catalog_id = doc.add_object(dictionary! { "Type" => "Catalog", "Pages" => pages_id });
    doc.trailer.set("Root", catalog_id);

    let graphics = page_graphics(&doc, page_id);

    assert_eq!(graphics, PageGraphics::default());
    assert!(
        !graphics.is_visual(),
        "an unreadable page must not be reported as a figure"
    );
}

#[test]
fn a_garbled_content_stream_yields_no_graphics_rather_than_noise() {
    // lopdf's `Content::decode` does not error on malformed operators - it
    // returns Ok with the tokens it could not parse silently dropped. So the
    // guard that matters for a corrupt page is that nothing is invented from
    // the wreckage, not that an error is raised.
    let graphics = measure(b"\x80\x81\x82 nonsense ] ] ] >> >> 5 0 obj\n", vec![]);

    assert_eq!(graphics, PageGraphics::default());
    assert!(!graphics.is_visual());
}

#[test]
fn a_page_takes_its_mediabox_from_the_page_tree_when_it_declares_none() {
    // /MediaBox is inheritable. A page that declares none and is measured
    // against the A4 fallback would report the wrong coverage on every A1 and
    // A2 sheet in the corpus.
    let mut doc = Document::with_version("1.5");
    let image_id = doc.add_object(dense_image());
    let resources_id = doc.add_object(dictionary! {
        "XObject" => dictionary! { "Im1" => Object::Reference(image_id) },
    });
    let content_id = doc.add_object(Stream::new(
        dictionary! {},
        b"q 100 0 0 100 0 0 cm /Im1 Do Q\n".to_vec(),
    ));
    let pages_id = doc.new_object_id();
    let page_id = doc.add_object(dictionary! {
        "Type" => "Page",
        "Parent" => pages_id,
        "Contents" => content_id,
        "Resources" => resources_id,
    });
    doc.objects.insert(
        pages_id,
        Object::Dictionary(dictionary! {
            "Type" => "Pages",
            "Kids" => vec![page_id.into()],
            "Count" => 1,
            "MediaBox" => vec![0.into(), 0.into(), 200.into(), 200.into()],
        }),
    );
    let catalog_id = doc.add_object(dictionary! { "Type" => "Catalog", "Pages" => pages_id });
    doc.trailer.set("Root", catalog_id);

    let graphics = page_graphics(&doc, page_id);

    // 100x100 of ink on an inherited 200x200 sheet is a quarter of it. Against
    // the A4 fallback the same draw would report 0.02.
    assert!(
        close(graphics.image_coverage, 0.25),
        "the inherited /MediaBox was not used: {}",
        graphics.image_coverage
    );
}

// --- classification --------------------------------------------------------

#[test]
fn path_volume_alone_makes_a_page_visual() {
    // 52 of the corpus's 357 visual pages are caught by this signal alone, and
    // 8 of them hold no image object at all. A rule that required an image
    // would answer "text" for a CAD sheet.
    let mut content = Vec::new();
    for _ in 0..VISUAL_PATH_OPS_MIN {
        content.extend_from_slice(b"0 0 m ");
    }
    let graphics = measure(&content, vec![]);

    assert_eq!(graphics.image_draws, 0, "fixture must carry no image");
    assert!(
        graphics.is_visual(),
        "{} path operators and no image was called text",
        graphics.path_ops
    );
}

#[test]
fn image_area_alone_makes_a_page_visual() {
    // The other document family: a photograph or a rendered plan, with almost
    // no vector ink on the page at all.
    let graphics = measure(
        b"q 50 0 0 50 0 0 cm /Im1 Do Q 0 0 m 1 1 l\n",
        vec![("Im1", dense_image())],
    );

    assert!(graphics.path_ops < VISUAL_PATH_OPS_MIN);
    assert!(
        graphics.is_visual(),
        "a quarter-page photograph was called text"
    );
}

#[test]
fn a_letterhead_logo_does_not_make_a_page_visual() {
    // The precision side. A 10x10 point logo is 1% of the sheet, under the
    // 3% floor, so a page of tables under a letterhead stays text.
    let graphics = measure(
        b"q 10 0 0 10 0 0 cm /Im1 Do Q 0 0 m 10 10 l 20 20 re\n",
        vec![("Im1", dense_image())],
    );

    assert!(
        graphics.dense_image_coverage < VISUAL_DENSE_COVERAGE_MIN,
        "fixture is above the coverage floor: {}",
        graphics.dense_image_coverage
    );
    assert!(
        !graphics.is_visual(),
        "a letterhead logo was enough to demand a vision call"
    );
}

/// A readable regulatory paragraph: 64 alphabetic tokens, 90.6% of them English
/// words against the vendored list. Long enough to pass both the character
/// floor and the token floor.
const READABLE_PROSE: &str = "The primary frame must achieve sixty minutes fire resistance under the standard test conditions. The columns must be protected on every exposed face and the beams must carry the applied load without excessive deflection. Vehicle access must be within eighteen metres of the entrance and the gate must remain unobstructed at all times. The roof must resist the wind uplift calculated for the site.";

/// Caesar-shift `text` by `shift` places: the garble a font with no ToUnicode
/// map produces. Letters wrap, everything else is left alone.
fn caesar_shift(text: &str, shift: u8) -> String {
    text.chars()
        .map(|c| {
            if c.is_ascii_lowercase() {
                (b'a' + (c as u8 - b'a' + shift) % 26) as char
            } else if c.is_ascii_uppercase() {
                (b'A' + (c as u8 - b'A' + shift) % 26) as char
            } else {
                c
            }
        })
        .collect()
}

/// `hits` copies of a real word and `misses` copies of a non-word, so a test can
/// place the hit rate exactly on either side of the cut.
fn mixed_tokens(hits: usize, misses: usize) -> String {
    let mut words = vec!["the"; hits];
    words.extend(vec!["xqz"; misses]);
    words.join(" ")
}

#[test]
fn readable_prose_is_trusted_as_the_sole_reading() {
    let (hits, tokens) = readability_score(READABLE_PROSE);
    assert!(
        tokens >= READABILITY_MIN_TOKENS,
        "fixture too short: {tokens}"
    );
    assert!(
        hits as f64 / tokens as f64 >= READABILITY_MIN_HIT_RATE,
        "fixture is not readable: {hits}/{tokens}"
    );
    assert!(text_is_readable(READABLE_PROSE));

    let blank = PageGraphics::default();
    assert!(
        blank.carries_only_text(READABLE_PROSE),
        "readable prose on a page with no drawing was sent to vision"
    );
    assert_eq!(blank.vision_reason(READABLE_PROSE), None);
}

#[test]
fn garbled_text_layer_keeps_the_vision_call() {
    // The BS EN 197-2:2000 regression: a long text layer that is Caesar-shifted
    // garble must not be kept as the page's sole reading.
    let garble = caesar_shift(READABLE_PROSE, 3);
    let (hits, tokens) = readability_score(&garble);
    assert!(
        tokens >= READABILITY_MIN_TOKENS,
        "fixture too short: {tokens}"
    );
    assert!(
        (hits as f64 / tokens as f64) < READABILITY_MIN_HIT_RATE,
        "fixture is not garble: {hits}/{tokens}"
    );
    assert!(!text_is_readable(&garble));

    let blank = PageGraphics::default();
    assert!(
        !blank.carries_only_text(&garble),
        "garbled text layer skipped the vision call"
    );
    let reason = blank
        .vision_reason(&garble)
        .expect("garble must name a reason to keep vision");
    assert!(
        reason.contains("unreadable"),
        "reason does not name the garble: {reason}"
    );
}

#[test]
fn readability_abstains_below_the_token_floor() {
    // A short stamped header of garble has too few tokens to judge, so the term
    // trusts it rather than guess. The character floor handles short pages.
    let short_garble = ")RUHZRUG 6FRSH (8523($167$1'$5'";
    let (_, tokens) = readability_score(short_garble);
    assert!(
        tokens < READABILITY_MIN_TOKENS,
        "fixture too long: {tokens}"
    );
    assert!(text_is_readable(short_garble));

    // At the floor a long-enough garble is judged; one token under it abstains.
    let at_floor = mixed_tokens(0, READABILITY_MIN_TOKENS);
    assert!(
        !text_is_readable(&at_floor),
        "garble at the token floor was trusted"
    );
    let under_floor = mixed_tokens(0, READABILITY_MIN_TOKENS - 1);
    assert!(
        text_is_readable(&under_floor),
        "garble under the token floor was judged"
    );
}

#[test]
fn readability_threshold_is_inclusive_at_the_cut() {
    // At exactly the minimum hit rate the text is readable (>=); one word below
    // it is not. 60 tokens keeps both sides above the abstention floor.
    let half = READABILITY_MIN_TOKENS / 2;
    let at_cut = mixed_tokens(half, READABILITY_MIN_TOKENS - half);
    let (hits, tokens) = readability_score(&at_cut);
    assert_eq!(tokens, READABILITY_MIN_TOKENS);
    assert_eq!(hits, half);
    assert!(
        text_is_readable(&at_cut),
        "text exactly at the hit-rate cut was called unreadable"
    );

    let below_cut = mixed_tokens(half - 1, READABILITY_MIN_TOKENS - half + 1);
    assert!(
        !text_is_readable(&below_cut),
        "text one word below the hit-rate cut was trusted"
    );
}

#[test]
fn unreadable_characters_fail_the_gate_the_word_score_cannot_see() {
    // 100 tokens, 90 of them English words: comfortably readable, and long
    // enough that the score judges rather than abstains.
    let clean = mixed_tokens(90, 10);
    let (hits, tokens) = readability_score(&clean);
    assert_eq!((hits, tokens), (90, 100), "fixture is not 90/100");
    assert!(text_is_readable(&clean));

    // The same page carrying the six private-use glyphs BS 8500-1:2015 page 66
    // leaves behind (U+EA01, U+EA02, U+EA03 twice, U+EA04 twice). None is
    // alphabetic, so each is a token separator: the word score is identical to
    // the digit and still calls the page readable. That page measures 362
    // tokens at 0.945, and it is the blindness this term exists to close.
    let tofu = format!("{clean} \u{ea01} \u{ea02} \u{ea03} \u{ea03} \u{ea04} \u{ea04}");
    assert_eq!(
        readability_score(&tofu),
        (hits, tokens),
        "the word score saw the private-use glyphs, so this test no longer \
         proves it is blind to them"
    );
    assert!(
        !text_is_readable(&tofu),
        "a layer carrying private-use glyphs was trusted as the sole reading"
    );

    let blank = PageGraphics::default();
    assert!(
        !blank.carries_only_text(&tofu),
        "a page of tofu skipped the vision call"
    );
    let reason = blank
        .vision_reason(&tofu)
        .expect("tofu must name a reason to keep vision");
    assert!(
        reason.contains("6 characters no reader can read"),
        "reason does not count the glyphs: {reason}"
    );
}

#[test]
fn every_unreadable_class_fails_even_below_the_token_floor() {
    // One character is far below READABILITY_MIN_TOKENS, so the word score
    // abstains on all of these. They are positive evidence of a broken font
    // map, not an absence of evidence, so the term still fails them.
    for (label, text) in [
        ("private use, BMP", "\u{e000}"),
        ("private use, plane 15", "\u{f0000}"),
        ("private use, plane 16", "\u{100000}"),
        ("control", "\u{3}"),
        ("replacement character", "\u{fffd}"),
    ] {
        let (_, tokens) = readability_score(text);
        assert_eq!(tokens, 0, "{label} scored a token: {tokens}");
        assert!(!text_is_readable(text), "{label} was trusted");
    }

    // Range edges. The last BMP private-use codepoint is garbage; the first
    // CJK compatibility ideograph after it is a real character.
    assert!(
        !text_is_readable("\u{f8ff}"),
        "top of the BMP PUA was trusted"
    );
    assert!(
        text_is_readable("\u{f900}"),
        "a real ideograph was rejected"
    );

    // The three controls markdown legitimately carries are not garbage, and
    // ordinary prose still passes.
    assert!(text_is_readable("a\tb\nc\rd"));
    assert!(text_is_readable(READABLE_PROSE));
}

/// One fused Caesar-shifted run: the readable fixture shifted three places with
/// every separator removed, so it is a single 329-character token that is not a
/// word. The shape BS EN 197-2:2000 page 28 carries.
fn caesar_run() -> String {
    caesar_shift(READABLE_PROSE, 3)
        .chars()
        .filter(|c| c.is_ascii_alphabetic())
        .collect()
}

#[test]
fn long_garble_run_hides_in_the_token_vote_but_not_the_character_vote() {
    let run = caesar_run();
    assert_eq!(run.chars().count(), 329, "fixture run changed length");
    assert_eq!(
        readability_score(&run),
        (0, 1),
        "run is not one unknown token"
    );

    // 100 tokens of real prose-shaped text, then the run. The run is ONE more
    // token, so the token rate barely moves: 90/101 = 0.891, well above the
    // 0.50 floor. By characters it is 270/629 = 0.429, well below it. This is
    // BS EN 197-2:2000 page 28, which measures 0.716 on tokens and 0.435 on
    // characters and was skipped as a text-only page.
    let page = format!("{} {run}", mixed_tokens(90, 10));
    let (hits, tokens) = readability_score(&page);
    assert_eq!((hits, tokens), (90, 101));
    let (hit_chars, alpha_chars) = readability_char_score(&page);
    assert_eq!((hit_chars, alpha_chars), (270, 629));
    assert!(
        hits as f64 / tokens as f64 >= READABILITY_MIN_HIT_RATE,
        "the token term now catches this fixture, so it no longer proves the \
         character term is the one doing the work"
    );
    assert!(
        (hit_chars as f64 / alpha_chars as f64) < READABILITY_MIN_CHAR_HIT_RATE,
        "fixture is not garble by characters: {hit_chars}/{alpha_chars}"
    );
    assert!(
        !text_is_readable(&page),
        "a long Caesar run hid behind the token vote and skipped vision"
    );

    let blank = PageGraphics::default();
    assert!(
        !blank.carries_only_text(&page),
        "garble page skipped vision"
    );
    let reason = blank
        .vision_reason(&page)
        .expect("garble must name a reason to keep vision");
    assert!(
        reason.contains("270/629 characters"),
        "reason does not name the character rate: {reason}"
    );
}

#[test]
fn both_rate_terms_abstain_below_the_token_floor() {
    // Ten unknown tokens: both rates are 0.0, and the page is still too short
    // to judge. Neither term may guess here.
    let short = mixed_tokens(0, 10);
    let (hits, tokens) = readability_score(&short);
    assert_eq!(hits, 0);
    assert!(
        tokens < READABILITY_MIN_TOKENS,
        "fixture too long: {tokens}"
    );
    let (hit_chars, alpha_chars) = readability_char_score(&short);
    assert_eq!((hit_chars, alpha_chars), (0, 30));
    assert!(text_is_readable(&short), "a short page was judged on rates");

    // The whole 329-character garble run on its own is ONE token. Both rates
    // are 0.0 and it still abstains: length in characters is not length in
    // tokens, and the abstention is counted in tokens for both terms.
    let run = caesar_run();
    assert!(
        run.chars().count() > TEXT_ONLY_MIN_CHARS,
        "fixture run is shorter than the character floor"
    );
    assert_eq!(readability_score(&run).1, 1);
    assert_eq!(readability_char_score(&run), (0, 329));
    assert!(
        text_is_readable(&run),
        "a one-token page was judged on rates despite its length"
    );
}

#[test]
fn character_rate_threshold_is_inclusive_at_the_cut() {
    // A 180-character unknown run beside 60 copies of "the": 61 tokens, so the
    // token rate is 60/61 and passes. The character rate is exactly 180/360.
    let long_miss = "xqz".repeat(60);
    assert_eq!(long_miss.chars().count(), 180);
    let at_cut = format!("{} {long_miss}", mixed_tokens(60, 0));
    let (hits, tokens) = readability_score(&at_cut);
    assert_eq!((hits, tokens), (60, 61));
    let (hit_chars, alpha_chars) = readability_char_score(&at_cut);
    assert_eq!((hit_chars, alpha_chars), (180, 360));
    assert!(
        text_is_readable(&at_cut),
        "text exactly at the character-rate cut was called unreadable"
    );

    // One fewer real word: 60 tokens exactly, token rate 59/60 still passes,
    // character rate 177/357 = 0.4958 fails. Only the character term rejects it.
    let below_cut = format!("{} {long_miss}", mixed_tokens(59, 0));
    let (hits, tokens) = readability_score(&below_cut);
    assert_eq!((hits, tokens), (59, 60));
    assert!(hits as f64 / tokens as f64 >= READABILITY_MIN_HIT_RATE);
    let (hit_chars, alpha_chars) = readability_char_score(&below_cut);
    assert_eq!((hit_chars, alpha_chars), (177, 357));
    assert!(
        !text_is_readable(&below_cut),
        "text one word below the character-rate cut was trusted"
    );
}

/// The distributor licence notice as it reaches the text layer. The licensee,
/// user and timestamp fields are left out: they are private, and the scoring
/// does not need them. Against the repo word list this scores 18 hits over 22
/// tokens and 119 hit characters over 148 alphabetic characters.
const LICENCE_NOTICE: &str = concat!(
    "Copyright British Standards Institution Provided by Accuris under license with BSI ",
    "- Uncontrolled Copy No reproduction or networking permitted without license from Accuris"
);

/// The same notice from the other distributor this corpus carries.
const LICENCE_NOTICE_IHS: &str = concat!(
    "Copyright British Standards Institution Provided by IHS under license with BSI ",
    "- Uncontrolled Copy No reproduction or networking permitted without license from IHS"
);

#[test]
fn licence_notice_alone_carries_a_short_page_over_the_abstain_floor() {
    // 50 content tokens: below the floor, so the page abstains on its own.
    let body = mixed_tokens(30, 20);
    let page = format!("{LICENCE_NOTICE} {body}");

    let (hits, tokens) = readability_score(&page);
    assert_eq!((hits, tokens), (48, 72));
    let (stripped_hits, stripped_tokens) = readability_score(&without_licence_notice(&page));
    assert_eq!((stripped_hits, stripped_tokens), (30, 50));

    assert!(
        tokens >= READABILITY_MIN_TOKENS,
        "the notice no longer carries the page over the floor: {tokens}"
    );
    assert!(
        stripped_tokens < READABILITY_MIN_TOKENS,
        "the content alone reaches the floor: {stripped_tokens}"
    );
}

#[test]
fn licence_notice_cannot_carry_a_garbled_body_over_the_hit_rate() {
    // 70 content tokens, 30 of them words: both rates fail on the content.
    let body = mixed_tokens(30, 40);
    let page = format!("{LICENCE_NOTICE} {body}");

    // With the notice voting, both rates pass. This is the page the old gate
    // trusted, and every number here is the reason it trusted it.
    let (raw_hits, raw_tokens) = readability_score(&page);
    assert_eq!((raw_hits, raw_tokens), (48, 92));
    assert!(raw_hits as f64 / raw_tokens as f64 >= READABILITY_MIN_HIT_RATE);
    let (raw_hit_chars, raw_alpha) = readability_char_score(&page);
    assert_eq!((raw_hit_chars, raw_alpha), (209, 358));
    assert!(raw_hit_chars as f64 / raw_alpha as f64 >= READABILITY_MIN_CHAR_HIT_RATE);

    assert!(
        !text_is_readable(&page),
        "a garbled body passed on the licence notice's words"
    );

    // The other distributor's notice must not buy a pass either.
    let ihs_page = format!("{LICENCE_NOTICE_IHS} {body}");
    assert!(!text_is_readable(&ihs_page));
}

#[test]
fn licence_notice_removal_keeps_the_prose_around_it() {
    let prose = "The quick brown fox jumps over the lazy dog near the river bank today.";
    let page = format!("{prose}\n{LICENCE_NOTICE}\n{prose}\n");
    let scored = without_licence_notice(&page);
    assert!(!scored.contains("Copyright British Standards Institution"));
    assert!(!scored.contains("from Accuris"));
    assert_eq!(scored.matches(prose).count(), 2);

    let ihs = format!("{prose}\n{LICENCE_NOTICE_IHS}\n{prose}\n");
    let scored_ihs = without_licence_notice(&ihs);
    assert!(!scored_ihs.contains("from IHS"));
    assert_eq!(scored_ihs.matches(prose).count(), 2);

    // No notice: the layer comes back untouched, without a copy.
    assert!(matches!(
        without_licence_notice(prose),
        std::borrow::Cow::Borrowed(_)
    ));
}

#[test]
fn licence_notice_with_no_terminator_costs_only_its_own_line() {
    let page = "prose one\nCopyright British Standards Institution\nprose two\n";
    assert_eq!(
        without_licence_notice(page).as_ref(),
        "prose one\n\nprose two\n"
    );
}
