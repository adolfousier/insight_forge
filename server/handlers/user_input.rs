use anyhow::Result;

use std::io::{self, BufRead};

#[cfg(test)]
mod tests;

/// Bytes read per turn. A 300-entry file:// list is about 9 KB, so one read
/// usually takes the whole paste.
const CHUNK: usize = 64 * 1024;

pub fn get_user_input() -> Result<(String, usize, Vec<String>)> {
    println!("Enter name for the content directory:");
    let mut dir_name = String::new();
    io::stdin().read_line(&mut dir_name)?;
    let dir_name = dir_name.trim().to_string();

    println!("How many FAQs do you want per page?");
    let mut input = String::new();
    io::stdin().read_line(&mut input)?;
    let faq_count: usize = input.trim().parse()?;

    println!("Please paste the URLs to scrape (1 per line) or a sitemap URL.");
    println!(
        "If providing a sitemap URL, prefix it with 'sitemap:' (e.g., 'sitemap:https://example.com/sitemap.xml')"
    );
    println!("Paste the whole list, or type one URL per line and enter a blank line to finish:");

    let urls = read_url_block()?;

    Ok((dir_name, faq_count, urls))
}

/// One pasted or typed line, cleaned. `trim` removes the trailing `\r` that
/// `BufRead::lines` leaves behind on a CRLF paste, which used to travel into
/// the URL and fail the scrape (#9).
fn clean_line(raw: &str) -> Option<String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        None
    } else {
        Some(trimmed.to_string())
    }
}

fn read_url_block() -> io::Result<Vec<String>> {
    if unsafe { libc::isatty(libc::STDIN_FILENO) } == 1 {
        read_tty_urls()
    } else {
        read_piped_urls()
    }
}

/// Piped or redirected stdin. No tty, so no line discipline cap and no termios
/// to touch. Read to EOF and keep every non-blank line.
fn read_piped_urls() -> io::Result<Vec<String>> {
    urls_from_reader(io::stdin().lock())
}

/// The non-tty path, over any reader so it can be tested without a terminal.
fn urls_from_reader<R: BufRead>(reader: R) -> io::Result<Vec<String>> {
    let mut urls = Vec::new();
    for line in reader.lines() {
        if let Some(url) = clean_line(&line?) {
            urls.push(url);
        }
    }
    Ok(urls)
}

/// Restores the terminal's original termios when dropped, so an early return,
/// an error or a panic inside the URL block cannot leave the tty with ICANON
/// off.
struct CanonicalGuard {
    original: libc::termios,
}

impl Drop for CanonicalGuard {
    fn drop(&mut self) {
        unsafe {
            libc::tcsetattr(libc::STDIN_FILENO, libc::TCSANOW, &self.original);
        }
    }
}

/// Clears ICANON for the URL block. Returns None when the settings cannot be
/// read or written, in which case the caller falls back to the plain reader
/// rather than losing the paste.
///
/// Canonical mode caps a line at MAX_CANON (1024 bytes on macOS, newline
/// included) and discards the whole line past that, silently. Measured in #9:
/// a 1024-byte line delivers 0 bytes, the same line with ICANON cleared
/// delivers all of it.
fn leave_canonical_mode() -> Option<CanonicalGuard> {
    let mut original = unsafe { std::mem::zeroed::<libc::termios>() };
    if unsafe { libc::tcgetattr(libc::STDIN_FILENO, &mut original) } != 0 {
        return None;
    }

    let mut paste_mode = original;
    paste_mode.c_lflag &= !libc::ICANON;
    // ECHO off. The kernel echoes a paste straight back at the terminal, and
    // that echo path is what rendered a mangled line on screen while the bytes
    // we actually read were intact (#9). Printing the accepted URLs ourselves
    // means what he sees is exactly what we parsed, so the display can never
    // disagree with the data. Cost: no echo while typing, and backspace does
    // not erase during this one prompt. Both are restored straight after.
    paste_mode.c_lflag &= !libc::ECHO;
    paste_mode.c_cc[libc::VMIN] = 1;
    paste_mode.c_cc[libc::VTIME] = 0;

    if unsafe { libc::tcsetattr(libc::STDIN_FILENO, libc::TCSANOW, &paste_mode) } != 0 {
        return None;
    }

    Some(CanonicalGuard { original })
}

