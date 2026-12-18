// services/pdf/pdf_text_sandbox.rs - process isolation for PDF text-layer extraction.
//
// `pdf_extract` reaches roughly a hundred `panic!` / `unwrap` / `expect` sites
// while decoding a font program, and several of them are reachable from file
// content alone: a font whose `/Encoding` names something outside the three
// tables the crate knows hits `panic!("unexpected encoding ...")` at
// pdf-extract-0.12.1/src/lib.rs:359, which `tests/pdf_text_sandbox_tests.rs`
// reproduces from a 5-object PDF.
//
// Called in-process, that panic is raised on whatever thread ran the extractor
// and unwinds out of the caller, so no code after the call runs and nothing
// gets to decide "read this page with vision instead". A build that sets
// `panic = "abort"` makes it a direct kill: an immediate `SIGABRT` of the whole
// server, taking every in-flight request with it. This crate sets no such
// profile, so today it would be the first shape, and the boundary is what
// keeps adding that one line from turning it into the second.
//
// So extraction does not run in the server process. The server re-execs its own
// binary with `EXTRACT_ARG`, streams the PDF to the child's stdin and reads the
// result back as JSON on its stdout. Re-execing *this* binary rather than a
// second `[[bin]]` target means the child cannot drift from the parent's
// version and `Dockerfile` needs no extra artifact.
//
// The process boundary buys two more containments the same input can produce
// and `catch_unwind` could never have handled even with unwinding enabled:
// a non-terminating decode loop (bounded by `timeout`, the child is killed) and
// an allocation blow-up (confined to a process whose death is an exit status).
//
// Extraction is an optimisation over the raster path, never a precondition for
// it, so no failure here is an error the caller can propagate: every outcome is
// a `PdfReading` and the caller is expected to fall back to vision on
// `Unavailable`. Returning a `Result` would invite a `?` at the call site and
// let a corrupt attachment fail a document that would otherwise have succeeded.

use crate::services::pdf::pdf_page_graphics::measure_page;
use crate::services::pdf::pdf_page_reading::{PageReading, read_pages};
use crate::services::pdf::pdf_text_extract::sanitize_text_layer;
use log::{LevelFilter, debug, info, warn};
use serde::{Deserialize, Serialize};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::time::Duration;
use tokio::io::AsyncWriteExt;
use tokio::process::Command;

/// The argv the binary answers to when it is being run as an extraction child.
/// Handled as the first statement of `main`, before logging is configured:
/// `server/log4rs.yaml` writes its console appender to stdout, and stdout is
/// the result channel.
pub const EXTRACT_ARG: &str = "--extract-pdf-text";

/// The argv the binary answers to when it is the pdftotext fallback child:
/// same stdin-to-stdout contract as `EXTRACT_ARG`, poppler instead of
/// `pdf-extract` (#432).
pub const EXTRACT_FALLBACK_ARG: &str = "--extract-pdf-text-fallback";

/// The argv the binary answers to when it is the graphics-only child: lopdf
/// measures what each page draws and no text extraction runs at all (#432).
pub const EXTRACT_GRAPHICS_ARG: &str = "--extract-pdf-graphics";

/// The child parsed its input but the bytes are not a PDF it can read. An
/// ordinary outcome for a corrupt attachment, not a defect, and logged as such.
const EXIT_UNPARSEABLE: i32 = 11;

/// The child could not read its input or could not write its result.
const EXIT_IO: i32 = 12;

/// Wall-clock ceiling for one document.
///
/// Measured in TrueLens on the 14-document, 484-page corpus at
/// ~/Downloads/reg-libraries/upload, through this same extraction code built
/// `--release`: 6.7s for the whole set, worst single document 3.47s. 60s is
/// ~17x that worst case, which is room for a document worse than anything we
/// hold and none at all for a file that never finishes.
///
/// Cost tracks decompressed content-stream volume, not page count or file size.
/// The 3.47s outlier is Passive-Fire-Protection-to-Building-Services-Layout-Plans.pdf:
/// 30 pages, 20 MB on disk, **131 MB** of content streams once inflated. The
/// 136-page, 20 MB Windows-Doors submission next to it takes 0.41s.
///
/// Do not recalibrate this against a debug build. The same corpus takes 117s
/// unoptimised and that outlier alone takes 92s - 27x - so a local measurement
/// will argue for a timeout the server does not need.
pub const DEFAULT_TIMEOUT: Duration = Duration::from_secs(60);

