//! Quarantined C ABI layer for `lamers` (SONAME `libmp3lame.so.0`).
//!
//! Exports all 191 locked `lame_*` symbols from `docs/abi_symbols_lock.txt`.
//! All `unsafe` code is isolated in this crate with null-pointer guards and `catch_unwind`.

#![allow(clippy::missing_safety_doc)]

mod stubs;

use lamers_core::{ChannelMode, Mp3Config, Mp3Encoder, VbrMode, SAMPLES_PER_FRAME};
use std::ffi::{c_char, c_double, c_float, c_int, c_long, c_short, c_uchar, c_ulong, c_void};
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::ptr;
use std::slice;

static VERSION_C: &[u8] = concat!(env!("CARGO_PKG_VERSION"), "\0").as_bytes();

/// Opaque encoder context matching `lame_global_flags` (`lame_t`).
pub struct LameGlobalFlags {
    pub(crate) config: Mp3Config,
    pub(crate) encoder: Option<Mp3Encoder>,
    pub(crate) out_samplerate: c_int,
    pub(crate) num_samples: c_ulong,
    pub(crate) compression_ratio: c_float,
    pub(crate) vbr_mean_kbps: c_int,
    pub(crate) vbr_min_kbps: c_int,
    pub(crate) vbr_max_kbps: c_int,
    pub(crate) vbr_hard_min: c_int,
    pub(crate) b_write_vbr_tag: c_int,
    pub(crate) write_id3_auto: c_int,
    pub(crate) disable_reservoir: c_int,
    pub(crate) lowpassfreq: c_int,
    pub(crate) highpassfreq: c_int,
    pub(crate) encoder_padding: c_int,
    pub(crate) nogap_total: c_int,
    pub(crate) nogap_index: c_int,
    pub(crate) extension: c_int,
    pub(crate) emphasis: c_int,
    pub(crate) error_protection: c_int,
    pub(crate) strict_iso: c_int,
    pub(crate) force_ms: c_int,
    pub(crate) no_short_blocks: c_int,
    pub(crate) force_short_blocks: c_int,
    pub(crate) free_format: c_int,
    pub(crate) scale: c_float,
    pub(crate) scale_left: c_float,
    pub(crate) scale_right: c_float,
    pub(crate) msfix: c_float,
    pub(crate) inter_ch_ratio: c_float,
    pub(crate) cwlimit: c_float,
    pub(crate) analysis: c_int,
    pub(crate) decode_only: c_int,
    pub(crate) decode_on_the_fly: c_int,
    pub(crate) find_replay_gain: c_int,
    pub(crate) find_peak_sample: c_int,
    pub(crate) ogg: c_int,
    pub(crate) allow_diff_short: c_int,
    pub(crate) use_temporal: c_int,
    pub(crate) padding_type: c_int,
    pub(crate) quant_comp: c_int,
    pub(crate) quant_comp_short: c_int,
    pub(crate) ath_type: c_int,
    pub(crate) ath_only: c_int,
    pub(crate) ath_short: c_int,
    pub(crate) no_ath: c_int,
    pub(crate) ath_lower: c_float,
    pub(crate) athaa_type: c_int,
    pub(crate) athaa_loudapprox: c_int,
    pub(crate) athaa_sensitivity: c_float,
    pub(crate) exp_nspsytune: c_int,
    pub(crate) experimental_x: c_int,
    pub(crate) experimental_y: c_int,
    pub(crate) experimental_z: c_int,
    pub(crate) lowpasswidth: c_int,
    pub(crate) highpasswidth: c_int,
    pub(crate) mode_automs: c_int,
    pub(crate) replaygain_input: c_int,
    pub(crate) replaygain_decode: c_int,
    pub(crate) scale_factor: f32,
}