fn read_tty_urls() -> io::Result<Vec<String>> {
    let guard = match leave_canonical_mode() {
        Some(guard) => guard,
        None => return read_piped_urls(),
    };

    let urls = poll_url_block();

    drop(guard);
    urls
}

/// Waits for stdin to become readable. `timeout` is milliseconds, or -1 to
/// block. Returns false on timeout, hangup or error, so the caller stops.
fn wait_for_input(timeout: i32) -> io::Result<bool> {
    loop {
        let mut pfd = libc::pollfd {
            fd: libc::STDIN_FILENO,
            events: libc::POLLIN,
            revents: 0,
        };
        let ready = unsafe { libc::poll(&mut pfd, 1, timeout) };
        if ready < 0 {
            let err = io::Error::last_os_error();
            if err.raw_os_error() == Some(libc::EINTR) {
                continue;
            }
            return Err(err);
        }
        return Ok(ready > 0 && (pfd.revents & libc::POLLIN) != 0);
    }
}

/// Splits every complete `\n`-terminated line off the front of `pending` in one
/// pass and drains them, leaving any partial tail in place for the next read.
///
/// One pass matters: draining each line off the front of the Vec as it was
/// parsed was quadratic, and the memmove stalled the reads enough for the tty
/// queue to overflow mid-paste.
fn take_complete_lines(pending: &mut Vec<u8>) -> Vec<String> {
    let mut start = 0;
    let mut lines = Vec::new();
    while let Some(pos) = pending[start..].iter().position(|&b| b == b'\n') {
        let end = start + pos;
        lines.push(String::from_utf8_lossy(&pending[start..end]).into_owned());
        start = end + 1;
    }
    pending.drain(..start);
    lines
}

/// Reads the URL block off the tty.
///
/// It waits for the reader to finish, exactly as the canonical reader did: a
/// blank line, Ctrl-D, or EOF. Nothing here starts on a timer. An idle timeout
/// was tried and cut real pastes short, because a long list arrives in several
/// reads with gaps between them, and it started the scrape before the reader
/// had pressed enter.
///
/// A blank line inside a read that also carries URLs is spacing in the list,
/// not the end of it. A read carrying nothing but blank lines is the reader
/// pressing enter, and that finishes.
fn poll_url_block() -> io::Result<Vec<String>> {
    let mut urls = Vec::new();
    let mut pending: Vec<u8> = Vec::new();
    let mut chunk = [0u8; CHUNK];

    loop {
        if !wait_for_input(-1)? {
            break;
        }

        // Drain everything queued before parsing any of it. The tty input
        // queue is small, and parsing between reads let it overflow mid-paste,
        // which dropped bytes out of the middle of a URL.
        let mut arrived: Vec<u8> = Vec::new();
        let mut eof = false;
        loop {
            let read = unsafe {
                libc::read(
                    libc::STDIN_FILENO,
                    chunk.as_mut_ptr() as *mut libc::c_void,
                    chunk.len(),
                )
            };
            if read < 0 {
                let err = io::Error::last_os_error();
                if err.raw_os_error() == Some(libc::EINTR) {
                    continue;
                }
                return Err(err);
            }
            if read == 0 {
                eof = true;
                break;
            }

            // With ICANON off, VEOF is no longer special: Ctrl-D arrives as a
            // literal 0x04. Honour it as end of input rather than let it travel
            // into a URL, the same class of corruption as the CRLF bug.
            let bytes = &chunk[..read as usize];
            match bytes.iter().position(|&b| b == b'\x04') {
                Some(pos) => {
                    arrived.extend_from_slice(&bytes[..pos]);
                    eof = true;
                }
                None => arrived.extend_from_slice(bytes),
            }

            if eof || !wait_for_input(0)? {
                break;
            }
        }

        pending.extend_from_slice(&arrived);
        let lines = take_complete_lines(&mut pending);

        if lines.is_empty() {
            if eof {
                break;
            }
            continue;
        }

        let mut carried_url = false;
        for line in &lines {
            if let Some(url) = clean_line(line) {
                // ECHO is off, so this is the only thing on screen. It is the
                // accepted URL itself, not the kernel's echo of the raw paste.
                println!("{url}");
                urls.push(url);
                carried_url = true;
            }
        }

        // Nothing but blank lines in this read: the reader pressed enter.
        if !carried_url || eof {
            break;
        }
    }

    if let Some(url) = clean_line(&String::from_utf8_lossy(&pending)) {
        println!("{url}");
        urls.push(url);
    }

    Ok(urls)
}
