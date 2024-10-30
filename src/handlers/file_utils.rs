// handlers/file_utils.rs

use url::Url;

pub fn url_to_filename(url: &str) -> String {
    let parsed_url = Url::parse(url).unwrap_or_else(|_| Url::parse("http://unknown.com").unwrap());
    let domain = parsed_url.domain().unwrap_or("unknown_domain");
    let path = parsed_url.path().trim_start_matches('/').replace('/', "_");

    if path.is_empty() {
        domain.replace('.', "_")
    } else {
        format!(
            "{}_{}",
            domain.replace('.', "_"),
            path.trim_end_matches(".html")
        )
    }
}

pub fn filename_to_url(filename: &str) -> String {
    let parts: Vec<&str> = filename.split('_').collect();

    if parts.len() < 2 {
        return format!("https://{}", parts[0].replace('_', "."));
    }

    let mut domain_parts = Vec::new();
    let mut path_parts = Vec::new();
    let mut found_tld = false;

    for (i, part) in parts.iter().enumerate() {
        if !found_tld {
            if part.len() <= 3 || i == parts.len() - 1 {
                domain_parts.push(*part);
                found_tld = true;
                continue;
            }
            domain_parts.push(*part);
        } else {
            path_parts.push(*part);
        }
    }

    let domain = domain_parts.join(".");
    if path_parts.is_empty() {
        format!("https://{}", domain)
    } else {
        format!("https://{}/{}", domain, path_parts.join("/"))
    }
}
