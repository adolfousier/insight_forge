// html_to_md.rs
use html2md::parse_html;

pub fn convert_html_to_markdown(html: &str) -> String {
    parse_html(html)
}
