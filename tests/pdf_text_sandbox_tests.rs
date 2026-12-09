// tests/pdf_text_sandbox_tests.rs
//
// Real-code tests for `services::pdf::pdf_text_sandbox`. Every test spawns the
// actual `insight_forge` binary as the extraction child, because the thing
// under test IS the process boundary: a mock would assert the mock.
//
// `env!("CARGO_BIN_EXE_insight_forge")` is how the binary is reached. Under
// `cargo test`, `current_exe()` is this test harness, so `for_this_process`
// would re-exec the tests; cargo sets this variable for integration tests and
// guarantees the binary is built first.
//
// This crate is a binary with no library target, so a test outside `server/`
// cannot `use` its modules. The `#[path]` line below compiles `server/services/`
// into this test crate a second time instead; the child it spawns is still the
// real binary. That brings the inline test modules of those files along, so a
// plain `cargo test` runs them twice. `cargo test pdf_text_sandbox` matches
// only the module named below, which holds this file's own tests.
//
// The panic fixture is a real one. `pdf-extract 0.12.1` calls
// `encoding_to_unicode_table` for any `/Encoding` given as a name and panics at
// src/lib.rs:359 on anything outside MacRoman / MacExpert / WinAnsi, which a
// 5-object PDF can declare. `the_panic_fixture_really_panics_in_process` is the
// canary: if a future `pdf-extract` stops panicking there, that test goes red
// and tells us this file needs a new fixture rather than silently degrading
// into a test that proves nothing.

// The binary's `main` is not part of this crate, so the child entry points and
// `for_this_process` are unused here and rustc says so on every compile. They
// are live in the binary, which still lints them; silenced for this copy only.
#[allow(dead_code)]
#[path = "../server/services/mod.rs"]
mod services;

mod pdf_text_sandbox {
    use super::services::pdf::pdf_page_graphics::{PageGraphics, PageLayout};
    use super::services::pdf::pdf_page_reading::PageReading;
    use super::services::pdf::pdf_text_sandbox::{
        DEFAULT_TIMEOUT, PageFit, PdfReading, PdfTextSandbox, fit_pages,
    };
    use lopdf::{Document, Object, Stream, dictionary};
    use std::time::Duration;

    /// The binary the child runs. Built by cargo before this test target runs.
    const CHILD_BIN: &str = env!("CARGO_BIN_EXE_insight_forge");

    fn sandbox() -> PdfTextSandbox {
        PdfTextSandbox::new(CHILD_BIN, DEFAULT_TIMEOUT)
    }

