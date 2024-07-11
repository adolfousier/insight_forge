// file_utils.rs
use anyhow::{Context, Result};
use std::fs::{self, File};
use std::io::{BufRead, BufReader, Write};
use std::path::Path;
use url::Url;

pub fn read_urls_from_file(filename: &str) -> Result<Vec<String>> {
    let file = File::open(filename).context("Failed to open URL file")?;
    let reader = BufReader::new(file);
    let urls: Result<Vec<String>> = reader
        .lines()
        .map(|line| line.context("Failed to read line from URL file"))
        .collect();
    urls
}

pub fn url_to_filename(url: &str) -> String {
    let parsed_url = Url::parse(url).unwrap();
    let domain = parsed_url.domain().unwrap_or("unknown_domain");
    let path = parsed_url.path().trim_start_matches('/').replace('/', "_");
    
    if path.is_empty() {
        domain.replace('.', "_")
    } else {
        format!("{}_{}", domain.replace('.', "_"), path.trim_end_matches(".html"))
    }
}

pub fn filename_to_url(filename: &str) -> String {
    let parts: Vec<&str> = filename.split('_').collect();
    let domain = parts[0..3].join(".");
    let path = parts[3..].join("/");
    format!("https://{}/{}", domain, path)
}

pub fn save_content_to_file(content: &str, filename: &str) -> Result<()> {
    let dir = Path::new("./src/data/scraped_content");
    fs::create_dir_all(dir)?;
    let filepath = dir.join(format!("{}.md", filename));
    let mut file = File::create(filepath)?;
    file.write_all(content.as_bytes())?;
    Ok(())
}
