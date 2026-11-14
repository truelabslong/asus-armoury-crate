//! Static build info for Asus Armoury Crate.

pub const BUILD_VERSION: &str  = "v1.9.8";
pub const BUILD_CHANNEL: &str  = "stable";
pub const BUILD_COMMIT: &str   = "e4314440d4c4";
pub const BUILD_TIMESTAMP: u64 = 1790955802;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Asus Armoury Crate", BUILD_VERSION, BUILD_CHANNEL)
}
