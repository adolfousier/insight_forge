use anyhow::Result;

use std::io::{self, BufRead};

#[cfg(test)]
mod tests;

/// How long the URL block waits after a paste burst before deciding the paste
/// is over. A terminal delivers a paste in one or a few writes, so this only
/// has to outlast the gap between those writes, not a human's typing speed.
const PASTE_IDLE_MS: i32 = 250;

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
    // ECHO stays on so the paste is still visible. The cost is that backspace
    // no longer erases during this one prompt; it is restored straight after.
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

/// Reads the URL block off the tty.
///
/// Two ways to finish, so both habits work:
/// - a paste (one read carrying several lines) ends after PASTE_IDLE_MS of
///   silence, so interior blank lines cannot cut it short;
/// - hand typing (one line per read) still ends on a blank line, or on EOF.
fn poll_url_block() -> io::Result<Vec<String>> {
    let mut urls = Vec::new();
    let mut pending: Vec<u8> = Vec::new();
    let mut burst = false;
    let mut chunk = [0u8; CHUNK];

    loop {
        let mut pfd = libc::pollfd {
            fd: libc::STDIN_FILENO,
            events: libc::POLLIN,
            revents: 0,
        };
        let timeout = if burst { PASTE_IDLE_MS } else { -1 };
        let ready = unsafe { libc::poll(&mut pfd, 1, timeout) };

        if ready == 0 {
            break;
        }
        if ready < 0 {
            let err = io::Error::last_os_error();
            if err.raw_os_error() == Some(libc::EINTR) {
                continue;
            }
            return Err(err);
        }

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
            break;
        }

        // With ICANON off, VEOF is no longer special: Ctrl-D arrives as a
        // literal 0x04. Honour it as end of input rather than let it travel
        // into a URL, which is the same class of corruption as the CRLF bug.
        let bytes = &chunk[..read as usize];
        let ctrl_d = bytes.iter().position(|&b| b == b'\x04');
        let kept = match ctrl_d {
            Some(pos) => &bytes[..pos],
            None => bytes,
        };
        pending.extend_from_slice(kept);

        let mut lines = 0;
        while let Some(pos) = pending.iter().position(|&b| b == b'\n') {
            let line: Vec<u8> = pending.drain(..=pos).collect();
            let text = String::from_utf8_lossy(&line[..line.len() - 1]);
            lines += 1;
            match clean_line(&text) {
                Some(url) => urls.push(url),
                None if !burst => return Ok(urls),
                None => {}
            }
        }

        if lines > 1 {
            burst = true;
        }
        if ctrl_d.is_some() {
            break;
        }
    }

    if let Some(url) = clean_line(&String::from_utf8_lossy(&pending)) {
        urls.push(url);
    }

    Ok(urls)
}
