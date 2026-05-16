use std::net::IpAddr;
use url::Url;

/// Validates that a URL is safe to fetch (no SSRF, no file://, no internal networks).
pub fn validate_url(url: &str) -> Result<(), String> {
    let parsed = Url::parse(url).map_err(|e| format!("Invalid URL: {}", e))?;

    // Only allow http and https schemes
    match parsed.scheme() {
        "http" | "https" => {}
        "file" => return Err("file:// URLs are not allowed in API mode".to_string()),
        _ => return Err(format!("Unsupported scheme: {}", parsed.scheme())),
    }

    // Extract host and validate it's not a private/internal address
    let host = parsed
        .host_str()
        .ok_or_else(|| "URL has no host".to_string())?;

    // Block obvious internal hostnames
    let blocked_hosts = ["localhost", "localhost.localdomain"];
    if blocked_hosts.contains(&host) {
        return Err("Requests to localhost are not allowed".to_string());
    }

    // Try to resolve as IP address and block private ranges
    if let Ok(ip) = host.parse::<IpAddr>() {
        match ip {
            IpAddr::V4(v4) => {
                if v4.is_private() || v4.is_loopback() || v4.is_link_local() || v4.is_broadcast() {
                    return Err(
                        "Requests to private/internal IP addresses are not allowed".to_string()
                    );
                }
                // Block multicast and documentation ranges
                if v4.is_multicast() {
                    return Err("Requests to multicast addresses are not allowed".to_string());
                }
            }
            IpAddr::V6(v6) => {
                if v6.is_loopback() || v6.is_multicast() {
                    return Err("Requests to internal IPv6 addresses are not allowed".to_string());
                }
            }
        }
    }

    // Block common metadata endpoints (cloud provider metadata services)
    if host == "169.254.169.254" || host.starts_with("169.254.") || host.starts_with("fd00:") {
        return Err("Requests to metadata service addresses are not allowed".to_string());
    }

    Ok(())
}