impl Default for LameGlobalFlags {
    fn default() -> Self {
        Self {
            config: Mp3Config::default(),
            encoder: None,
            out_samplerate: 0,
            num_samples: u32::MAX as c_ulong,
            compression_ratio: 0.0,
            vbr_mean_kbps: 128,
            vbr_min_kbps: 32,
            vbr_max_kbps: 320,
            vbr_hard_min: 0,
            b_write_vbr_tag: 0,
            write_id3_auto: 1,
            disable_reservoir: 0,
            lowpassfreq: 0,
            highpassfreq: 0,
            encoder_padding: 0,
            nogap_total: 0,
            nogap_index: 0,
            extension: 0,
            emphasis: 0,
            error_protection: 0,
            strict_iso: 0,
            force_ms: 0,
            no_short_blocks: 0,
            force_short_blocks: 0,
            free_format: 0,
            scale: 1.0,
            scale_left: 1.0,
            scale_right: 1.0,
            msfix: 0.0,
            inter_ch_ratio: 0.0,
            cwlimit: 0.0,
            analysis: 0,
            decode_only: 0,
            decode_on_the_fly: 0,
            find_replay_gain: 0,
            find_peak_sample: 0,
            ogg: 0,
            allow_diff_short: 0,
            use_temporal: 1,
            padding_type: 2,
            quant_comp: 0,
            quant_comp_short: 0,
            ath_type: 4,
            ath_only: 0,
            ath_short: 0,
            no_ath: 0,
            ath_lower: 0.0,
            athaa_type: 0,
            athaa_loudapprox: 2,
            athaa_sensitivity: 0.0,
            exp_nspsytune: 0,
            experimental_x: 0,
            experimental_y: 0,
            experimental_z: 0,
            lowpasswidth: -1,
            highpasswidth: -1,
            mode_automs: 0,
            replaygain_input: 0,
            replaygain_decode: 0,
            scale_factor: 1.0,
        }
    }
}

impl LameGlobalFlags {
    pub(crate) fn ensure_encoder(&mut self) -> &mut Mp3Encoder {
        if self.encoder.is_none() {
            self.encoder = Some(Mp3Encoder::new(self.config.clone()));
        }
        self.encoder.as_mut().expect("encoder initialized")
    }
}

#[inline]
pub(crate) fn write_output(encoded: &[u8], mp3buf: *mut c_uchar, mp3buf_size: c_int) -> c_int {
    if encoded.is_empty() {
        return 0;
    }
    if mp3buf.is_null() {
        return -1;
    }
    if mp3buf_size > 0 && encoded.len() > mp3buf_size as usize {
        return -1;
    }
    // SAFETY: Caller provides a valid buffer of at least `mp3buf_size` bytes when `mp3buf_size > 0`.
    unsafe {
        ptr::copy_nonoverlapping(encoded.as_ptr(), mp3buf, encoded.len());
    }
    encoded.len() as c_int
}

#[inline]
pub(crate) fn vbr_from_c(v: c_int) -> VbrMode {
    match v {
        1 => VbrMode::Mt,
        2 => VbrMode::Rh,
        3 => VbrMode::Abr,
        4 => VbrMode::Mtrh,
        _ => VbrMode::Off,
    }
}

#[inline]
pub(crate) fn mode_from_c(m: c_int) -> ChannelMode {
    match m {
        0 => ChannelMode::Stereo,
        1 => ChannelMode::JointStereo,
        2 => ChannelMode::DualChannel,
        3 => ChannelMode::Mono,
        _ => ChannelMode::JointStereo,
    }
}

/// Returns the crate version as a null-terminated C string.
#[no_mangle]
pub extern "C" fn lamers_version() -> *const c_char {
    VERSION_C.as_ptr().cast()
}

/// Allocate and initialize a new LAME encoder context.
#[no_mangle]
pub extern "C" fn lame_init() -> *mut LameGlobalFlags {
    catch_unwind(|| Box::into_raw(Box::new(LameGlobalFlags::default())))
        .unwrap_or(ptr::null_mut())
}

/// Free a LAME encoder context previously returned by `lame_init`.
///
/// # Safety
/// `gfp` must be null or a valid pointer returned by `lame_init` not yet freed.
#[no_mangle]
pub unsafe extern "C" fn lame_close(gfp: *mut LameGlobalFlags) -> c_int {
    if gfp.is_null() {
        return 0;
    }
    catch_unwind(AssertUnwindSafe(|| {
        drop(Box::from_raw(gfp));
        0
    }))
    .unwrap_or(-1)
}

