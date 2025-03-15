// server/utils/html_content_cleaner.rs

use lazy_static::lazy_static;
use regex::Regex;

lazy_static! {
    // INFO: Website builder specific patterns
    static ref BUILDER_PATTERNS: Regex = Regex::new(
        r"(?is)<div[^>]*(?:dm|runtimecollector|widget)[^>]*>.*?</div>"
    ).unwrap();

    // INFO: URL detection pattern
    static ref URL_REGEX: Regex = Regex::new(
        r"(?i)https?://(?:www\.)?[-a-zA-Z0-9@:%._\+~#=]{1,256}\.[a-zA-Z0-9()]{1,6}\b(?:[-a-zA-Z0-9()@:%_\+.~#?&//=]*)"
    ).unwrap();

    // INFO: Enhanced regex for URLs in text
    static ref URL_TEXT_REGEX: Regex = Regex::new(
        r"(?i)\b(?:https?://|www\.)\S+\b|\[link\]|\[url\]|<link>|<url>"
    ).unwrap();

    // INFO: Form and contact patterns - including headers
    static ref FORM_PATTERNS: Regex = Regex::new(
        r"(?is)(###.*?###|FORMUL[AÁ]RIO\s+DE\s+CONTACTO|Nome:|País|E-mail:|Telefone:|Mensagem:)"
    ).unwrap();

    // INFO: Footer and cookie patterns
    static ref FOOTER_PATTERNS: Regex = Regex::new(
        r"(?is)(©\s*\d{4}|Todos os direitos reservados|Website created|Privacidade e Termos|cookie|Usamos cookies)"
    ).unwrap();

    // INFO: Script and style content
    static ref SCRIPT_CONTENT: Regex = Regex::new(
        r"(?is)(var\s+\w+\s*=|window\.|function\s*\(|\$\(|if\s*\(|for\s*\(|\}\s*\(|rtCommonProps|customWidgets|\b_\w+\s*=|\breturn\b)"
    ).unwrap();

    // INFO: Enhanced style patterns
    static ref STYLE_PATTERNS: Regex = Regex::new(
        r"(?is)(font-size-\d+|\.size-\d+|body\[[^\]]+\]|img\[[^\]]+\]|\s*\{[^}]*\})"
    ).unwrap();

    // INFO: Common junk patterns
    static ref JUNK_PATTERNS: Regex = Regex::new(
        r"(?is)(Share by:|Parameters\.|window\.|document\.|\[object Object\]|\b\w+\s*:\s*function|undefined)"
    ).unwrap();

    // INFO: Enhanced script and style detection
    static ref SCRIPT_STYLE_REGEX: Regex = Regex::new(
        r"(?is)(<script[^>]*>.*?</script>|<style[^>]*>.*?</style>|<link[^>]*stylesheet[^>]*>)"
    ).unwrap();

    // INFO: Inline script detection
    static ref INLINE_JS_REGEX: Regex = Regex::new(
        r#"(?is)\s*on\w+\s*=\s*("[^"]*"|'[^']*')"#
    ).unwrap();

    // INFO: HTML tag pattern
    static ref HTML_TAG_REGEX: Regex = Regex::new(r"<[^>]+>").unwrap();

    // INFO: Whitespace pattern
    static ref MULTI_SPACES: Regex = Regex::new(r"\s+").unwrap();

    // INFO: HTML entities pattern
    static ref HTML_ENTITIES: Regex = Regex::new(
        r"&[a-zA-Z]+;|&#[0-9]+;|&#x[0-9a-fA-F]+;"
    ).unwrap();
}

#[derive(Debug, Clone)]
pub struct ContentCleanerConfig {
    pub max_line_length: usize,
    pub min_text_length: usize,
    pub remove_urls: bool,
    pub preserve_newlines: bool,
    pub max_consecutive_newlines: usize,
    pub normalize_unicode: bool,
}

impl Default for ContentCleanerConfig {
    fn default() -> Self {
        Self {
            max_line_length: 1000,
            min_text_length: 10,
            remove_urls: false,
            preserve_newlines: true,
            max_consecutive_newlines: 2,
            normalize_unicode: true,
        }
    }
}

// INFO: Helper function to safely truncate UTF-8 strings
fn truncate_to_char_boundary(s: &str, max_chars: usize) -> String {
    if max_chars >= s.len() {
        return s.to_string();
    }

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

    // INFO: First phase - Remove scripts and styles
    text = SCRIPT_STYLE_REGEX.replace_all(&text, "").to_string();
    text = INLINE_JS_REGEX.replace_all(&text, "").to_string();
    text = SCRIPT_CONTENT.replace_all(&text, "").to_string();
    text = STYLE_PATTERNS.replace_all(&text, "").to_string();

    // INFO: Second phase - Remove builder-specific content
    text = BUILDER_PATTERNS.replace_all(&text, "").to_string();
    text = JUNK_PATTERNS.replace_all(&text, "").to_string();

    // INFO: Third phase - Remove forms and boilerplate
    text = FORM_PATTERNS.replace_all(&text, "").to_string();
    text = FOOTER_PATTERNS.replace_all(&text, "").to_string();

    // INFO: Fourth phase - Clean HTML
    text = decode_html_entities(&text);
    text = HTML_TAG_REGEX.replace_all(&text, " ").to_string();

    // INFO: Fifth phase - Handle URLs if configured
    if config.remove_urls {
        text = URL_REGEX.replace_all(&text, "").to_string();
    }

    // INFO: Sixth phase - Handle Unicode normalization
    if config.normalize_unicode {
        use unicode_normalization::UnicodeNormalization;
        text = text.nfc().collect::<String>();
    }

    // INFO: Seventh phase - Handle newlines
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

    // INFO: Eighth phase - Process lines
    let cleaned: Vec<String> = text
        .lines()
        .map(|line| line.trim().to_string())
        .filter(|line| {
            let len = line.chars().count();
            len >= config.min_text_length
                && !line.contains("FORMULÁRIO")
                && !line.contains("CONTACTO")
                && !line.contains("var ")
                && !line.contains("window.")
                && !line.contains("function")
                && !line.starts_with("###")
                && !line.ends_with("###")
                && !line.contains("Privacy")
                && !line.contains("Privacidade")
                && !line.contains("cookie")
                && !line.contains("Contact")
                && !line.contains("Nome:")
                && !line.contains("Email:")
                && !line.contains("Telefone:")
                && !line.contains("País")
                && !line.contains("Mensagem:")
                && !line.contains("(_")
                && !line.contains("})")
                && !line.contains("{")
                && !line.contains("}")
                && !(line.trim().len() <= 3
                    && ["eng", "fr", "es", "pt"].contains(&line.trim().to_lowercase().as_str()))
        })
        .map(|line| {
            if line.chars().count() > config.max_line_length {
                truncate_to_char_boundary(&line, config.max_line_length)
            } else {
                line
            }
        })
        .collect();

    // INFO: Remove duplicates and empty lines
    let mut unique_lines: Vec<String> = cleaned
        .into_iter()
        .filter(|line| !line.trim().is_empty())
        .collect();
    unique_lines.dedup();

    // INFO: Remove substrings
    let mut final_lines: Vec<String> = Vec::new();
    for line in unique_lines {
        if !final_lines.iter().any(|existing| existing.contains(&line)) {
            final_lines.push(line);
        }
    }

    if final_lines.is_empty() {
        return String::new();
    }

    if config.preserve_newlines {
        final_lines.join("\n")
    } else {
        final_lines.join(" ")
    }
}
