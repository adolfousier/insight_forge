use anyhow::Result;

use std::io::{self, BufRead};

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
    println!("Enter a blank line to finish:");

    let mut urls = Vec::new();
    for line in io::stdin().lock().lines() {
        let line = line?;
        if line.trim().is_empty() {
            break;
        }
        urls.push(line);
    }

    Ok((dir_name, faq_count, urls))
}
