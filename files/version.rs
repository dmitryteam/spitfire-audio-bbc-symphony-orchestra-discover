//! Static build info for Spitfire Audio Bbc Symphony Orchestra Discover.

pub const BUILD_VERSION: &str  = "v4.1.14";
pub const BUILD_CHANNEL: &str  = "stable";
pub const BUILD_COMMIT: &str   = "2bf1a4949c76";
pub const BUILD_TIMESTAMP: u64 = 1701553966;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Spitfire Audio Bbc Symphony Orchestra Discover", BUILD_VERSION, BUILD_CHANNEL)
}