/// Initialize internal encoder state from the configured parameters.
///
/// # Safety
/// `gfp` must be null or a valid pointer to `LameGlobalFlags`.
#[no_mangle]
pub unsafe extern "C" fn lame_init_params(gfp: *mut LameGlobalFlags) -> c_int {
    if gfp.is_null() {
        return -1;
    }
    catch_unwind(AssertUnwindSafe(|| {
        let g = &mut *gfp;
        if g.out_samplerate > 0 {
            g.config.sample_rate = g.out_samplerate as u32;
        }
        g.scale_factor = g.scale;
        g.encoder = Some(Mp3Encoder::new(g.config.clone()));
        0
    }))
    .unwrap_or(-1)
}

/// Reset the internal bitstream encoder state.
///
/// # Safety
/// `gfp` must be null or a valid pointer to `LameGlobalFlags`.
#[no_mangle]
pub unsafe extern "C" fn lame_init_bitstream(gfp: *mut LameGlobalFlags) -> c_int {
    if gfp.is_null() {
        return -1;
    }
    catch_unwind(AssertUnwindSafe(|| {
        let g = &mut *gfp;
        if let Some(enc) = g.encoder.as_mut() {
            enc.reset();
        }
        0
    }))
    .unwrap_or(-1)
}

/// Encode planar 16-bit signed integer PCM samples.
///
/// # Safety
/// Input and output pointers must be valid for the specified lengths (or null when `nsamples == 0`).
#[no_mangle]
pub unsafe extern "C" fn lame_encode_buffer(
    gfp: *mut LameGlobalFlags,
    buffer_l: *const c_short,
    buffer_r: *const c_short,
    nsamples: c_int,
    mp3buf: *mut c_uchar,
    mp3buf_size: c_int,
) -> c_int {
    if gfp.is_null() || nsamples < 0 {
        return -1;
    }
    if nsamples == 0 {
        return 0;
    }
    if buffer_l.is_null() {
        return -1;
    }
    catch_unwind(AssertUnwindSafe(|| {
        let g = &mut *gfp;
        let n = nsamples as usize;
        let left = slice::from_raw_parts(buffer_l, n);
        let right = if g.config.channels == 2 && !buffer_r.is_null() {
            slice::from_raw_parts(buffer_r, n)
        } else {
            &[]
        };
        let encoded = g.ensure_encoder().encode_i16_planar(left, right);
        write_output(&encoded, mp3buf, mp3buf_size)
    }))
    .unwrap_or(-1)
}

/// Encode interleaved 16-bit signed integer PCM samples.
///
/// # Safety
/// Input and output pointers must be valid for the specified lengths.
#[no_mangle]
pub unsafe extern "C" fn lame_encode_buffer_interleaved(
    gfp: *mut LameGlobalFlags,
    pcm: *const c_short,
    num_samples: c_int,
    mp3buf: *mut c_uchar,
    mp3buf_size: c_int,
) -> c_int {
    if gfp.is_null() || num_samples < 0 {
        return -1;
    }
    if num_samples == 0 {
        return 0;
    }
    if pcm.is_null() {
        return -1;
    }
    catch_unwind(AssertUnwindSafe(|| {
        let g = &mut *gfp;
        let n = (num_samples as usize).saturating_mul(g.config.channels);
        let samples = slice::from_raw_parts(pcm, n);
        let encoded = g.ensure_encoder().encode_i16_interleaved(samples);
        write_output(&encoded, mp3buf, mp3buf_size)
    }))
    .unwrap_or(-1)
}

