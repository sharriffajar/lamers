//! 32-subband polyphase analysis filterbank (ISO/IEC 11172-3 Annex C).

use crate::tables::build_analysis_window;
use std::f64::consts::PI;

/// Number of polyphase subbands.
pub const SUBBANDS: usize = 32;

/// Number of time-domain subband samples per granule (36 = 18 * 2 overlap; 18 new per granule).
pub const SBLIMIT_SAMPLES: usize = 18;

/// Polyphase analysis filterbank state for a single channel.
pub struct PolyphaseFilterbank {
    /// 512-sample FIFO buffer storing recent input PCM samples.
    buf: [f64; 512],
    /// Current write offset in the circular buffer (steps backwards by 32).
    offset: usize,
    /// Analysis prototype window `C[512]`.
    window: [f64; 512],
    /// Cosine modulation matrix `M[k][r] = cos((2k + 1) * (r - 16) * pi / 64)`.
    matrix: [[f64; 64]; SUBBANDS],
}

impl Default for PolyphaseFilterbank {
    fn default() -> Self {
        Self::new()
    }
}

impl PolyphaseFilterbank {
    /// Create a new zero-initialized polyphase analysis filterbank.
    pub fn new() -> Self {
        let window = build_analysis_window();
        let mut matrix = [[0.0f64; 64]; SUBBANDS];
        for (k, row) in matrix.iter_mut().enumerate() {
            let kf = (2 * k + 1) as f64;
            for (r, cell) in row.iter_mut().enumerate() {
                let rf = (r as f64) - 16.0;
                *cell = (kf * rf * PI / 64.0).cos();
            }
        }
        Self {
            buf: [0.0; 512],
            offset: 0,
            window,
            matrix,
        }
    }

    /// Process 32 new PCM samples and output 32 subband samples.
    ///
    /// `slot_idx` is used for the MPEG-1 Layer III odd-subband/odd-slot frequency inversion.
    pub fn process_32(&mut self, pcm: &[f64; SUBBANDS], slot_idx: usize, out: &mut [f64; SUBBANDS]) {
        // Shift circular write offset backwards by 32 samples (newest sample at offset).
        self.offset = (self.offset + 512 - SUBBANDS) & 511;
        for (i, &s) in pcm.iter().enumerate() {
            self.buf[(self.offset + (SUBBANDS - 1 - i)) & 511] = s;
        }

        // Window and fold 512 samples into 64 partial sums y[0..64].
        let mut y = [0.0f64; 64];
        for (i, y_slot) in y.iter_mut().enumerate() {
            let mut acc = 0.0f64;
            for j in 0..8 {
                let idx = i + 64 * j;
                acc += self.buf[(self.offset + idx) & 511] * self.window[idx];
            }
            *y_slot = acc;
        }

        // Cosine modulation matrix multiply -> 32 subbands.
        for (k, out_k) in out.iter_mut().enumerate() {
            let row = &self.matrix[k];
            let mut sum = 0.0f64;
            for r in 0..64 {
                sum += row[r] * y[r];
            }
            // MPEG-1 Layer III frequency inversion on odd subbands and odd time slots.
            if (k & 1) == 1 && (slot_idx & 1) == 1 {
                *out_k = -sum;
            } else {
                *out_k = sum;
            }
        }
    }

    /// Analyze a full granule of 576 PCM samples (18 slots of 32 samples).
    ///
    /// Output layout: `subbands[slot][band]` for `slot` in `0..18`, `band` in `0..32`.
    pub fn analyze_granule(
        &mut self,
        pcm: &[f64; 576],
        out: &mut [[f64; SUBBANDS]; SBLIMIT_SAMPLES],
    ) {
        for (slot, out_slot) in out.iter_mut().enumerate() {
            let start = slot * SUBBANDS;
            let chunk: &[f64; SUBBANDS] = pcm[start..start + SUBBANDS]
                .try_into()
                .expect("32-sample chunk");
            self.process_32(chunk, slot, out_slot);
        }
    }

    /// Reset internal history buffer to silence.
    pub fn reset(&mut self) {
        self.buf = [0.0; 512];
        self.offset = 0;
    }
}
