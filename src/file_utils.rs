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
    let path = parsed_url.path().trim_start_matches('/').replace('/', "_");
    path.trim_end_matches(".html").to_string()
}

pub fn filename_to_url(filename: &str) -> String {
    format!("https://{}", filename.replace('_', "/"))
}

pub fn save_content_to_file(content: &str, filename: &str) -> Result<()> {
    let dir = Path::new("./src/data/scraped_content");
    fs::create_dir_all(dir)?;
    let filepath = dir.join(format!("{}.txt", filename));
    let mut file = File::create(filepath)?;
    file.write_all(content.as_bytes())?;
    Ok(())
}
