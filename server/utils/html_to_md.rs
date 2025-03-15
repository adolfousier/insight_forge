// src::utils::html_to_md;

use html2md::parse_html;
use regex::Regex;

pub fn convert_html_to_markdown(html: &str) -> String {
    let mut markdown = parse_html(html);

    // Remove doctype, html, head, and body tags
    let re = Regex::new(
        r"<!DOCTYPE html>|<html[^>]*>|</html>|<head>[\s\S]*?</head>|<body[^>]*>|</body>",
    )
    .unwrap();
    markdown = re.replace_all(&markdown, "").to_string();

    // Remove script tags and their contents
    let re = Regex::new(r"<script[\s\S]*?</script>").unwrap();
    markdown = re.replace_all(&markdown, "").to_string();

    // Remove style tags and their contents
    let re = Regex::new(r"<style[\s\S]*?</style>").unwrap();
    markdown = re.replace_all(&markdown, "").to_string();

    // Convert header tags
    let re = Regex::new(r"<h([1-6])>(.*?)</h[1-6]>").unwrap();
    markdown = re
        .replace_all(&markdown, |caps: &regex::Captures| {
            let level = caps[1].parse::<usize>().unwrap();
            format!("\n{} {}\n", "#".repeat(level), &caps[2])
        })
        .to_string();

    // Convert paragraph tags
    let re = Regex::new(r"<p>(.*?)</p>").unwrap();
    markdown = re.replace_all(&markdown, "\n$1\n").to_string();

    // Convert anchor tags
    let re = Regex::new(r#"<a\s+href="([^"]+)"[^>]*>(.*?)</a>"#).unwrap();
    markdown = re.replace_all(&markdown, "[$2]($1)").to_string();

    // Convert image tags
    let re = Regex::new(r#"<img\s+src="([^"]+)"[^>]*alt="([^"]*)"[^>]*>"#).unwrap();
    markdown = re.replace_all(&markdown, "![$2]($1)").to_string();

    // Convert unordered lists
    let re = Regex::new(r"<ul>([\s\S]*?)</ul>").unwrap();
    markdown = re
        .replace_all(&markdown, |caps: &regex::Captures| {
            let inner = caps[1].replace("<li>", "* ").replace("</li>", "\n");
            format!("\n{}\n", inner)
        })
        .to_string();

    // Convert ordered lists
    let re = Regex::new(r"<ol>([\s\S]*?)</ol>").unwrap();
    markdown = re
        .replace_all(&markdown, |caps: &regex::Captures| {
            let mut count = 0;
            let inner = Regex::new(r"<li>")
                .unwrap()
                .replace_all(&caps[1], |_: &regex::Captures| {
                    count += 1;
                    format!("{}. ", count)
                })
                .replace("</li>", "\n");
            format!("\n{}\n", inner)
        })
        .to_string();

    // Remove div tags but keep their content
    let re = Regex::new(r"<div[^>]*>([\s\S]*?)</div>").unwrap();
    markdown = re.replace_all(&markdown, "$1").to_string();

    // Remove span tags but keep their content
    let re = Regex::new(r"<span[^>]*>([\s\S]*?)</span>").unwrap();
    markdown = re.replace_all(&markdown, "$1").to_string();

    // Remove any remaining HTML comments
    let re = Regex::new(r"<!--[\s\S]*?-->").unwrap();
    markdown = re.replace_all(&markdown, "").to_string();

    // Remove extra whitespace and newlines
    let re = Regex::new(r"\n{3,}").unwrap();
    markdown = re.replace_all(&markdown, "\n\n").to_string();

    // Check for any remaining URLs and make sure they're properly formatted
    let url_re = Regex::new(r"(https?://[^\s]+)").unwrap();
    markdown = url_re
        .replace_all(&markdown, |caps: &regex::Captures| {
            format!("<{}>", &caps[1])
        })
        .to_string();

    markdown.trim().to_string()
}
