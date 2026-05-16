// faq_writer.rs
use anyhow::Result;
use std::fs::{self, File};
use std::io::Write;
use std::path::PathBuf;

pub fn save_faq_to_file(faq: &str, faq_path: &PathBuf) -> Result<()> {
    if let Some(parent) = faq_path.parent() {
        fs::create_dir_all(parent)?;
    }
    let mut file = File::create(faq_path)?;
    file.write_all(faq.as_bytes())?;
    Ok(())
}
