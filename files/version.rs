//! Static build info for Cherry Audio Six Voice Poly.

pub const BUILD_VERSION: &str  = "v1.9.1";
pub const BUILD_CHANNEL: &str  = "stable";
pub const BUILD_COMMIT: &str   = "94f997116095";
pub const BUILD_TIMESTAMP: u64 = 1732169401;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Cherry Audio Six Voice Poly", BUILD_VERSION, BUILD_CHANNEL)
}