    /// Build a one-page PDF carrying `content`, with a font that declares
    /// `encoding` (`None` for a well-formed font with no `/Encoding` entry).
    fn make_pdf(content: &[u8], encoding: Option<&str>) -> Vec<u8> {
        let mut doc = Document::with_version("1.5");
        let pages_id = doc.new_object_id();

        let mut font = dictionary! {
            "Type" => "Font",
            "Subtype" => "Type1",
            "BaseFont" => "Helvetica",
        };
        if let Some(encoding) = encoding {
            font.set("Encoding", Object::Name(encoding.as_bytes().to_vec()));
        }
        let font_id = doc.add_object(font);

        let resources_id = doc.add_object(dictionary! {
            "Font" => dictionary! { "F1" => font_id },
        });
        let content_id = doc.add_object(Stream::new(dictionary! {}, content.to_vec()));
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
                "Kids" => vec![Object::from(page_id)],
                "Count" => 1,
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

    fn healthy_pdf() -> Vec<u8> {
        make_pdf(
            b"BT /F1 10 Tf 1 0 0 1 50 700 Tm (Pit Depth 4475) Tj ET\n",
            None,
        )
    }

    /// The same document, with the one poisoned font entry.
    fn panicking_pdf() -> Vec<u8> {
        make_pdf(
            b"BT /F1 10 Tf 1 0 0 1 50 700 Tm (Pit Depth 4475) Tj ET\n",
            Some("BogusEncoding"),
        )
    }

    // --- the fixture is genuine ------------------------------------------------

    #[test]
    fn the_panic_fixture_really_panics_in_process() {
        // `catch_unwind` works here because no profile of this crate sets
        // `panic = "abort"`. That is what makes the panic survivable in a test
        // and still not survivable in the server: in-process, nothing after
        // the call gets to run and choose the raster fallback. In the child
        // the panic hook turns it into a `SIGABRT`, the death contained below.
        let previous = std::panic::take_hook();
        std::panic::set_hook(Box::new(|_| {}));
        let outcome = std::panic::catch_unwind(|| {
            crate::services::pdf::pdf_text_extract::extract_page_text(&panicking_pdf())
        });
        std::panic::set_hook(previous);

        assert!(
            outcome.is_err(),
            "the fixture no longer panics pdf_extract in-process, so every containment \
             test below is now vacuous - find a new panic fixture before trusting them"
        );
    }

    // --- containment -----------------------------------------------------------

    #[tokio::test]
    async fn a_panicking_pdf_comes_back_read_via_pdftotext() {
        // Changed by #432: this input used to be the containment case (the child
        // aborts, the server reads `Unavailable` and falls back to vision). The
        // fallback child now stands between those two: the primary child still
        // aborts exactly as before, and `pdftotext` - which reads the same file
        // with one warning - hands back the layer the first extractor died on.
        // The containment property itself (the server survives a child dying by
        // signal) is exercised right here: the abort happens inside `extract`,
        // and the caller lives to read the recovery.
        let outcome = sandbox().extract(&panicking_pdf()).await;

        match outcome {
            PdfReading::Read(pages) => {
                assert_eq!(pages.len(), 1);
                assert!(
                    pages[0].text.contains("Pit Depth 4475"),
                    "the recovered layer lost the callout: {:?}",
                    pages[0].text
                );
            }
            PdfReading::Unavailable(reason) => {
                panic!("pdftotext could not recover the poisoned font: {reason}")
            }
        }
    }

    #[tokio::test]
    async fn the_server_still_extracts_after_a_child_has_aborted() {
        // The point of the process boundary: the abort above is confined to the
        // child. This test is running in the process that survived it.
        let sandbox = sandbox();
        let _ = sandbox.extract(&panicking_pdf()).await;

        match sandbox.extract(&healthy_pdf()).await {
            PdfReading::Read(pages) => {
                assert_eq!(pages.len(), 1);
                assert!(pages[0].text.contains("Pit Depth 4475"));
            }
            PdfReading::Unavailable(reason) => {
                panic!("healthy PDF came back unavailable: {reason}")
            }
        }
    }

    #[tokio::test]
    async fn a_slow_child_is_killed_at_the_timeout() {
        // A timeout no process can meet stands in for a non-terminating decode,
        // which is the other failure `catch_unwind` could never have handled.
        let sandbox = PdfTextSandbox::new(CHILD_BIN, Duration::from_millis(1));

        match sandbox.extract(&healthy_pdf()).await {
            PdfReading::Unavailable(reason) => assert!(
                reason.contains("timed out"),
                "expected a timeout, got: {reason}"
            ),
            PdfReading::Read(_) => {
                panic!("a 1ms budget produced a full extraction - the timeout is not wired up")
            }
        }
    }

    // --- the happy path, which is also the stdout-purity gate ------------------

    #[tokio::test]
    async fn a_healthy_pdf_round_trips_through_the_child() {
        // The child's stdout is the transport, so this fails the moment anything
        // else in the binary prints to stdout before the JSON: the parse breaks and
        // the outcome becomes Unavailable. It is the standing guard on that.
        match sandbox().extract(&healthy_pdf()).await {
            PdfReading::Read(pages) => {
                assert_eq!(pages.len(), 1);
                assert_eq!(pages[0].page_number, 1);
                assert!(
                    pages[0].text.contains("Pit Depth 4475"),
                    "callout lost crossing the process boundary: {:?}",
                    pages[0].text
                );
            }
            PdfReading::Unavailable(reason) => {
                panic!("healthy PDF came back unavailable: {reason}")
            }
        }
    }

    #[tokio::test]
    async fn the_child_agrees_with_the_in_process_extractor() {
        // The boundary must be transparent: same bytes in, same text out. A
        // serialisation that dropped a page or mangled the text would pass every
        // test above.
        let pdf = healthy_pdf();
        let direct =
            crate::services::pdf::pdf_text_extract::extract_page_text(&pdf).expect("direct");

        match sandbox().extract(&pdf).await {
            PdfReading::Read(pages) => {
                assert_eq!(pages.len(), direct.len());
                for (sandboxed, direct) in pages.iter().zip(direct.iter()) {
                    assert_eq!(sandboxed.page_number, direct.page_number);
                    assert_eq!(sandboxed.text, direct.text);
                }
            }
            PdfReading::Unavailable(reason) => {
                panic!("healthy PDF came back unavailable: {reason}")
            }
        }
    }

    // --- ordinary bad input is not an alarm ------------------------------------

    #[tokio::test]
    async fn bytes_that_are_not_a_pdf_are_unavailable_not_a_crash() {
        match sandbox().extract(b"not a pdf at all").await {
            PdfReading::Unavailable(reason) => assert!(
                reason.contains("unparseable"),
                "a corrupt attachment should exit cleanly, not blow up: {reason}"
            ),
            PdfReading::Read(_) => panic!("extracted text from 16 bytes of prose"),
        }
    }

    #[tokio::test]
    async fn an_empty_upload_is_unavailable_not_a_crash() {
        match sandbox().extract(b"").await {
            PdfReading::Unavailable(reason) => assert!(
                reason.contains("unparseable"),
                "an empty upload should exit cleanly: {reason}"
            ),
            PdfReading::Read(_) => panic!("extracted text from zero bytes"),
        }
    }

    // --- the failure modes callers depend on -----------------------------------

    #[tokio::test]
    async fn a_missing_child_binary_degrades_instead_of_erroring() {
        // Extraction is an optimisation, so even a broken deployment must leave the
        // upload path working rather than surfacing an error a caller might `?`.
        let sandbox = PdfTextSandbox::new("/nonexistent/insight_forge", DEFAULT_TIMEOUT);

        match sandbox.extract(&healthy_pdf()).await {
            PdfReading::Unavailable(reason) => assert!(
                reason.contains("spawn failed"),
                "expected a spawn failure, got: {reason}"
            ),
            PdfReading::Read(_) => panic!("a nonexistent binary produced text"),
        }
    }

    #[test]
    fn unavailable_reports_no_pages() {
        // `pages()` is what a caller routing on page count uses; it must not make
        // an unavailable text layer look like a document with no text.
        assert!(
            PdfReading::Unavailable("whatever".into())
                .pages()
                .is_empty()
        );
    }

    // --- #432: the incident shape and the graphics-only child -------------------

    /// The same one-page document, with a Form XObject declared in resources and
    /// drawn in the content stream, whose object does not exist.
    ///
    /// This is the shape of the incident: a real submission
    /// (`Design-Calculations-For-RC-Slab-Level-1.pdf`, Trello card 432) carries a
    /// dangling Form XObject named `BBA12` - left by Acrobat's Optimizer - and
    /// `pdf-extract 0.12.1` panics at src/lib.rs:204 with the bare name as the
    /// payload the moment the `Do` operator names it. Poppler prints
    /// `Syntax Error: XObject 'BBA12' is unknown` to stderr and extracts the file
    /// cleanly.
    fn dangling_xobject_pdf() -> Vec<u8> {
        let mut doc = Document::with_version("1.5");
        let pages_id = doc.new_object_id();

        let font_id = doc.add_object(dictionary! {
            "Type" => "Font",
            "Subtype" => "Type1",
            "BaseFont" => "Helvetica",
        });
        let resources_id = doc.add_object(dictionary! {
            "Font" => dictionary! { "F1" => font_id },
            "XObject" => dictionary! { "BBA12" => Object::Reference((99u32, 0u16)) },
        });
        let content_id = doc.add_object(Stream::new(
            dictionary! {},
            b"BT /F1 10 Tf 1 0 0 1 50 700 Tm (Pit Depth 4475) Tj ET\nq /BBA12 Do Q\n".to_vec(),
        ));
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
                "Kids" => vec![Object::from(page_id)],
                "Count" => 1,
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

    /// The canary for the fixture above: if `pdf-extract` ever stops dying on a
    /// dangling Form XObject, the recovery test below would pass through the
    /// primary child and prove nothing about the fallback.
    #[test]
    fn the_dangling_xobject_fixture_really_kills_the_primary_path() {
        let previous = std::panic::take_hook();
        std::panic::set_hook(Box::new(|_| {}));
        let outcome = std::panic::catch_unwind(|| {
            crate::services::pdf::pdf_text_extract::extract_page_text(&dangling_xobject_pdf())
        });
        std::panic::set_hook(previous);

        assert!(
            outcome.is_err(),
            "the fixture no longer kills pdf_extract in-process, so the recovery \
             test is no longer exercising the fallback - find a new fixture"
        );
    }

    /// The incident, end to end: a file whose structure aborts the primary child
    /// comes back with its text layer read anyway.
    #[tokio::test]
    async fn a_dangling_xobject_pdf_is_recovered_by_pdftotext() {
        match sandbox().extract(&dangling_xobject_pdf()).await {
            PdfReading::Read(pages) => {
                assert_eq!(pages.len(), 1);
                assert!(
                    pages[0].text.contains("Pit Depth 4475"),
                    "the recovered layer lost the callout: {:?}",
                    pages[0].text
                );
            }
            PdfReading::Unavailable(reason) => {
                panic!("pdftotext could not recover the dangling XObject: {reason}")
            }
        }
    }

    /// The graphics-only child measures what a page draws and reads no text, so
    /// its pages are the stand-in a document with a dead text layer is built
    /// from: count-aligned, empty of text, carrying graphics and layout.
    #[tokio::test]
    async fn the_graphics_child_measures_pages_without_reading_text() {
        let pdf = healthy_pdf();
        let rendered = crate::services::pdf::pdf_text_extract::extract_page_text(&pdf)
            .expect("the healthy pdf reads")
            .len();

        match sandbox().extract_graphics(&pdf).await {
            PdfReading::Read(pages) => {
                assert_eq!(pages.len(), rendered);
                for page in pages {
                    assert!(
                        page.text.is_empty(),
                        "the graphics child must not read text: {:?}",
                        page.text
                    );
                }
            }
            PdfReading::Unavailable(reason) => {
                panic!("the graphics child could not measure a healthy pdf: {reason}")
            }
        }
    }

    /// The incident file, measured: the dangling reference must cost the
    /// graphics child nothing, because this child is what a document with a dead
    /// text layer falls back to and the incident's pages are exactly what the
    /// register needs measured.
    #[tokio::test]
    async fn the_graphics_child_tolerates_the_dangling_xobject() {
        match sandbox().extract_graphics(&dangling_xobject_pdf()).await {
            PdfReading::Read(pages) => {
                assert_eq!(pages.len(), 1);
                assert_eq!(pages[0].page_number, 1);
            }
            PdfReading::Unavailable(reason) => {
                panic!("the graphics child died on the incident shape: {reason}")
            }
        }
    }

    // --- fit_pages: may the layer be paired with the renders at all -----------

    fn pages(texts: &[&str]) -> Vec<PageReading> {
        texts
            .iter()
            .enumerate()
            .map(|(i, t)| PageReading {
                page_number: i as u32 + 1,
                text: (*t).to_string(),
                graphics: PageGraphics::default(),
                layout: PageLayout::default(),
            })
            .collect()
    }

    /// The ordinary document: one extracted page per rendered page.
    #[test]
    fn a_page_for_every_render_is_usable() {
        let fit = fit_pages(pages(&["one", "two", "three"]), 3);
        assert_eq!(fit, PageFit::Usable(pages(&["one", "two", "three"])));
    }

    /// The guard that matters. `lopdf` numbers the pages and `pdftoppm` renders
    /// them; nothing makes them agree by construction, and pairing a disagreement
    /// would put page 6's dimensions under page 7's drawing with no visible sign.
    #[test]
    fn fewer_extracted_pages_than_renders_is_rejected() {
        assert_eq!(
            fit_pages(pages(&["one", "two"]), 3),
            PageFit::CountMismatch {
                extracted: 2,
                rendered: 3
            }
        );
    }

    /// Rejected in the other direction too: an extra extracted page shifts every
    /// pairing after it just as badly as a missing one.
    #[test]
    fn more_extracted_pages_than_renders_is_rejected() {
        assert_eq!(
            fit_pages(pages(&["one", "two", "three", "four"]), 3),
            PageFit::CountMismatch {
                extracted: 4,
                rendered: 3
            }
        );
    }

    /// A scan. Counts agree, so the mismatch guard says nothing; the layer is
    /// still worthless and must not dress every page with an empty authoritative
    /// block.
    #[test]
    fn a_layer_that_is_blank_on_every_page_is_rejected() {
        assert_eq!(
            fit_pages(pages(&["", "   ", "\n\t "]), 3),
            PageFit::AllBlank
        );
    }

    /// The mixed document, which is most of them: a drawing sheet with no text
    /// beside specification pages with plenty. One page carrying text is enough,
    /// and the blank pages must survive as blanks rather than being dropped and
    /// shifting the pages after them.
    #[test]
    fn one_page_with_text_keeps_the_whole_layer_positions_intact() {
        let fit = fit_pages(pages(&["", "callouts here", ""]), 3);
        assert_eq!(fit, PageFit::Usable(pages(&["", "callouts here", ""])));
    }

    /// A zero-page render pairs with a zero-page layer without claiming to be
    /// usable: there is nothing to be authoritative about.
    #[test]
    fn an_empty_document_is_not_usable() {
        assert_eq!(fit_pages(Vec::new(), 0), PageFit::AllBlank);
    }
}