/// What the child writes to stdout on success. Framed as a struct rather than a
/// bare array so a later field (timings, a truncation flag) is not a breaking
/// change to the wire format.
#[derive(Debug, Serialize, Deserialize)]
struct SandboxOutput {
    pages: Vec<PageReading>,
}

/// Decode a child's stdout into page readings, with the control-character
/// guard applied. The one door every child mode's output crosses.
///
/// `extract_page_text` already sanitizes the layer it produces, so the primary
/// child arrives clean. The pdftotext fallback does not: it copies poppler's
/// stdout straight into `PageReading.text`, and poppler emits a font's unmapped
/// codes verbatim. `pdftotext BS_EN_13670-2009.pdf -` yields 112 U+0003 in the
/// contents dot leaders, and all 112 reached the delivered markdown, because
/// that file is one the primary child died on and the fallback read (#6's
/// guard, second path).
///
/// The guard lives here rather than in each child so a fourth extraction mode
/// cannot forget it. The bug class is "a new producer skipped the boundary";
/// this is the boundary every producer's output crosses, so the class is closed
/// rather than the one instance patched.
///
/// Private-use glyphs are deliberately kept. They are the evidence the
/// readability gate needs to send the page to vision: stripping them here would
/// hide the broken font map and ship a page whose symbols are silently missing.
fn decode_child_pages(stdout: &[u8]) -> Result<Vec<PageReading>, serde_json::Error> {
    let mut parsed: SandboxOutput = serde_json::from_slice(stdout)?;
    for page in &mut parsed.pages {
        page.text = sanitize_text_layer(std::mem::take(&mut page.text));
    }
    Ok(parsed.pages)
}

/// The outcome of asking what a document's pages say and draw.
#[derive(Debug, Clone)]
pub enum PdfReading {
    /// Per-page text and graphics, in the page order `lopdf` reports. A page
    /// whose content stream could not be processed is present with empty text
    /// and no graphics, so page numbers stay aligned with the `page-{n}.png`
    /// files the raster path produces.
    Read(Vec<PageReading>),
    /// Nothing usable was read. The caller must fall back to the raster path.
    /// The string is the reason, for the log only - it is never
    /// customer-facing.
    Unavailable(String),
}

/// Whether an extracted text layer can be paired with the pages the raster
/// path rendered.
///
/// Separate from the extraction itself because it is the half that decides
/// whether the feature does anything, and a decision that only exists inside
/// an `async fn` on a service holding a database pool and an object store is a
/// decision no test will ever reach.
#[derive(Debug, PartialEq)]
pub enum PageFit {
    /// Page readings, positionally aligned with the rendered pages.
    Usable(Vec<PageReading>),
    /// `lopdf` numbered the pages and `pdftoppm` rendered them, and nothing in
    /// the codebase makes those two agree by construction. Pairing them anyway
    /// would caption page 7 with the text of page 6 and would not show up
    /// anywhere in the output, so a disagreement discards the whole layer.
    CountMismatch { extracted: usize, rendered: usize },
    /// A scan: every page rendered, none of them carry text. Ordinary, not a
    /// defect, and the vision path already handles it.
    AllBlank,
}

/// Decide whether `pages` can be paired with `rendered_pages` rendered images.
pub fn fit_pages(pages: Vec<PageReading>, rendered_pages: usize) -> PageFit {
    if pages.len() != rendered_pages {
        return PageFit::CountMismatch {
            extracted: pages.len(),
            rendered: rendered_pages,
        };
    }
    if pages.iter().all(|page| page.text.trim().is_empty()) {
        return PageFit::AllBlank;
    }
    PageFit::Usable(pages)
}

/// Runs text extraction in a child process.
pub struct PdfTextSandbox {
    exe: PathBuf,
    timeout: Duration,
}

impl PdfTextSandbox {
    /// Use an explicit binary. Tests pass `env!("CARGO_BIN_EXE_insight_forge")`,
    /// because under `cargo test` `current_exe()` is the test harness and
    /// re-execing it would run the test binary, not the extractor.
    pub fn new(exe: impl AsRef<Path>, timeout: Duration) -> Self {
        Self {
            exe: exe.as_ref().to_path_buf(),
            timeout,
        }
    }

    /// Re-exec this same binary, so the child is always the same build.
    pub fn for_this_process(timeout: Duration) -> Result<Self, std::io::Error> {
        Ok(Self::new(std::env::current_exe()?, timeout))
    }

