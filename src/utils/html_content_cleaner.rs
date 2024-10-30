// src/utils/html_content_cleaner.rs

use lazy_static::lazy_static;
use regex::Regex;
use std::collections::HashSet;

lazy_static! {
    static ref CONTROL_CHARS: HashSet<char> = {
        let mut set = HashSet::new();
        // INFO: Add common control characters
        for i in 0..32 {
            set.insert(char::from_u32(i).unwrap_or(' '));
        }
        set.insert(char::from_u32(0x7F).unwrap_or(' ')); // DEL
        set
    };

    // INFO: Regex patterns for cleaning HTML content
    static ref SCRIPT_REGEX: Regex = Regex::new(
        r"(?is)<script[^>]*>.*?</script>"
    ).unwrap();

    static ref STYLE_REGEX: Regex = Regex::new(
        r"(?is)<style[^>]*>.*?</style>"
    ).unwrap();

    static ref HTML_TAG_REGEX: Regex = Regex::new(
        r"<[^>]+>"
    ).unwrap();

    static ref MULTI_SPACES: Regex = Regex::new(
        r"\s+"
    ).unwrap();

    // INFO: Enhanced Unicode control and special character handling
    static ref UNICODE_CONTROL: Regex = Regex::new(
        r"[\x00-\x1F\x7F-\x9F\u{FDD0}-\u{FDEF}\u{FFFE}\u{FFFF}\u{1FFFE}\u{1FFFF}\u{2FFFE}\u{2FFFF}\u{3FFFE}\u{3FFFF}\u{4FFFE}\u{4FFFF}\u{5FFFE}\u{5FFFF}\u{6FFFE}\u{6FFFF}\u{7FFFE}\u{7FFFF}\u{8FFFE}\u{8FFFF}\u{9FFFE}\u{9FFFF}\u{AFFFE}\u{AFFFF}\u{BFFFE}\u{BFFFF}\u{CFFFE}\u{CFFFF}\u{DFFFE}\u{DFFFF}\u{EFFFE}\u{EFFFF}\u{FFFFE}\u{FFFFF}\u{10FFFE}\u{10FFFF}]"
    ).unwrap();

    static ref SPECIAL_CHARS: Regex = Regex::new(
        r"[�\u{FFFD}\u{FEFF}\u{FFFE}\u{FFFF}]"
    ).unwrap();

    static ref URL_REGEX: Regex = Regex::new(
        r"https?://\S+"
    ).unwrap();

    // INFO: Regex for common HTML entities
    static ref HTML_ENTITIES: Regex = Regex::new(
        r"&[a-zA-Z]+;|&#[0-9]+;|&#x[0-9a-fA-F]+;"
    ).unwrap();
}

#[derive(Debug, Clone)]
pub struct ContentCleanerConfig {
    pub max_line_length: usize,
    pub remove_urls: bool,
    pub preserve_newlines: bool,
    pub max_consecutive_newlines: usize,
    pub normalize_unicode: bool,
    pub min_text_length: usize,
}

impl Default for ContentCleanerConfig {
    fn default() -> Self {
        Self {
            max_line_length: 1000,
            remove_urls: false,
            preserve_newlines: true,
            max_consecutive_newlines: 2,
            normalize_unicode: true,
            min_text_length: 10,
        }
    }
}

// INFO: Helper function to safely truncate UTF-8 strings
fn truncate_to_char_boundary(s: &str, max_chars: usize) -> String {
    if max_chars >= s.len() {
        return s.to_string();
    }

    // Find the closest char boundary before or at max_chars
    let mut boundary = max_chars;
    while !s.is_char_boundary(boundary) && boundary > 0 {
        boundary -= 1;
    }

    s[..boundary].to_string()
}

pub fn decode_html_entities(text: &str) -> String {
    HTML_ENTITIES
        .replace_all(text, |caps: &regex::Captures| {
            let entity = caps.get(0).unwrap().as_str();
            match entity {
                "&nbsp;" => " ",
                "&amp;" => "&",
                "&lt;" => "<",
                "&gt;" => ">",
                "&quot;" => "\"",
                "&apos;" => "'",
                // Add more common entities as needed
                _ => " ",
            }
            .to_string()
        })
        .to_string()
}

pub fn clean_content(content: &str, config: &ContentCleanerConfig) -> String {
    if content.trim().is_empty() {
        return String::new();
    }

    let mut text = content.to_string();

    // INFO: Pre-cleaning steps
    text = decode_html_entities(&text);

    // INFO: Remove script and style tags
    text = SCRIPT_REGEX.replace_all(&text, "").to_string();
    text = STYLE_REGEX.replace_all(&text, "").to_string();

    // INFO: Remove HTML tags
    text = HTML_TAG_REGEX.replace_all(&text, " ").to_string();

    // INFO: Remove URLs if configured
    if config.remove_urls {
        text = URL_REGEX.replace_all(&text, "").to_string();
    }

    // INFO: Handle binary and control characters
    text = text
        .chars()
        .map(|c| if CONTROL_CHARS.contains(&c) { ' ' } else { c })
        .collect();

    // INFO: Remove Unicode control characters and replacements
    text = UNICODE_CONTROL.replace_all(&text, "").to_string();
    text = SPECIAL_CHARS.replace_all(&text, "").to_string();

    // INFO: Normalize Unicode if configured
    if config.normalize_unicode {
        use unicode_normalization::UnicodeNormalization;
        text = text.nfc().collect::<String>();
    }

    // INFO: Handle newlines based on configuration
    if config.preserve_newlines {
        let max_newlines = "\n".repeat(config.max_consecutive_newlines);
        text = text.replace("\r\n", "\n");
        text = Regex::new(&format!(r"\n{{{},}}", config.max_consecutive_newlines + 1))
            .unwrap()
            .replace_all(&text, &max_newlines)
            .to_string();
    } else {
        text = text.replace('\n', " ");
    }

    // INFO: Normalize whitespace
    text = MULTI_SPACES.replace_all(text.trim(), " ").to_string();

    // INFO: Split into lines and handle length limits with proper UTF-8 handling
    let cleaned: Vec<String> = text
        .lines()
        .map(|line| line.trim().to_string())
        .filter(|line| line.chars().count() >= config.min_text_length)
        .map(|line| {
            if line.chars().count() > config.max_line_length {
                truncate_to_char_boundary(&line, config.max_line_length)
            } else {
                line
            }
        })
        .collect();

    if cleaned.is_empty() {
        return String::new();
    }

    if config.preserve_newlines {
        cleaned.join("\n")
    } else {
        cleaned.join(" ")
    }
}
