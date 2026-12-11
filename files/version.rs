//! Static build info for Headus Uvlayout.

pub const BUILD_VERSION: &str  = "v4.3.13";
pub const BUILD_CHANNEL: &str  = "beta";
pub const BUILD_COMMIT: &str   = "37492bf240ba";
pub const BUILD_TIMESTAMP: u64 = 1795763644;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Headus Uvlayout", BUILD_VERSION, BUILD_CHANNEL)
}