/// Encode planar 32-bit integer PCM samples (full-scale i32).
///
/// # Safety
/// Input and output pointers must be valid for the specified lengths.
#[no_mangle]
pub unsafe extern "C" fn lame_encode_buffer_int(
    gfp: *mut LameGlobalFlags,
    buffer_l: *const c_int,
    buffer_r: *const c_int,
    nsamples: c_int,
    mp3buf: *mut c_uchar,
    mp3buf_size: c_int,
) -> c_int {
    if gfp.is_null() || nsamples < 0 {
        return -1;
    }
    if nsamples == 0 {
        return 0;
    }
    if buffer_l.is_null() {
        return -1;
    }
    catch_unwind(AssertUnwindSafe(|| {
        let g = &mut *gfp;
        let n = nsamples as usize;
        let scale = 1.0f32 / (i32::MAX as f32);
        let left: Vec<f32> = slice::from_raw_parts(buffer_l, n)
            .iter()
            .map(|&s| s as f32 * scale)
            .collect();
        let right: Vec<f32> = if g.config.channels == 2 && !buffer_r.is_null() {
            slice::from_raw_parts(buffer_r, n)
                .iter()
                .map(|&s| s as f32 * scale)
                .collect()
        } else {
            Vec::new()
        };
        let encoded = g.ensure_encoder().encode_f32_planar(&left, &right);
        write_output(&encoded, mp3buf, mp3buf_size)
    }))
    .unwrap_or(-1)
}

/// Encode interleaved 32-bit integer PCM samples.
///
/// # Safety
/// Input and output pointers must be valid for the specified lengths.
#[no_mangle]
pub unsafe extern "C" fn lame_encode_buffer_interleaved_int(
    gfp: *mut LameGlobalFlags,
    pcm: *const c_int,
    nsamples: c_int,
    mp3buf: *mut c_uchar,
    mp3buf_size: c_int,
) -> c_int {
    if gfp.is_null() || nsamples < 0 {
        return -1;
    }
    if nsamples == 0 {
        return 0;
    }
    if pcm.is_null() {
        return -1;
    }
    catch_unwind(AssertUnwindSafe(|| {
        let g = &mut *gfp;
        let n = (nsamples as usize).saturating_mul(g.config.channels);
        let scale = 1.0f32 / (i32::MAX as f32);
        let samples: Vec<f32> = slice::from_raw_parts(pcm, n)
            .iter()
            .map(|&s| s as f32 * scale)
            .collect();
        let encoded = g.ensure_encoder().encode_f32_interleaved(&samples);
        write_output(&encoded, mp3buf, mp3buf_size)
    }))
    .unwrap_or(-1)
}

/// Encode planar `f32` PCM samples scaled to `[-32768.0, 32768.0]`.
///
/// # Safety
/// Input and output pointers must be valid for the specified lengths.
#[no_mangle]
pub unsafe extern "C" fn lame_encode_buffer_float(
    gfp: *mut LameGlobalFlags,
    pcm_l: *const c_float,
    pcm_r: *const c_float,
    nsamples: c_int,
    mp3buf: *mut c_uchar,
    mp3buf_size: c_int,
) -> c_int {
    if gfp.is_null() || nsamples < 0 {
        return -1;
    }
    if nsamples == 0 {
        return 0;
    }
    if pcm_l.is_null() {
        return -1;
    }
    catch_unwind(AssertUnwindSafe(|| {
        let g = &mut *gfp;
        let n = nsamples as usize;
        let scale = 1.0f32 / 32768.0;
        let left: Vec<f32> = slice::from_raw_parts(pcm_l, n)
            .iter()
            .map(|&s| s * scale)
            .collect();
        let right: Vec<f32> = if g.config.channels == 2 && !pcm_r.is_null() {
            slice::from_raw_parts(pcm_r, n)
                .iter()
                .map(|&s| s * scale)
                .collect()
        } else {
            Vec::new()
        };
        let encoded = g.ensure_encoder().encode_f32_planar(&left, &right);
        write_output(&encoded, mp3buf, mp3buf_size)
    }))
    .unwrap_or(-1)
}

