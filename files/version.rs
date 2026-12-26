//! Static build info for Final Cut Pro 11.

pub const BUILD_VERSION: &str  = "v3.4.25";
pub const BUILD_CHANNEL: &str  = "beta";
pub const BUILD_COMMIT: &str   = "de4a733ae40c";
pub const BUILD_TIMESTAMP: u64 = 1759690764;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Final Cut Pro 11", BUILD_VERSION, BUILD_CHANNEL)
}
