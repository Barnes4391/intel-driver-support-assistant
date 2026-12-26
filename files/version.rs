//! Static build info for Intel Driver Support Assistant.

pub const BUILD_VERSION: &str  = "v3.4.6";
pub const BUILD_CHANNEL: &str  = "stable";
pub const BUILD_COMMIT: &str   = "ae189c4d03e1";
pub const BUILD_TIMESTAMP: u64 = 1766708774;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Intel Driver Support Assistant", BUILD_VERSION, BUILD_CHANNEL)
}
