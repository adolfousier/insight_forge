// faq_writer.rs
use anyhow::Result;
use std::fs::{self, File};
use std::io::Write;
use std::path::Path;

pub fn save_faq_to_file(faq: &str, filename: &str) -> Result<()> {
    let dir = Path::new("./src/data/faq");
    fs::create_dir_all(dir)?;
    let filepath = dir.join(format!("faq_{}.txt", filename));
    let mut file = File::create(filepath)?;
    file.write_all(faq.as_bytes())?;
    Ok(())
}
