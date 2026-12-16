// handlers/user_input/tests.rs
//
// Regressions for #9: pasting a URL list into the terminal lost entries three
// different ways. The tty discarded any line of 1024 bytes or more, CRLF left a
// carriage return inside the URL, and the first blank line ended the whole
// paste. These drive the real non-tty reader; the tty cap itself is removed by
// clearing ICANON, measured in the issue.

use super::{clean_line, take_complete_lines, urls_from_reader};
use std::io::Cursor;

/// The reader the piped path uses, over an in-memory block.
fn parse(text: &str) -> Vec<String> {
    urls_from_reader(Cursor::new(text.to_string())).unwrap()
}

/// A CRLF paste used to push the trailing `\r` into the URL, so the scrape
/// failed on an otherwise valid link.
#[test]
fn crlf_paste_yields_clean_urls() {
    let urls = parse("https://a.example/one\r\nfile:///tmp/two.pdf\r\n");
    assert_eq!(urls, vec!["https://a.example/one", "file:///tmp/two.pdf"]);
    assert!(urls.iter().all(|u| !u.contains('\r')));
}

/// The old loop broke on the first blank line, dropping the whole tail of a
/// paste with spacing in it.
#[test]
fn interior_blank_lines_do_not_end_the_list() {
    assert_eq!(
        parse("https://a.example/one\n\n\nhttps://a.example/two\n\nfile:///tmp/three.pdf\n"),
        vec![
            "https://a.example/one",
            "https://a.example/two",
            "file:///tmp/three.pdf"
        ]
    );
}

#[test]
fn surrounding_whitespace_is_stripped() {
    assert_eq!(
        clean_line("  file:///tmp/a.pdf \t"),
        Some("file:///tmp/a.pdf".to_string())
    );
}

#[test]
fn blank_and_whitespace_only_lines_are_skipped() {
    assert_eq!(clean_line(""), None);
    assert_eq!(clean_line("   "), None);
    assert_eq!(clean_line("\r"), None);
    assert_eq!(clean_line("\t \r"), None);
}

/// The canonical line discipline discarded a line of 1024 bytes or more whole.
/// The reader must not introduce a cap of its own at that boundary.
#[test]
fn a_line_at_and_past_the_canonical_cap_survives() {
    for len in [1023usize, 1024, 2048, 4000] {
        let url = format!("https://a.example/{}", "x".repeat(len));
        let urls = parse(&format!("{url}\n"));
        assert_eq!(urls.len(), 1, "lost a {len}-byte line");
        assert_eq!(urls[0], url);
    }
}

/// The reported repro: the 300-entry reg-libraries list, pasted as one burst.
#[test]
fn the_300_entry_list_arrives_with_its_count_intact() {
    let paste: String = (1..=300)
        .map(|i| format!("file:///Users/adolfousierstudio/Downloads/reg-libraries/A/en.{i}.pdf\n"))
        .collect();

    let urls = parse(&paste);
    assert_eq!(urls.len(), 300);
    assert!(urls.iter().all(|u| u.starts_with("file:///")));
    assert_eq!(
        urls[299],
        "file:///Users/adolfousierstudio/Downloads/reg-libraries/A/en.300.pdf"
    );
}

/// A long line and a 300-entry list in the same block, with blank lines between
/// sections, which is the shape that used to lose its tail.
#[test]
fn mixed_paste_keeps_every_entry() {
    let long = format!("https://a.example/{}\n", "y".repeat(4000));
    let mut paste = String::from("file:///tmp/first.pdf\n\n");
    paste.push_str(&long);
    paste.push('\n');
    for i in 0..299 {
        paste.push_str(&format!("file:///tmp/doc_{i}.pdf\n"));
    }

    let urls = parse(&paste);
    assert_eq!(urls.len(), 301);
    assert_eq!(urls[0], "file:///tmp/first.pdf");
    assert_eq!(urls[1].len(), 4000 + "https://a.example/".len());
    assert_eq!(urls[300], "file:///tmp/doc_298.pdf");
}