/// Encode planar IEEE `f32` PCM samples normalized to `[-1.0, 1.0]`.
///
/// # Safety
/// Input and output pointers must be valid for the specified lengths.
#[no_mangle]
pub unsafe extern "C" fn lame_encode_buffer_ieee_float(
    gfp: *mut LameGlobalFlags,
    pcm_l: *const c_float,
    pcm_r: *const c_float,
    nsamples: c_int,
    mp3buf: *mut c_uchar,
    mp3buf_size: c_int,
) -> c_int {
    if gfp.is_null() || nsamples < 0 {
        return -1;
    }
    if nsamples == 0 {
        return 0;
    }
    if pcm_l.is_null() {
        return -1;
    }
    catch_unwind(AssertUnwindSafe(|| {
        let g = &mut *gfp;
        let n = nsamples as usize;
        let left = slice::from_raw_parts(pcm_l, n);
        let right = if g.config.channels == 2 && !pcm_r.is_null() {
            slice::from_raw_parts(pcm_r, n)
        } else {
            &[]
        };
        let encoded = g.ensure_encoder().encode_f32_planar(left, right);
        write_output(&encoded, mp3buf, mp3buf_size)
    }))
    .unwrap_or(-1)
}

/// Encode interleaved IEEE `f32` PCM samples normalized to `[-1.0, 1.0]`.
///
/// # Safety
/// Input and output pointers must be valid for the specified lengths.
#[no_mangle]
pub unsafe extern "C" fn lame_encode_buffer_interleaved_ieee_float(
    gfp: *mut LameGlobalFlags,
    pcm: *const c_float,
    nsamples: c_int,
    mp3buf: *mut c_uchar,
    mp3buf_size: c_int,
) -> c_int {
    if gfp.is_null() || nsamples < 0 {
        return -1;
    }
    if nsamples == 0 {
        return 0;
    }
    if pcm.is_null() {
        return -1;
    }
    catch_unwind(AssertUnwindSafe(|| {
        let g = &mut *gfp;
        let n = (nsamples as usize).saturating_mul(g.config.channels);
        let samples = slice::from_raw_parts(pcm, n);
        let encoded = g.ensure_encoder().encode_f32_interleaved(samples);
        write_output(&encoded, mp3buf, mp3buf_size)
    }))
    .unwrap_or(-1)
}

/// Encode planar IEEE `f64` PCM samples normalized to `[-1.0, 1.0]`.
///
/// # Safety
/// Input and output pointers must be valid for the specified lengths.
#[no_mangle]
pub unsafe extern "C" fn lame_encode_buffer_ieee_double(
    gfp: *mut LameGlobalFlags,
    pcm_l: *const c_double,
    pcm_r: *const c_double,
    nsamples: c_int,
    mp3buf: *mut c_uchar,
    mp3buf_size: c_int,
) -> c_int {
    if gfp.is_null() || nsamples < 0 {
        return -1;
    }
    if nsamples == 0 {
        return 0;
    }
    if pcm_l.is_null() {
        return -1;
    }
    catch_unwind(AssertUnwindSafe(|| {
        let g = &mut *gfp;
        let n = nsamples as usize;
        let left: Vec<f32> = slice::from_raw_parts(pcm_l, n)
            .iter()
            .map(|&s| s as f32)
            .collect();
        let right: Vec<f32> = if g.config.channels == 2 && !pcm_r.is_null() {
            slice::from_raw_parts(pcm_r, n)
                .iter()
                .map(|&s| s as f32)
                .collect()
        } else {
            Vec::new()
        };
        let encoded = g.ensure_encoder().encode_f32_planar(&left, &right);
        write_output(&encoded, mp3buf, mp3buf_size)
    }))
    .unwrap_or(-1)
}

/// Encode interleaved IEEE `f64` PCM samples normalized to `[-1.0, 1.0]`.
///
/// # Safety
/// Input and output pointers must be valid for the specified lengths.
#[no_mangle]
pub unsafe extern "C" fn lame_encode_buffer_interleaved_ieee_double(
    gfp: *mut LameGlobalFlags,
    pcm: *const c_double,
    nsamples: c_int,
    mp3buf: *mut c_uchar,
    mp3buf_size: c_int,
) -> c_int {
    if gfp.is_null() || nsamples < 0 {
        return -1;
    }
    if nsamples == 0 {
        return 0;
    }
    if pcm.is_null() {
        return -1;
    }
    catch_unwind(AssertUnwindSafe(|| {
        let g = &mut *gfp;
        let n = (nsamples as usize).saturating_mul(g.config.channels);
        let samples: Vec<f32> = slice::from_raw_parts(pcm, n)
            .iter()
            .map(|&s| s as f32)
            .collect();
        let encoded = g.ensure_encoder().encode_f32_interleaved(&samples);
        write_output(&encoded, mp3buf, mp3buf_size)
    }))
    .unwrap_or(-1)
}

