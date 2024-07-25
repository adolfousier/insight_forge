// file_utils.rs
use anyhow::Result;
use std::fs::{self, File};
use std::io::Write;
use std::path::Path;
use url::Url;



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

pub fn _save_content_to_file(content: &str, filename: &str) -> Result<()> {
    let dir = Path::new("./src/data/scraped_content");
    fs::create_dir_all(dir)?;
    let filepath = dir.join(format!("{}.md", filename));
    let mut file = File::create(filepath)?;
    file.write_all(content.as_bytes())?;
    Ok(())
}
