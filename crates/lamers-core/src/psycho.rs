//! Lightweight GPSYCHO-style psychoacoustic analyzer.
//!
//! Computes:
//! - Per-scalefactor-band energy and masking threshold (SMR) with simplified ATH
//! - Transient energy ratio for long/short block switching
//! - Mid/Side stereo decision based on inter-channel correlation

use crate::tables::sfb_long_table;

/// Result of analyzing one granule.
#[derive(Debug, Clone)]
pub struct PsychoResult {
    /// Per-SFB energy estimate (22 bands).
    pub band_energy: [f64; 22],
    /// Per-SFB masking threshold (22 bands).
    pub masking_threshold: [f64; 22],
    /// Signal-to-mask ratio (dB) per SFB.
    pub smr_db: [f64; 22],
    /// Whether this granule exhibits a sharp transient favoring short blocks.
    pub transient: bool,
}

/// Psychoacoustic analyzer state for one channel.
pub struct PsychoAnalyzer {
    sample_rate: u32,
    prev_energy: f64,
}

impl PsychoAnalyzer {
    /// Create a new analyzer for the specified sample rate.
    pub fn new(sample_rate: u32) -> Self {
        Self {
            sample_rate,
            prev_energy: 1e-6,
        }
    }

    /// Analyze a 576-sample granule's MDCT spectrum and time-domain energy.
    pub fn analyze(&mut self, pcm: &[f64; 576], xr: &[f64; 576]) -> PsychoResult {
        let sfb = sfb_long_table(self.sample_rate);
        let mut band_energy = [0.0f64; 22];

        for b in 0..22 {
            let start = sfb[b];
            let end = sfb[b + 1];
            let mut e = 0.0f64;
            for &v in &xr[start..end] {
                e += v * v;
            }
            band_energy[b] = e.max(1e-18);
        }

        // Simplified triangular spreading across Bark-like SFB bands.
        let mut masking_threshold = [0.0f64; 22];
        let mut smr_db = [0.0f64; 22];
        let nyquist = 0.5 * self.sample_rate as f64;
        for b in 0..22 {
            let mut spread = 0.0f64;
            for (k, &ek) in band_energy.iter().enumerate() {
                let d = (b as f64) - (k as f64);
                // Upward masking is shallower than downward masking.
                let w = if d >= 0.0 {
                    (-1.1 * d).exp()
                } else {
                    (2.5 * d).exp()
                };
                spread += ek * w;
            }
            // Center frequency estimate for simplified ATH curve (Painter/Spanias approx).
            let f_hz = ((sfb[b] + sfb[b + 1]) as f64 * 0.5 / 576.0) * nyquist;
            let ath_db = approx_ath_db(f_hz.max(20.0));
            let ath_lin = 10.0f64.powf((ath_db - 96.0) * 0.1).max(1e-14);
            let mask = (spread * 0.04).max(ath_lin);
            masking_threshold[b] = mask;
            smr_db[b] = 10.0 * (band_energy[b] / mask).max(1e-12).log10();
        }

        // Transient detector using time-domain sub-frame energy spikes.
        let mut sub_e = [0.0f64; 3];
        for (i, slot) in sub_e.iter_mut().enumerate() {
            let mut e = 0.0f64;
            for &s in &pcm[i * 192..(i + 1) * 192] {
                e += s * s;
            }
            *slot = e;
        }
        let peak_sub = sub_e[0].max(sub_e[1]).max(sub_e[2]);
        let avg_sub = (sub_e[0] + sub_e[1] + sub_e[2]) / 3.0;
        let transient = peak_sub > 8.0 * self.prev_energy.max(1e-5) && peak_sub > 2.8 * avg_sub;
        self.prev_energy = avg_sub.max(1e-6);

        PsychoResult {
            band_energy,
            masking_threshold,
            smr_db,
            transient,
        }
    }

    /// Reset transient history.
    pub fn reset(&mut self) {
        self.prev_energy = 1e-6;
    }
}

/// Approximate Absolute Threshold of Hearing (dB SPL) at frequency `f_hz`.
fn approx_ath_db(f_hz: f64) -> f64 {
    let f_khz = f_hz * 0.001;
    3.64 * f_khz.powf(-0.8) - 6.5 * (-0.6 * (f_khz - 3.3).powi(2)).exp() + 1e-3 * f_khz.powi(4)
}

/// Decide whether to use Mid/Side (M/S) stereo coding for a stereo granule pair.
///
/// Returns `true` when side energy is substantially lower than mid energy.
pub fn decide_ms_stereo(left: &[f64; 576], right: &[f64; 576]) -> bool {
    let mut mid_e = 0.0f64;
    let mut side_e = 0.0f64;
    let inv_sqrt2 = std::f64::consts::FRAC_1_SQRT_2;
    for (&l, &r) in left.iter().zip(right.iter()) {
        let m = (l + r) * inv_sqrt2;
        let s = (l - r) * inv_sqrt2;
        mid_e += m * m;
        side_e += s * s;
    }
    if mid_e < 1e-12 {
        return false;
    }
    side_e < 0.5 * mid_e
}

/// Convert L/R spectra to normalized M/S spectra in place.
pub fn lr_to_ms(left: &mut [f64; 576], right: &mut [f64; 576]) {
    let inv_sqrt2 = std::f64::consts::FRAC_1_SQRT_2;
    for (l, r) in left.iter_mut().zip(right.iter_mut()) {
        let m = (*l + *r) * inv_sqrt2;
        let s = (*l - *r) * inv_sqrt2;
        *l = m;
        *r = s;
    }
}