/// Encode planar `c_long` PCM samples.
///
/// # Safety
/// Input and output pointers must be valid for the specified lengths.
#[no_mangle]
pub unsafe extern "C" fn lame_encode_buffer_long(
    gfp: *mut LameGlobalFlags,
    buffer_l: *const c_long,
    buffer_r: *const c_long,
    nsamples: c_int,
    mp3buf: *mut c_uchar,
    mp3buf_size: c_int,
) -> c_int {
    lame_encode_buffer_long2(gfp, buffer_l, buffer_r, nsamples, mp3buf, mp3buf_size)
}

/// Encode planar `c_long` PCM samples (scaled by 2^-31).
///
/// # Safety
/// Input and output pointers must be valid for the specified lengths.
#[no_mangle]
pub unsafe extern "C" fn lame_encode_buffer_long2(
    gfp: *mut LameGlobalFlags,
    buffer_l: *const c_long,
    buffer_r: *const c_long,
    nsamples: c_int,
    mp3buf: *mut c_uchar,
    mp3buf_size: c_int,
) -> c_int {
    if gfp.is_null() || nsamples < 0 {
        return -1;
    }
    if nsamples == 0 {
        return 0;
    }
    if buffer_l.is_null() {
        return -1;
    }
    catch_unwind(AssertUnwindSafe(|| {
        let g = &mut *gfp;
        let n = nsamples as usize;
        let scale = 1.0f64 / 2_147_483_648.0;
        let left: Vec<f32> = slice::from_raw_parts(buffer_l, n)
            .iter()
            .map(|&s| (s as f64 * scale) as f32)
            .collect();
        let right: Vec<f32> = if g.config.channels == 2 && !buffer_r.is_null() {
            slice::from_raw_parts(buffer_r, n)
                .iter()
                .map(|&s| (s as f64 * scale) as f32)
                .collect()
        } else {
            Vec::new()
        };
        let encoded = g.ensure_encoder().encode_f32_planar(&left, &right);
        write_output(&encoded, mp3buf, mp3buf_size)
    }))
    .unwrap_or(-1)
}

/// Flush remaining buffered samples into `mp3buf`.
///
/// # Safety
/// `gfp` and `mp3buf` must be valid pointers.
#[no_mangle]
pub unsafe extern "C" fn lame_encode_flush(
    gfp: *mut LameGlobalFlags,
    mp3buf: *mut c_uchar,
    size: c_int,
) -> c_int {
    if gfp.is_null() {
        return -1;
    }
    catch_unwind(AssertUnwindSafe(|| {
        let g = &mut *gfp;
        let encoded = g.ensure_encoder().flush();
        write_output(&encoded, mp3buf, size)
    }))
    .unwrap_or(-1)
}

/// Flush remaining samples without adding gapless padding.
///
/// # Safety
/// `gfp` and `mp3buf` must be valid pointers.
#[no_mangle]
pub unsafe extern "C" fn lame_encode_flush_nogap(
    gfp: *mut LameGlobalFlags,
    mp3buf: *mut c_uchar,
    size: c_int,
) -> c_int {
    lame_encode_flush(gfp, mp3buf, size)
}

/// Flush and close the encoder context.
///
/// # Safety
/// `gfp` must be null or a valid pointer returned by `lame_init`.
#[no_mangle]
pub unsafe extern "C" fn lame_encode_finish(
    gfp: *mut LameGlobalFlags,
    mp3buf: *mut c_uchar,
    size: c_int,
) -> c_int {
    if gfp.is_null() {
        return -1;
    }
    let written = lame_encode_flush(gfp, mp3buf, size);
    lame_close(gfp);
    written
}

