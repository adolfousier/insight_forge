// file_utils.rs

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