/// main.rs dispatches on this prefix, so the reader must hand it over intact.
#[test]
fn sitemap_prefix_survives() {
    assert_eq!(
        parse("sitemap:https://example.com/sitemap.xml\n"),
        vec!["sitemap:https://example.com/sitemap.xml"]
    );
}

/// A paste whose last line has no trailing newline still counts.
#[test]
fn final_line_without_newline_is_kept() {
    assert_eq!(
        parse("file:///tmp/a.pdf\nfile:///tmp/b.pdf"),
        vec!["file:///tmp/a.pdf", "file:///tmp/b.pdf"]
    );
}

#[test]
fn empty_input_yields_no_urls() {
    assert!(parse("").is_empty());
    assert!(parse("\n\n \n").is_empty());
}

/// A terminal writes a paste in fixed-size byte chunks that land MID-LINE, not
/// on line boundaries. The tty reader buffers across reads, so every URL must
/// reassemble exactly no matter where the chunk edges fall.
#[test]
fn mid_line_byte_chunks_reassemble_every_url() {
    let base = "file:///Users/adolfousierstudio/Downloads/reg-libraries/A/";
    let names = [
        "BS_EN_771-1.pdf",
        "BS_EN_771-2.pdf",
        "BSI_PD_6702-1.pdf",
        "BSI_PD_6705-3.pdf",
    ];
    let paste: String = names.iter().map(|n| format!("{base}{n}\n")).collect();
    let want: Vec<String> = names.iter().map(|n| format!("{base}{n}")).collect();

    for chunk in [1usize, 7, 64, 256, 1024] {
        let mut pending: Vec<u8> = Vec::new();
        let mut got: Vec<String> = Vec::new();
        for part in paste.as_bytes().chunks(chunk) {
            pending.extend_from_slice(part);
            got.extend(
                take_complete_lines(&mut pending)
                    .into_iter()
                    .filter_map(|l| clean_line(&l)),
            );
        }
        got.extend(clean_line(&String::from_utf8_lossy(&pending)));
        assert_eq!(got, want, "lost or mangled a url at chunk size {chunk}");
    }
}

/// Only complete lines are drained. A partial tail stays buffered for the next
/// read instead of being emitted as a truncated URL.
#[test]
fn partial_tail_is_kept_for_the_next_read() {
    let mut pending = b"https://a.example/one\nhttps://a.example/tw".to_vec();
    assert_eq!(
        take_complete_lines(&mut pending),
        vec!["https://a.example/one"]
    );
    assert_eq!(pending, b"https://a.example/tw".to_vec());

    pending.extend_from_slice(b"o\n");
    assert_eq!(
        take_complete_lines(&mut pending),
        vec!["https://a.example/two"]
    );
    assert!(pending.is_empty());
}

/// The exact line reported in #9: BSI_PD_6702-1.pdf rendered on screen as
/// "Downlo02-1.pdf". Exhaustive over every chunk boundary, so no split point
/// can truncate or corrupt it.
#[test]
fn the_reported_victim_url_survives_every_chunk_boundary() {
    let victim = "file:///Users/adolfousierstudio/Downloads/reg-libraries/A/BSI_PD_6702-1.pdf";
    let paste = format!("{victim}\n");

    for chunk in 1..=paste.len() {
        let mut pending: Vec<u8> = Vec::new();
        let mut got: Vec<String> = Vec::new();
        for part in paste.as_bytes().chunks(chunk) {
            pending.extend_from_slice(part);
            got.extend(
                take_complete_lines(&mut pending)
                    .into_iter()
                    .filter_map(|l| clean_line(&l)),
            );
        }
        got.extend(clean_line(&String::from_utf8_lossy(&pending)));
        assert_eq!(got, vec![victim.to_string()], "mangled at chunk {chunk}");
    }
}
