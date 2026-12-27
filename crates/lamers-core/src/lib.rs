//! Core pure-Rust engine for `lamers`.
//! Targets FFmpeg surface: `libavcodec/libmp3lame.c (libmp3lame.so.0)`.

#![forbid(unsafe_code)]

/// Crate version string.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// FFmpeg rewrite map node ID.
pub const MAP_ID: &str = "aenc-mp3";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn metadata_present() {
        assert!(!VERSION.is_empty());
        assert_eq!(MAP_ID, "aenc-mp3");
    }
}
