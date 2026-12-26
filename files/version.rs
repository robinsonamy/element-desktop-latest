//! Static build info for Element Desktop Latest.

pub const BUILD_VERSION: &str  = "v2.6.14";
pub const BUILD_CHANNEL: &str  = "lts";
pub const BUILD_COMMIT: &str   = "311a0e931330";
pub const BUILD_TIMESTAMP: u64 = 1791589744;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Element Desktop Latest", BUILD_VERSION, BUILD_CHANNEL)
}
