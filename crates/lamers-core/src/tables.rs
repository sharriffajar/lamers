//! Standard MPEG-1 Layer III lookup tables and mathematical constants.
//!
//! All tables here are derived from the ISO/IEC 11172-3 specification.

/// Supported MPEG-1 Layer III bitrates (kbps) indexed by header bitrate_index (0..=15).
pub const BITRATES_KBPS: [u32; 16] = [
    0, 32, 40, 48, 56, 64, 80, 96, 112, 128, 160, 192, 224, 256, 320, 0,
];

/// Supported MPEG-1 sample rates (Hz) indexed by header sampling_frequency (0..=2).
pub const SAMPLE_RATES: [u32; 3] = [44100, 48000, 32000];

/// `slen1` table indexed by `scalefac_compress` (0..=15) for MPEG-1 Layer III.
pub const SLEN1: [u8; 16] = [0, 0, 0, 0, 3, 1, 1, 1, 2, 2, 2, 3, 3, 3, 4, 4];

/// `slen2` table indexed by `scalefac_compress` (0..=15) for MPEG-1 Layer III.
pub const SLEN2: [u8; 16] = [0, 1, 2, 3, 0, 1, 2, 3, 1, 2, 3, 1, 2, 3, 2, 3];

/// Long-block scale factor band boundaries (22 bands -> 23 indices) for 44100 Hz.
pub const SFB_LONG_44100: [usize; 23] = [
    0, 4, 8, 12, 16, 20, 24, 30, 36, 44, 52, 62, 74, 90, 110, 134, 162, 196, 238, 288, 342, 418,
    576,
];

/// Long-block scale factor band boundaries (22 bands -> 23 indices) for 48000 Hz.
pub const SFB_LONG_48000: [usize; 23] = [
    0, 4, 8, 12, 16, 20, 24, 30, 36, 42, 50, 60, 72, 88, 106, 128, 156, 190, 230, 276, 330, 384,
    576,
];

/// Long-block scale factor band boundaries (22 bands -> 23 indices) for 32000 Hz.
pub const SFB_LONG_32000: [usize; 23] = [
    0, 4, 8, 12, 16, 20, 24, 30, 36, 44, 54, 66, 82, 102, 126, 156, 194, 240, 296, 364, 448, 550,
    576,
];

/// Short-block scale factor band boundaries (13 bands -> 14 indices, per window) for 44100 Hz.
pub const SFB_SHORT_44100: [usize; 14] = [0, 4, 8, 12, 16, 22, 30, 40, 52, 66, 84, 106, 136, 192];

/// Short-block scale factor band boundaries (13 bands -> 14 indices, per window) for 48000 Hz.
pub const SFB_SHORT_48000: [usize; 14] = [0, 4, 8, 12, 16, 22, 28, 38, 50, 64, 80, 100, 126, 192];

/// Short-block scale factor band boundaries (13 bands -> 14 indices, per window) for 32000 Hz.
pub const SFB_SHORT_32000: [usize; 14] = [0, 4, 8, 12, 16, 22, 30, 42, 58, 78, 104, 138, 180, 192];

/// Pre-emphasis flag band offsets (ISO/IEC 11172-3 Table B.6).
pub const PRETAB: [u8; 22] = [
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 2, 2, 3, 3, 3, 2, 0,
];

/// ISO/IEC 11172-3 Layer III anti-aliasing butterfly coefficients `c_i`.
const AA_C: [f64; 8] = [
    -0.6, -0.535, -0.33, -0.185, -0.095, -0.041, -0.0142, -0.0037,
];

/// Compute normalized anti-aliasing `cs` and `ca` arrays (length 8).
pub fn anti_alias_coeffs() -> ([f64; 8], [f64; 8]) {
    let mut cs = [0.0f64; 8];
    let mut ca = [0.0f64; 8];
    for i in 0..8 {
        let sq = (1.0 + AA_C[i] * AA_C[i]).sqrt();
        cs[i] = 1.0 / sq;
        ca[i] = AA_C[i] / sq;
    }
    (cs, ca)
}

/// Returns the long-block SFB boundary table for a given sample rate.
pub fn sfb_long_table(sample_rate: u32) -> &'static [usize; 23] {
    match sample_rate {
        48000 => &SFB_LONG_48000,
        32000 => &SFB_LONG_32000,
        _ => &SFB_LONG_44100,
    }
}

