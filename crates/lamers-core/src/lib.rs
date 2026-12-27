//! Core pure-Rust engine for `lamers`.
//! Targets FFmpeg surface: `libavcodec/libmp3lame.c (libmp3lame.so.0)`.

#![forbid(unsafe_code)]

pub mod bitstream;
pub mod encoder;
pub mod filterbank;
pub mod mdct;
pub mod psycho;
pub mod quantize;
pub mod tables;

pub use bitstream::ChannelMode;
pub use encoder::{Mp3Config, Mp3Encoder, VbrMode, SAMPLES_PER_FRAME, SAMPLES_PER_GRANULE};

/// Crate version string.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// FFmpeg rewrite map node ID.
pub const MAP_ID: &str = "aenc-mp3";

#[cfg(test)]
mod tests {
    use super::*;
    use std::f32::consts::TAU;

    #[test]
    fn metadata_present() {
        assert!(!VERSION.is_empty());
        assert_eq!(MAP_ID, "aenc-mp3");
    }

    #[test]
    fn encodes_valid_frame_headers_mono_and_stereo() {
        for &(sr, ch, br) in &[
            (44100u32, 1usize, 128u32),
            (44100, 2, 192),
            (48000, 2, 128),
            (32000, 1, 64),
        ] {
            let mut enc = Mp3Encoder::new(Mp3Config {
                sample_rate: sr,
                channels: ch,
                bitrate_kbps: br,
                ..Mp3Config::default()
            });
            let n = SAMPLES_PER_FRAME * 4;
            let left: Vec<f32> = (0..n)
                .map(|i| 0.5 * (TAU * 440.0 * i as f32 / sr as f32).sin())
                .collect();
            let right = left.clone();
            let mut mp3 = enc.encode_f32_planar(&left, &right);
            mp3.extend_from_slice(&enc.flush());
            assert!(mp3.len() > 100);
            // Every valid MPEG-1 Layer III frame starts with 0xFF 0xFB (sync + MPEG1 + LayerIII + no CRC).
            assert_eq!(mp3[0], 0xFF);
            assert_eq!(mp3[1] & 0xFE, 0xFA);
        }
    }
}