    /// Extract the text layer of every page, out of process.
    ///
    /// Never fails: a child that aborts, hangs, exits non-zero or writes
    /// something other than the agreed JSON all land on `Unavailable`.
    ///
    /// Two attempts, in order (#432). The first runs the `pdf-extract` path;
    /// when it dies - the crate reaches roughly a hundred panic sites from
    /// file content alone, and a dangling Form XObject reference is enough -
    /// the second asks `pdftotext` for the same layer. Poppler warns about an
    /// object it cannot resolve and carries on, which is exactly the
    /// difference that matters: the same file that aborts one extractor
    /// extracts cleanly under the other. Each attempt gets the full timeout,
    /// so a document that hangs both costs `2 * timeout` once, on a path
    /// nothing before this reached.
    pub async fn extract(&self, pdf_bytes: &[u8]) -> PdfReading {
        match self.run_child(EXTRACT_ARG, pdf_bytes).await {
            PdfReading::Read(pages) => PdfReading::Read(pages),
            PdfReading::Unavailable(reason) => {
                match self.run_child(EXTRACT_FALLBACK_ARG, pdf_bytes).await {
                    PdfReading::Read(pages) => {
                        info!(
                            "[PDF Text] pdf-extract could not read the file ({}); pdftotext recovered the text layer",
                            reason
                        );
                        PdfReading::Read(pages)
                    }
                    PdfReading::Unavailable(fallback_reason) => PdfReading::Unavailable(format!(
                        "{}; pdftotext fallback also failed: {}",
                        reason, fallback_reason
                    )),
                }
            }
        }
    }

    /// One child, one mode. Never fails; every outcome is a `PdfReading`.
    pub(crate) async fn run_child(&self, arg: &str, pdf_bytes: &[u8]) -> PdfReading {
        let mut child = match Command::new(&self.exe)
            .arg(arg)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            // If `timeout` below cancels the wait, the `Child` is dropped with
            // the future; this is what actually kills a hung decode.
            .kill_on_drop(true)
            .spawn()
        {
            Ok(child) => child,
            Err(e) => {
                warn!(
                    "[PDF Text] Could not spawn the extraction child at {}: {}",
                    self.exe.display(),
                    e
                );
                return PdfReading::Unavailable(format!("spawn failed: {}", e));
            }
        };

        // The input has to be written while the output is being drained. A
        // sequential write would deadlock the moment a document's JSON is
        // larger than the stdout pipe buffer: the child blocks writing, we
        // block writing, neither side reads.
        if let Some(mut stdin) = child.stdin.take() {
            let bytes = pdf_bytes.to_vec();
            tokio::spawn(async move {
                // A write error here means the child is already gone, which the
                // exit status below reports with more precision than this would.
                let _ = stdin.write_all(&bytes).await;
                let _ = stdin.shutdown().await;
            });
        }

        let output = match tokio::time::timeout(self.timeout, child.wait_with_output()).await {
            Ok(Ok(output)) => output,
            Ok(Err(e)) => {
                warn!("[PDF Text] Extraction child could not be waited on: {}", e);
                return PdfReading::Unavailable(format!("wait failed: {}", e));
            }
            Err(_) => {
                warn!(
                    "[PDF Text] Extraction child exceeded {}s and was killed",
                    self.timeout.as_secs()
                );
                return PdfReading::Unavailable(format!(
                    "timed out after {}s",
                    self.timeout.as_secs()
                ));
            }
        };

        let stderr = String::from_utf8_lossy(&output.stderr);
        let stderr = stderr.trim();

        match output.status.code() {
            Some(0) => match decode_child_pages(&output.stdout) {
                Ok(pages) => PdfReading::Read(pages),
                Err(e) => {
                    // Reached if anything else ever writes to the child's
                    // stdout. The happy-path test is the standing guard.
                    warn!(
                        "[PDF Text] Extraction child exited 0 but its output was not the agreed JSON: {}",
                        e
                    );
                    PdfReading::Unavailable(format!("unreadable child output: {}", e))
                }
            },
            Some(EXIT_UNPARSEABLE) => {
                debug!("[PDF Text] No readable text layer: {}", stderr);
                PdfReading::Unavailable(format!("unparseable PDF: {}", stderr))
            }
            Some(EXIT_IO) => {
                warn!("[PDF Text] Extraction child failed on I/O: {}", stderr);
                PdfReading::Unavailable(format!("child I/O error: {}", stderr))
            }
            Some(code) => {
                warn!(
                    "[PDF Text] Extraction child exited {} - treating as image-only: {}",
                    code, stderr
                );
                PdfReading::Unavailable(format!("child exited {}: {}", code, stderr))
            }
            // No exit code means a signal. That is the `SIGABRT` the child's
            // panic hook raises for a decode panic, and it is also what the
            // OOM killer leaves behind.
            None => {
                warn!(
                    "[PDF Text] Extraction child was terminated by a signal - treating as image-only: {}",
                    stderr
                );
                PdfReading::Unavailable(format!("child terminated by a signal: {}", stderr))
            }
        }
    }
}