/// Return the MPEG version (1 = MPEG-1).
///
/// # Safety
/// `gfp` must be null or a valid pointer.
#[no_mangle]
pub unsafe extern "C" fn lame_get_version(gfp: *const LameGlobalFlags) -> c_int {
    if gfp.is_null() {
        return -1;
    }
    1
}

/// Return framesize in samples per frame (1152 for MPEG-1 Layer III).
///
/// # Safety
/// `gfp` must be null or a valid pointer.
#[no_mangle]
pub unsafe extern "C" fn lame_get_framesize(gfp: *const LameGlobalFlags) -> c_int {
    if gfp.is_null() {
        return 0;
    }
    SAMPLES_PER_FRAME as c_int
}

/// Return encoder delay in samples.
///
/// # Safety
/// `gfp` must be null or a valid pointer.
#[no_mangle]
pub unsafe extern "C" fn lame_get_encoder_delay(gfp: *const LameGlobalFlags) -> c_int {
    if gfp.is_null() {
        return -1;
    }
    let g = &*gfp;
    g.encoder
        .as_ref()
        .map_or(576, |e| e.encoder_delay() as c_int)
}

/// Return encoder padding in samples.
///
/// # Safety
/// `gfp` must be null or a valid pointer.
#[no_mangle]
pub unsafe extern "C" fn lame_get_encoder_padding(gfp: *const LameGlobalFlags) -> c_int {
    if gfp.is_null() {
        return -1;
    }
    (&*gfp).encoder_padding
}

/// Return number of frames encoded so far.
///
/// # Safety
/// `gfp` must be null or a valid pointer.
#[no_mangle]
pub unsafe extern "C" fn lame_get_frameNum(gfp: *const LameGlobalFlags) -> c_int {
    if gfp.is_null() {
        return 0;
    }
    (&*gfp)
        .encoder
        .as_ref()
        .map_or(0, |e| e.frames_encoded() as c_int)
}

/// Return `lame_get_totalframes` estimate.
///
/// # Safety
/// `gfp` must be null or a valid pointer.
#[no_mangle]
pub unsafe extern "C" fn lame_get_totalframes(gfp: *const LameGlobalFlags) -> c_int {
    if gfp.is_null() {
        return 0;
    }
    let g = &*gfp;
    if g.num_samples == u32::MAX as c_ulong {
        0
    } else {
        g.num_samples.div_ceil(SAMPLES_PER_FRAME as c_ulong) as c_int
    }
}

/// Unused callback parameter placeholder for `lame_set_errorf`/`debugf`/`msgf`.
pub type LameReportFn = Option<unsafe extern "C" fn(*const c_char, *mut c_void)>;

/// Core getter/setter exports for `LameGlobalFlags`.
#[no_mangle]
pub unsafe extern "C" fn lame_set_in_samplerate(gfp: *mut LameGlobalFlags, sr: c_int) -> c_int {
    if gfp.is_null() || sr <= 0 {
        return -1;
    }
    (&mut *gfp).config.sample_rate = sr as u32;
    0
}

#[no_mangle]
pub unsafe extern "C" fn lame_get_in_samplerate(gfp: *const LameGlobalFlags) -> c_int {
    if gfp.is_null() {
        return -1;
    }
    (&*gfp).config.sample_rate as c_int
}

#[no_mangle]
pub unsafe extern "C" fn lame_set_out_samplerate(gfp: *mut LameGlobalFlags, sr: c_int) -> c_int {
    if gfp.is_null() {
        return -1;
    }
    (&mut *gfp).out_samplerate = sr;
    0
}

#[no_mangle]
pub unsafe extern "C" fn lame_get_out_samplerate(gfp: *const LameGlobalFlags) -> c_int {
    if gfp.is_null() {
        return -1;
    }
    let g = &*gfp;
    if g.out_samplerate > 0 {
        g.out_samplerate
    } else {
        g.config.sample_rate as c_int
    }
}

