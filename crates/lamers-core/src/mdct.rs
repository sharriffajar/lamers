//! 36-point long and 12-point short MDCT with window switching and anti-aliasing.

use crate::filterbank::{SBLIMIT_SAMPLES, SUBBANDS};
use crate::tables::anti_alias_coeffs;
use std::f64::consts::PI;

/// Standard MPEG-1 Layer III granule block types.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BlockType {
    /// Normal long block (type 0).
    Normal = 0,
    /// Start transition block (type 1).
    Start = 1,
    /// Short block (3x12-point MDCT, type 2).
    Short = 2,
    /// Stop transition block (type 3).
    Stop = 3,
}

/// Precomputed MDCT windows and cosine basis tables.
pub struct MdctTables {
    /// 4 window shapes indexed by `BlockType as usize`, length 36.
    win_long: [[f64; 36]; 4],
    /// Short sine window, length 12.
    win_short: [f64; 12],
    /// Long MDCT cosine basis `[k][n]` for `k in 0..18, n in 0..36`.
    cos_long: [[f64; 36]; 18],
    /// Short MDCT cosine basis `[k][n]` for `k in 0..6, n in 0..12`.
    cos_short: [[f64; 12]; 6],
    /// Anti-aliasing butterfly coefficients.
    aa_cs: [f64; 8],
    aa_ca: [f64; 8],
}

impl Default for MdctTables {
    fn default() -> Self {
        Self::new()
    }
}

impl MdctTables {
    /// Build MDCT windows and cosine bases.
    pub fn new() -> Self {
        let mut win_long = [[0.0f64; 36]; 4];
        // Normal (type 0)
        for (i, v) in win_long[0].iter_mut().enumerate() {
            *v = (PI / 36.0 * (i as f64 + 0.5)).sin();
        }
        // Start (type 1)
        for (i, v) in win_long[1].iter_mut().enumerate().take(18) {
            *v = (PI / 36.0 * (i as f64 + 0.5)).sin();
        }
        for v in win_long[1].iter_mut().take(24).skip(18) {
            *v = 1.0;
        }
        for (i, v) in win_long[1].iter_mut().enumerate().take(30).skip(24) {
            *v = (PI / 12.0 * ((i - 18) as f64 + 0.5)).sin();
        }
        // 30..36 remain 0.0

        // Stop (type 3)
        for (i, v) in win_long[3].iter_mut().enumerate().take(12).skip(6) {
            *v = (PI / 12.0 * ((i - 6) as f64 + 0.5)).sin();
        }
        for v in win_long[3].iter_mut().take(18).skip(12) {
            *v = 1.0;
        }
        for (i, v) in win_long[3].iter_mut().enumerate().skip(18) {
            *v = (PI / 36.0 * (i as f64 + 0.5)).sin();
        }

        // Short window (length 12)
        let mut win_short = [0.0f64; 12];
        for (i, v) in win_short.iter_mut().enumerate() {
            *v = (PI / 12.0 * (i as f64 + 0.5)).sin();
        }

        let mut cos_long = [[0.0f64; 36]; 18];
        for (k, row) in cos_long.iter_mut().enumerate() {
            for (n, cell) in row.iter_mut().enumerate() {
                *cell = (PI / 72.0 * (2.0 * n as f64 + 19.0) * (2.0 * k as f64 + 1.0)).cos();
            }
        }

        let mut cos_short = [[0.0f64; 12]; 6];
        for (k, row) in cos_short.iter_mut().enumerate() {
            for (n, cell) in row.iter_mut().enumerate() {
                *cell = (PI / 24.0 * (2.0 * n as f64 + 7.0) * (2.0 * k as f64 + 1.0)).cos();
            }
        }

        let (aa_cs, aa_ca) = anti_alias_coeffs();

        Self {
            win_long,
            win_short,
            cos_long,
            cos_short,
            aa_cs,
            aa_ca,
        }
    }

    /// Transform one granule's 32x18 subband samples into 576 MDCT spectral lines.
    ///
    /// Updates `prev_sb` with the current granule's 18 subband samples for overlap-add.
    pub fn transform_granule(
        &self,
        sb: &[[f64; SUBBANDS]; SBLIMIT_SAMPLES],
        prev_sb: &mut [[f64; SUBBANDS]; SBLIMIT_SAMPLES],
        block_type: BlockType,
        xr: &mut [f64; 576],
    ) {
        for band in 0..SUBBANDS {
            let mut input = [0.0f64; 36];
            for i in 0..SBLIMIT_SAMPLES {
                input[i] = prev_sb[i][band];
                input[SBLIMIT_SAMPLES + i] = sb[i][band];
            }

            let out_base = band * SBLIMIT_SAMPLES;
            if block_type == BlockType::Short {
                // Three overlapping 12-point MDCT windows per subband.
                let mut tmp = [[0.0f64; 6]; 3];
                for (w, tmp_w) in tmp.iter_mut().enumerate() {
                    let offset = 6 * (w + 1);
                    let mut xw = [0.0f64; 12];
                    for n in 0..12 {
                        xw[n] = input[offset + n] * self.win_short[n];
                    }
                    for (k, cell) in tmp_w.iter_mut().enumerate() {
                        let mut sum = 0.0f64;
                        let row = &self.cos_short[k];
                        for n in 0..12 {
                            sum += xw[n] * row[n];
                        }
                        *cell = sum * (1.0 / 6.0);
                    }
                }
                // Reorder into [k][w] as expected by MPEG-1 Layer III short-block decoder.
                for k in 0..6 {
                    for w in 0..3 {
                        xr[out_base + k * 3 + w] = tmp[w][k];
                    }
                }
            } else {
                let win = &self.win_long[block_type as usize];
                let mut xw = [0.0f64; 36];
                for n in 0..36 {
                    xw[n] = input[n] * win[n];
                }
                for k in 0..18 {
                    let mut sum = 0.0f64;
                    let row = &self.cos_long[k];
                    for n in 0..36 {
                        sum += xw[n] * row[n];
                    }
                    xr[out_base + k] = sum * (1.0 / 18.0);
                }
            }
        }

        // Save current subband granule for next frame overlap.
        *prev_sb = *sb;

        // Apply anti-aliasing butterflies on long blocks.
        if block_type != BlockType::Short {
            for sb_idx in 1..SUBBANDS {
                let left_base = sb_idx * 18;
                for i in 0..8 {
                    let u = xr[left_base - 1 - i];
                    let d = xr[left_base + i];
                    xr[left_base - 1 - i] = u * self.aa_cs[i] - d * self.aa_ca[i];
                    xr[left_base + i] = d * self.aa_cs[i] + u * self.aa_ca[i];
                }
            }
        }
    }
}