/// Containment must not depend on the build profile. This crate sets no
/// `panic` strategy, so without this hook a decode panic would unwind out of
/// `main` and exit 101, and the parent's signal branch - the one a killed
/// child lands on - would never be exercised by any test we can run. The hook
/// makes every build, with or without a later `panic = "abort"`, raise the
/// same `SIGABRT`. Shared by every child mode.
fn install_child_panic_hook() {
    std::panic::set_hook(Box::new(|info| {
        eprintln!("[PDF Text][child] panic during extraction: {}", info);
        std::process::abort();
    }));
}

/// The child's only logger: stderr, because stdout carries the result.
fn init_child_logging() {
    use log4rs::append::console::{ConsoleAppender, Target};
    use log4rs::config::{Appender, Config, Logger, Root};

    let stderr = ConsoleAppender::builder().target(Target::Stderr).build();
    // A child that cannot get a logger still extracts: every report in a
    // child entry point goes through `eprintln!`, which needs none installed.
    if let Ok(config) = Config::builder()
        .appender(Appender::builder().build("stderr", Box::new(stderr)))
        .logger(Logger::builder().build("pdf_extract", LevelFilter::Off))
        .build(Root::builder().appender("stderr").build(LevelFilter::Warn))
    {
        let _ = log4rs::init_config(config);
    }
}

/// The child's only input. Stderr on failure, never stdout.
fn read_pdf_stdin() -> Vec<u8> {
    let mut pdf_bytes = Vec::new();
    if let Err(e) = std::io::stdin().read_to_end(&mut pdf_bytes) {
        eprintln!("[PDF Text][child] could not read the PDF from stdin: {}", e);
        std::process::exit(EXIT_IO);
    }
    pdf_bytes
}

/// Write the result and leave. Stdout is the result channel, so an encode or
/// write failure is an exit status the parent reports, not a log line.
fn emit_pages_or_die(pages: Vec<PageReading>) -> ! {
    let encoded = match serde_json::to_vec(&SandboxOutput { pages }) {
        Ok(encoded) => encoded,
        Err(e) => {
            eprintln!("[PDF Text][child] could not encode the result: {}", e);
            std::process::exit(EXIT_IO);
        }
    };

    let mut stdout = std::io::stdout();
    if let Err(e) = stdout.write_all(&encoded).and_then(|()| stdout.flush()) {
        eprintln!("[PDF Text][child] could not write the result: {}", e);
        std::process::exit(EXIT_IO);
    }

    std::process::exit(0);
}

/// Child entry point, `pdf-extract` mode: PDF in on stdin, JSON out on
/// stdout, never returns.
///
/// Called from `main` before any startup work, so this process has no config,
/// no database pool and none of `server/log4rs.yaml` - only a stderr logger,
/// because stdout carries the result.
pub fn run_extract_child() -> ! {
    install_child_panic_hook();
    init_child_logging();

    let pdf_bytes = read_pdf_stdin();

    let pages = match read_pages(&pdf_bytes) {
        Ok(pages) => pages,
        Err(e) => {
            eprintln!("[PDF Text][child] {}", e);
            std::process::exit(EXIT_UNPARSEABLE);
        }
    };

    emit_pages_or_die(pages);
}