#[no_mangle]
pub unsafe extern "C" fn lame_get_samplerate(gfp: *const LameGlobalFlags) -> c_int {
    lame_get_out_samplerate(gfp)
}

#[no_mangle]
pub unsafe extern "C" fn lame_set_num_channels(gfp: *mut LameGlobalFlags, ch: c_int) -> c_int {
    if gfp.is_null() || !(1..=2).contains(&ch) {
        return -1;
    }
    (&mut *gfp).config.channels = ch as usize;
    0
}

#[no_mangle]
pub unsafe extern "C" fn lame_get_num_channels(gfp: *const LameGlobalFlags) -> c_int {
    if gfp.is_null() {
        return -1;
    }
    (&*gfp).config.channels as c_int
}

#[no_mangle]
pub unsafe extern "C" fn lame_set_brate(gfp: *mut LameGlobalFlags, brate: c_int) -> c_int {
    if gfp.is_null() {
        return -1;
    }
    (&mut *gfp).config.bitrate_kbps = brate.max(0) as u32;
    0
}

#[no_mangle]
pub unsafe extern "C" fn lame_get_brate(gfp: *const LameGlobalFlags) -> c_int {
    if gfp.is_null() {
        return -1;
    }
    (&*gfp).config.bitrate_kbps as c_int
}

#[no_mangle]
pub unsafe extern "C" fn lame_set_quality(gfp: *mut LameGlobalFlags, q: c_int) -> c_int {
    if gfp.is_null() {
        return -1;
    }
    (&mut *gfp).config.quality = q.clamp(0, 9) as u8;
    0
}

#[no_mangle]
pub unsafe extern "C" fn lame_get_quality(gfp: *const LameGlobalFlags) -> c_int {
    if gfp.is_null() {
        return -1;
    }
    (&*gfp).config.quality as c_int
}

#[no_mangle]
pub unsafe extern "C" fn lame_set_VBR(gfp: *mut LameGlobalFlags, vbr: c_int) -> c_int {
    if gfp.is_null() {
        return -1;
    }
    (&mut *gfp).config.vbr_mode = vbr_from_c(vbr);
    0
}

#[no_mangle]
pub unsafe extern "C" fn lame_get_VBR(gfp: *const LameGlobalFlags) -> c_int {
    if gfp.is_null() {
        return 0;
    }
    (&*gfp).config.vbr_mode as c_int
}

#[no_mangle]
pub unsafe extern "C" fn lame_set_VBR_q(gfp: *mut LameGlobalFlags, q: c_int) -> c_int {
    if gfp.is_null() {
        return -1;
    }
    (&mut *gfp).config.vbr_quality = q.clamp(0, 9) as f32;
    0
}

#[no_mangle]
pub unsafe extern "C" fn lame_get_VBR_q(gfp: *const LameGlobalFlags) -> c_int {
    if gfp.is_null() {
        return -1;
    }
    (&*gfp).config.vbr_quality as c_int
}

#[no_mangle]
pub unsafe extern "C" fn lame_set_VBR_quality(gfp: *mut LameGlobalFlags, q: c_float) -> c_int {
    if gfp.is_null() {
        return -1;
    }
    (&mut *gfp).config.vbr_quality = q.clamp(0.0, 9.0);
    0
}

#[no_mangle]
pub unsafe extern "C" fn lame_get_VBR_quality(gfp: *const LameGlobalFlags) -> c_float {
    if gfp.is_null() {
        return -1.0;
    }
    (&*gfp).config.vbr_quality
}

#[no_mangle]
pub unsafe extern "C" fn lame_set_mode(gfp: *mut LameGlobalFlags, mode: c_int) -> c_int {
    if gfp.is_null() {
        return -1;
    }
    (&mut *gfp).config.channel_mode = mode_from_c(mode);
    0
}

#[no_mangle]
pub unsafe extern "C" fn lame_get_mode(gfp: *const LameGlobalFlags) -> c_int {
    if gfp.is_null() {
        return -1;
    }
    (&*gfp).config.channel_mode as c_int
}