/// Returns the short-block SFB boundary table for a given sample rate.
pub fn sfb_short_table(sample_rate: u32) -> &'static [usize; 14] {
    match sample_rate {
        48000 => &SFB_SHORT_48000,
        32000 => &SFB_SHORT_32000,
        _ => &SFB_SHORT_44100,
    }
}

/// Returns the header `sampling_frequency` index for a given sample rate.
pub fn sample_rate_index(sample_rate: u32) -> Option<u8> {
    match sample_rate {
        44100 => Some(0),
        48000 => Some(1),
        32000 => Some(2),
        _ => None,
    }
}

/// Returns the closest valid MPEG-1 Layer III bitrate index and actual kbps.
pub fn nearest_bitrate_index(target_kbps: u32) -> (u8, u32) {
    let mut best_idx = 9u8; // 128 kbps default
    let mut best_diff = u32::MAX;
    for (idx, &br) in BITRATES_KBPS.iter().enumerate() {
        if br == 0 {
            continue;
        }
        let diff = br.abs_diff(target_kbps);
        if diff < best_diff {
            best_diff = diff;
            best_idx = idx as u8;
        }
    }
    (best_idx, BITRATES_KBPS[best_idx as usize])
}

/// Compute the MPEG-1 Layer III frame size in bytes (excluding optional CRC; same formula).
pub fn frame_size_bytes(bitrate_kbps: u32, sample_rate: u32, padding: bool) -> usize {
    (144 * (bitrate_kbps as usize) * 1000) / (sample_rate as usize) + usize::from(padding)
}

/// Compute the side information size in bytes for MPEG-1 Layer III.
pub fn side_info_bytes(channels: usize) -> usize {
    if channels == 1 {
        17
    } else {
        32
    }
}

/// Standard ISO/IEC 11172-3 Huffman Table 1 (xlen = 2, linbits = 0).
/// Indexed by `x * 2 + y`.
pub const HUFF_T1_CODE: [u16; 4] = [1, 1, 1, 0];
pub const HUFF_T1_LEN: [u8; 4] = [1, 2, 3, 3];

/// Standard ISO/IEC 11172-3 Count1 Table A (table 32).
/// Indexed by 4-bit pattern `(v << 3) | (w << 2) | (x << 1) | y`.
pub const HUFF_C1A_CODE: [u8; 16] = [1, 5, 4, 5, 6, 5, 4, 4, 7, 3, 6, 0, 7, 2, 3, 1];
pub const HUFF_C1A_LEN: [u8; 16] = [1, 4, 4, 5, 4, 6, 5, 6, 4, 5, 5, 6, 5, 6, 6, 6];

/// Standard ISO/IEC 11172-3 Count1 Table B (table 33): fixed 4-bit bitwise complement.
#[inline]
pub fn huff_c1b_code(quad_bits: u8) -> (u16, u8) {
    (((!quad_bits) & 0x0F) as u16, 4)
}

/// Modified Bessel function of the first kind `I0(x)` used for Kaiser window design.
fn bessel_i0(x: f64) -> f64 {
    let mut sum = 1.0f64;
    let mut term = 1.0f64;
    let half_x_sq = 0.25 * x * x;
    for k in 1..40 {
        term *= half_x_sq / ((k * k) as f64);
        sum += term;
        if term < 1e-15 * sum {
            break;
        }
    }
    sum
}

/// Generate the 512-tap polyphase analysis filterbank prototype window.
///
/// Uses a linear-phase Kaiser-windowed sinc prototype matched to the ISO/IEC 11172-3
/// 32-band PQMF cutoff (`pi/64`) and alternating sign convention required by the
/// standard 512-sample analysis fold.
pub fn build_analysis_window() -> [f64; 512] {
    let mut w = [0.0f64; 512];
    let beta = 6.2;
    let i0_beta = bessel_i0(beta);
    let n_half = 256.0;
    for (i, coeff) in w.iter_mut().enumerate() {
        let t = (i as f64) - n_half;
        let sinc = if t.abs() < 1e-12 {
            1.0 / 64.0
        } else {
            (std::f64::consts::PI * t / 64.0).sin() / (std::f64::consts::PI * t)
        };
        let u = (i as f64 - 255.5) / 255.5;
        let kaiser = bessel_i0(beta * (1.0 - u * u).max(0.0).sqrt()) / i0_beta;
        let val = sinc * kaiser * 2.0;
        // Match ISO/IEC 11172-3 Annex C alternating block sign for 64-sample strides.
        let block = i / 64;
        *coeff = if block % 2 == 1 { -val } else { val };
    }
    w
}
