// handlers/user_input/tests.rs
//
// Regressions for #9: pasting a URL list into the terminal lost entries three
// different ways. The tty discarded any line of 1024 bytes or more, CRLF left a
// carriage return inside the URL, and the first blank line ended the whole
// paste. These drive the real non-tty reader; the tty cap itself is removed by
// clearing ICANON, measured in the issue.

use super::{clean_line, urls_from_reader};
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
