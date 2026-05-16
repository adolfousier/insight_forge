use log::error;
use url::Url;
use urlencoding;

/// Sanitizes a filename by removing punctuation and replacing spaces with underscores
pub fn sanitize_filename(filename: &str) -> String {
    filename
        .chars()
        .map(|c| match c {
            // Replace spaces with underscores
            ' ' => '_',
            // Keep alphanumeric characters and underscores/hyphens
            c if c.is_alphanumeric() || c == '_' || c == '-' => c,
            // Remove all other punctuation (commas, periods, etc.)
            _ => '_',
        })
        .collect::<String>()
        // Remove consecutive underscores
        .split('_')
        .filter(|s| !s.is_empty())
        .collect::<Vec<&str>>()
        .join("_")
}

pub fn url_to_filename(url: &str) -> String {
    // Handle local file URLs
    if url.starts_with("file://") {
        let file_path = url.strip_prefix("file://").unwrap();
        let decoded_path = urlencoding::decode(file_path).unwrap_or_else(|_| file_path.into());

        // Extract just the filename from the path
        if let Some(filename) = std::path::Path::new(&*decoded_path).file_name() {
            if let Some(filename_str) = filename.to_str() {
                // Remove file extension for cleaner names
                let base_name = filename_str
                    .trim_end_matches(".pdf")
                    .trim_end_matches(".html")
                    .trim_end_matches(".htm");
                return sanitize_filename(base_name);
            }
        }

        // Fallback if we can't extract filename
        return sanitize_filename("local_file");
    }

    // Handle HTTP/HTTPS URLs
    let cleaned_url = url.replace("//", "/");
    let cleaned_url = cleaned_url.replace(":/", "://");

    match Url::parse(&cleaned_url) {
        Ok(parsed_url) => {
            let domain = parsed_url.domain().unwrap_or("unknown_domain");
            let path = parsed_url.path().trim_start_matches('/').replace('/', "_");

            let filename = if path.is_empty() {
                domain.replace('.', "_")
            } else {
                format!(
                    "{}_{}",
                    domain.replace('.', "_"),
                    path.trim_end_matches(".html")
                )
            };
            sanitize_filename(&filename)
        }
        Err(e) => {
            error!("Failed to parse URL '{}': {}", url, e);
            let filename = url
                .replace('/', "_")
                .replace(':', "_")
                .replace('.', "_")
                .replace('?', "_")
                .replace('&', "_")
                .replace('=', "_");
            sanitize_filename(&filename)
        }
    }
}

pub fn filename_to_url(filename: &str) -> String {
    let parts: Vec<&str> = filename.split('_').collect();

    if parts.is_empty() {
        return "https://unknown.com".to_string();
    }

    if parts.len() < 2 {
        return format!("https://{}", parts[0].replace('_', "."));
    }

    // First, try to identify the domain part
    let mut domain_parts = Vec::new();
    let mut path_parts = Vec::new();
    let mut found_domain_end = false;

    // Try to intelligently separate domain and path components
    for (i, part) in parts.iter().enumerate() {
        if !found_domain_end {
            // Look for common TLDs or domain pattern indicators
            // Fix: use string literals with == operator instead of comparing to str
            if i > 0
                && (*part == "com"
                    || *part == "org"
                    || *part == "net"
                    || *part == "io"
                    || *part == "co"
                    || *part == "gov"
                    || *part == "edu"
                    || *part == "be"
                    || *part == "uk"
                    || *part == "en")
            {
                domain_parts.push(*part);
                found_domain_end = true;
                continue;
            }
            domain_parts.push(*part);
        } else {
            path_parts.push(*part);
        }
    }

    // If we couldn't identify a clear domain/path separation, use a simpler approach
    if !found_domain_end && parts.len() > 2 {
        domain_parts = parts[0..2].to_vec();
        path_parts = parts[2..].to_vec();
    }

    let domain = domain_parts.join(".");
    if path_parts.is_empty() {
        format!("https://{}", domain)
    } else {
        format!("https://{}/{}", domain, path_parts.join("/"))
    }
}

// Add a helper function to clean up file paths for consistent representation
pub fn normalize_path(path: &str) -> String {
    path.replace("//", "/")
}