/// Child entry point, pdftotext mode: the fallback for a file the
/// `pdf-extract` child died on (#432).
///
/// The two parsers fail differently, and that is the whole point.
/// `pdf-extract` treats any structure it did not expect as a reason to panic;
/// poppler treats the same structure as a stderr warning and extracts what it
/// can. A document carrying a dangling Form XObject reference aborts the
/// primary child and costs poppler one stderr line.
///
/// lopdf stays the authority on what a page IS - it numbers the pages and
/// measures the graphics - so the join and the output shape are identical to
/// the primary child's and the only thing `pdftotext` supplies is text. The
/// page-count guard is the pairing guard: a disagreement with lopdf means the
/// pages cannot be paired with the renders, so the layer is refused rather
/// than captioning page 7 with page 6's text.
pub fn run_extract_pdftotext_child() -> ! {
    install_child_panic_hook();
    init_child_logging();

    let pdf_bytes = read_pdf_stdin();

    let document = lopdf::Document::load_mem(&pdf_bytes).unwrap_or_else(|e| {
        eprintln!("[PDF Text][child] not a readable PDF structure: {}", e);
        std::process::exit(EXIT_UNPARSEABLE);
    });

    // The extraction runs inside a scope so the temp file is dropped - and
    // deleted - on every path through, including the error exits, which
    // `std::process::exit` would otherwise skip the destructor of. A leaked
    // temp file is document content sitting on disk for nothing.
    let outcome: Result<Vec<PageReading>, (i32, String)> = (|| {
        let pdf_path = tempfile::Builder::new()
            .prefix("insight-forge-extract-")
            .suffix(".pdf")
            .tempfile()
            .map_err(|e| (EXIT_IO, format!("could not create a temp file: {}", e)))?;
        use std::io::Write as _;
        pdf_path.as_file().write_all(&pdf_bytes).map_err(|e| {
            (
                EXIT_IO,
                format!("could not write the PDF to a temp file: {}", e),
            )
        })?;

        let output = std::process::Command::new("pdftotext")
            .arg(pdf_path.path())
            .arg("-")
            .output()
            .map_err(|e| {
                (
                    EXIT_UNPARSEABLE,
                    format!(
                        "pdftotext is not available on this deployment (poppler-utils): {}",
                        e
                    ),
                )
            })?;
        if !output.status.success() {
            return Err((
                EXIT_UNPARSEABLE,
                format!(
                    "pdftotext exited {}: {}",
                    output.status,
                    String::from_utf8_lossy(&output.stderr).trim()
                ),
            ));
        }

        // poppler separates pages with a form feed and writes one after the
        // last page too.
        let stdout = String::from_utf8_lossy(&output.stdout);
        let mut texts: Vec<&str> = stdout.split('\x0C').collect();
        if texts.last().is_some_and(|page| page.is_empty()) {
            texts.pop();
        }
        if texts.len() != document.get_pages().len() {
            return Err((
                EXIT_UNPARSEABLE,
                format!(
                    "pdftotext produced {} pages against lopdf's {}, refusing to guess the pairing",
                    texts.len(),
                    document.get_pages().len()
                ),
            ));
        }

        Ok(document
            .get_pages()
            .iter()
            .zip(texts.iter())
            .map(|((page_no, page_id), text)| {
                let (graphics, layout) = measure_page(&document, *page_id);
                PageReading {
                    page_number: *page_no,
                    text: (*text).to_string(),
                    graphics,
                    layout,
                    // pdftotext gives no baseline matrices, so the draw
                    // direction is unmeasured here: keep the render as-is.
                    rotation: 0,
                }
            })
            .collect())
    })();

    match outcome {
        Ok(pages) => emit_pages_or_die(pages),
        Err((code, message)) => {
            eprintln!("[PDF Text][child] {}", message);
            std::process::exit(code);
        }
    }
}

/// Child entry point, graphics-only mode: what each page draws, with no text
/// extraction at all (#432).
///
/// None of the `pdf-extract` decode surface that makes the sandbox necessary
/// even runs here - lopdf is the only parser, and its failures are `Result`s.
/// Every page reports, in lopdf's page order, with an empty text layer: this
/// child measures, it does not read.
pub fn run_extract_graphics_child() -> ! {
    install_child_panic_hook();
    init_child_logging();

    let pdf_bytes = read_pdf_stdin();

    let document = lopdf::Document::load_mem(&pdf_bytes).unwrap_or_else(|e| {
        eprintln!("[PDF Text][child] not a readable PDF structure: {}", e);
        std::process::exit(EXIT_UNPARSEABLE);
    });

    let pages: Vec<PageReading> = document
        .get_pages()
        .iter()
        .map(|(page_no, page_id)| {
            let (graphics, layout) = measure_page(&document, *page_id);
            PageReading {
                page_number: *page_no,
                text: String::new(),
                graphics,
                layout,
                // Graphics-only mode extracts no glyphs to measure direction.
                rotation: 0,
            }
        })
        .collect();

    emit_pages_or_die(pages);
}

#[cfg(test)]
mod tests;
