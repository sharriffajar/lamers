//! Remaining locked `lame_*` C ABI symbols for exact 191/191 `libmp3lame.so.0` parity.

use crate::{LameGlobalFlags, LameReportFn};
use std::ffi::{c_char, c_float, c_int, c_uchar, c_ulong, c_void};

macro_rules! field_pair_int {
    ($setter:ident, $getter:ident, $field:ident) => {
        #[no_mangle]
        pub unsafe extern "C" fn $setter(gfp: *mut LameGlobalFlags, val: c_int) -> c_int {
            if gfp.is_null() {
                return -1;
            }
            (&mut *gfp).$field = val;
            0
        }

        #[no_mangle]
        pub unsafe extern "C" fn $getter(gfp: *const LameGlobalFlags) -> c_int {
            if gfp.is_null() {
                return -1;
            }
            (&*gfp).$field
        }
    };
}

macro_rules! field_pair_float {
    ($setter:ident, $getter:ident, $field:ident) => {
        #[no_mangle]
        pub unsafe extern "C" fn $setter(gfp: *mut LameGlobalFlags, val: c_float) -> c_int {
            if gfp.is_null() {
                return -1;
            }
            (&mut *gfp).$field = val;
            0
        }

        #[no_mangle]
        pub unsafe extern "C" fn $getter(gfp: *const LameGlobalFlags) -> c_float {
            if gfp.is_null() {
                return -1.0;
            }
            (&*gfp).$field
        }
    };
}

// Config field getter/setter pairs.
field_pair_int!(lame_set_VBR_hard_min, lame_get_VBR_hard_min, vbr_hard_min);
field_pair_int!(lame_set_VBR_mean_bitrate_kbps, lame_get_VBR_mean_bitrate_kbps, vbr_mean_kbps);
field_pair_int!(lame_set_VBR_min_bitrate_kbps, lame_get_VBR_min_bitrate_kbps, vbr_min_kbps);
field_pair_int!(lame_set_VBR_max_bitrate_kbps, lame_get_VBR_max_bitrate_kbps, vbr_max_kbps);
field_pair_int!(lame_set_bWriteVbrTag, lame_get_bWriteVbrTag, b_write_vbr_tag);
field_pair_int!(lame_set_write_id3tag_automatic, lame_get_write_id3tag_automatic, write_id3_auto);
field_pair_int!(lame_set_disable_reservoir, lame_get_disable_reservoir, disable_reservoir);
field_pair_int!(lame_set_lowpassfreq, lame_get_lowpassfreq, lowpassfreq);
field_pair_int!(lame_set_highpassfreq, lame_get_highpassfreq, highpassfreq);
field_pair_int!(lame_set_lowpasswidth, lame_get_lowpasswidth, lowpasswidth);
field_pair_int!(lame_set_highpasswidth, lame_get_highpasswidth, highpasswidth);
field_pair_int!(lame_set_nogap_total, lame_get_nogap_total, nogap_total);
field_pair_int!(lame_set_nogap_currentindex, lame_get_nogap_currentindex, nogap_index);
field_pair_int!(lame_set_extension, lame_get_extension, extension);
field_pair_int!(lame_set_emphasis, lame_get_emphasis, emphasis);
field_pair_int!(lame_set_error_protection, lame_get_error_protection, error_protection);
field_pair_int!(lame_set_strict_ISO, lame_get_strict_ISO, strict_iso);
field_pair_int!(lame_set_force_ms, lame_get_force_ms, force_ms);
field_pair_int!(lame_set_no_short_blocks, lame_get_no_short_blocks, no_short_blocks);
field_pair_int!(lame_set_force_short_blocks, lame_get_force_short_blocks, force_short_blocks);
field_pair_int!(lame_set_free_format, lame_get_free_format, free_format);
field_pair_int!(lame_set_analysis, lame_get_analysis, analysis);
field_pair_int!(lame_set_decode_only, lame_get_decode_only, decode_only);
field_pair_int!(lame_set_decode_on_the_fly, lame_get_decode_on_the_fly, decode_on_the_fly);
field_pair_int!(lame_set_findReplayGain, lame_get_findReplayGain, find_replay_gain);
field_pair_int!(lame_set_findPeakSample, lame_get_findPeakSample, find_peak_sample);
field_pair_int!(lame_set_ReplayGain_input, lame_get_ReplayGain_input, replaygain_input);
field_pair_int!(lame_set_ReplayGain_decode, lame_get_ReplayGain_decode, replaygain_decode);
field_pair_int!(lame_set_ogg, lame_get_ogg, ogg);
field_pair_int!(lame_set_allow_diff_short, lame_get_allow_diff_short, allow_diff_short);
field_pair_int!(lame_set_useTemporal, lame_get_useTemporal, use_temporal);
field_pair_int!(lame_set_padding_type, lame_get_padding_type, padding_type);
field_pair_int!(lame_set_quant_comp, lame_get_quant_comp, quant_comp);
field_pair_int!(lame_set_quant_comp_short, lame_get_quant_comp_short, quant_comp_short);
field_pair_int!(lame_set_ATHtype, lame_get_ATHtype, ath_type);
field_pair_int!(lame_set_ATHonly, lame_get_ATHonly, ath_only);
field_pair_int!(lame_set_ATHshort, lame_get_ATHshort, ath_short);
field_pair_int!(lame_set_noATH, lame_get_noATH, no_ath);
field_pair_int!(lame_set_athaa_type, lame_get_athaa_type, athaa_type);
field_pair_int!(lame_set_athaa_loudapprox, lame_get_athaa_loudapprox, athaa_loudapprox);
field_pair_int!(lame_set_exp_nspsytune, lame_get_exp_nspsytune, exp_nspsytune);
field_pair_int!(lame_set_experimentalX, lame_get_experimentalX, experimental_x);
field_pair_int!(lame_set_experimentalY, lame_get_experimentalY, experimental_y);
field_pair_int!(lame_set_experimentalZ, lame_get_experimentalZ, experimental_z);
field_pair_int!(lame_set_mode_automs, lame_get_mode_automs, mode_automs);

field_pair_float!(lame_set_compression_ratio, lame_get_compression_ratio, compression_ratio);
field_pair_float!(lame_set_scale, lame_get_scale, scale);
field_pair_float!(lame_set_scale_left, lame_get_scale_left, scale_left);
field_pair_float!(lame_set_scale_right, lame_get_scale_right, scale_right);
field_pair_float!(lame_set_msfix, lame_get_msfix, msfix);
field_pair_float!(lame_set_interChRatio, lame_get_interChRatio, inter_ch_ratio);
field_pair_float!(lame_set_cwlimit, lame_get_cwlimit, cwlimit);
field_pair_float!(lame_set_ATHlower, lame_get_ATHlower, ath_lower);
field_pair_float!(lame_set_athaa_sensitivity, lame_get_athaa_sensitivity, athaa_sensitivity);

// Copyright / Original mapped directly to Mp3Config.
#[no_mangle]
pub unsafe extern "C" fn lame_set_copyright(gfp: *mut LameGlobalFlags, val: c_int) -> c_int {
    if gfp.is_null() {
        return -1;
    }
    (&mut *gfp).config.copyright = val != 0;
    0
}

#[no_mangle]
pub unsafe extern "C" fn lame_get_copyright(gfp: *const LameGlobalFlags) -> c_int {
    if gfp.is_null() {
        return -1;
    }
    c_int::from((&*gfp).config.copyright)
}

#[no_mangle]
pub unsafe extern "C" fn lame_set_original(gfp: *mut LameGlobalFlags, val: c_int) -> c_int {
    if gfp.is_null() {
        return -1;
    }
    (&mut *gfp).config.original = val != 0;
    0
}

#[no_mangle]
pub unsafe extern "C" fn lame_get_original(gfp: *const LameGlobalFlags) -> c_int {
    if gfp.is_null() {
        return -1;
    }
    c_int::from((&*gfp).config.original)
}

#[no_mangle]
pub unsafe extern "C" fn lame_set_num_samples(gfp: *mut LameGlobalFlags, n: c_ulong) -> c_int {
    if gfp.is_null() {
        return -1;
    }
    (&mut *gfp).num_samples = n;
    0
}

#[no_mangle]
pub unsafe extern "C" fn lame_get_num_samples(gfp: *const LameGlobalFlags) -> c_ulong {
    if gfp.is_null() {
        return 0;
    }
    (&*gfp).num_samples
}

// Preset & logging hooks.
#[no_mangle]
pub unsafe extern "C" fn lame_set_preset(gfp: *mut LameGlobalFlags, preset: c_int) -> c_int {
    if gfp.is_null() {
        return -1;
    }
    let g = &mut *gfp;
    if (32..=320).contains(&preset) {
        g.config.bitrate_kbps = preset as u32;
    }
    preset
}

#[no_mangle]
pub unsafe extern "C" fn lame_set_preset_expopts(gfp: *mut LameGlobalFlags, _opt: c_int) -> c_int {
    if gfp.is_null() {
        return -1;
    }
    0
}

#[no_mangle]
pub unsafe extern "C" fn lame_set_asm_optimizations(
    gfp: *mut LameGlobalFlags,
    _opt: c_int,
    _val: c_int,
) -> c_int {
    if gfp.is_null() {
        return -1;
    }
    0
}

#[no_mangle]
pub unsafe extern "C" fn lame_set_errorf(gfp: *mut LameGlobalFlags, _f: LameReportFn) -> c_int {
    if gfp.is_null() {
        return -1;
    }
    0
}

#[no_mangle]
pub unsafe extern "C" fn lame_set_debugf(gfp: *mut LameGlobalFlags, _f: LameReportFn) -> c_int {
    if gfp.is_null() {
        return -1;
    }
    0
}

#[no_mangle]
pub unsafe extern "C" fn lame_set_msgf(gfp: *mut LameGlobalFlags, _f: LameReportFn) -> c_int {
    if gfp.is_null() {
        return -1;
    }
    0
}

#[no_mangle]
pub unsafe extern "C" fn lame_print_config(_gfp: *const LameGlobalFlags) {}

#[no_mangle]
pub unsafe extern "C" fn lame_print_internals(_gfp: *const LameGlobalFlags) {}

// Query helpers returning safe defaults.
#[no_mangle]
pub unsafe extern "C" fn lame_get_bitrate(mpeg_version: c_int, table_index: c_int) -> c_int {
    if mpeg_version == 1 && (0..16).contains(&table_index) {
        lamers_core::tables::BITRATES_KBPS[table_index as usize] as c_int
    } else {
        -1
    }
}

#[no_mangle]
pub unsafe extern "C" fn lame_get_lametag_frame(
    _gfp: *const LameGlobalFlags,
    _buffer: *mut c_uchar,
    _size: usize,
) -> usize {
    0
}

#[no_mangle]
pub unsafe extern "C" fn lame_get_id3v1_tag(
    _gfp: *const LameGlobalFlags,
    _buffer: *mut c_uchar,
    _size: usize,
) -> usize {
    0
}

#[no_mangle]
pub unsafe extern "C" fn lame_get_id3v2_tag(
    _gfp: *const LameGlobalFlags,
    _buffer: *mut c_uchar,
    _size: usize,
) -> usize {
    0
}

#[no_mangle]
pub unsafe extern "C" fn lame_get_size_mp3buffer(gfp: *const LameGlobalFlags) -> c_int {
    if gfp.is_null() {
        return 0;
    }
    7200 + 2048
}

#[no_mangle]
pub unsafe extern "C" fn lame_get_maximum_number_of_samples(
    _gfp: *const LameGlobalFlags,
    buffer_size: usize,
) -> c_int {
    if buffer_size < 7200 {
        0
    } else {
        ((buffer_size - 7200) * 4 / 5) as c_int
    }
}

#[no_mangle]
pub unsafe extern "C" fn lame_get_mf_samples_to_encode(_gfp: *const LameGlobalFlags) -> c_int {
    0
}

#[no_mangle]
pub unsafe extern "C" fn lame_get_PeakSample(_gfp: *const LameGlobalFlags) -> c_float {
    0.0
}

#[no_mangle]
pub unsafe extern "C" fn lame_get_RadioGain(_gfp: *const LameGlobalFlags) -> c_int {
    0
}

#[no_mangle]
pub unsafe extern "C" fn lame_get_AudiophileGain(_gfp: *const LameGlobalFlags) -> c_int {
    0
}

#[no_mangle]
pub unsafe extern "C" fn lame_get_noclipGainChange(_gfp: *const LameGlobalFlags) -> c_int {
    0
}

#[no_mangle]
pub unsafe extern "C" fn lame_get_noclipScale(_gfp: *const LameGlobalFlags) -> c_float {
    1.0
}

#[no_mangle]
pub unsafe extern "C" fn lame_mp3_tags_fid(_gfp: *mut LameGlobalFlags, _fid: *mut c_void) {}

// Histogram queries (zero-fill safely).
#[no_mangle]
pub unsafe extern "C" fn lame_bitrate_kbps(_gfp: *const LameGlobalFlags, bitrate_kbps: *mut c_int) {
    if !bitrate_kbps.is_null() {
        for i in 0..14 {
            *bitrate_kbps.add(i) = 0;
        }
    }
}

#[no_mangle]
pub unsafe extern "C" fn lame_bitrate_hist(_gfp: *const LameGlobalFlags, bitrate_count: *mut c_int) {
    if !bitrate_count.is_null() {
        for i in 0..14 {
            *bitrate_count.add(i) = 0;
        }
    }
}

#[no_mangle]
pub unsafe extern "C" fn lame_stereo_mode_hist(
    _gfp: *const LameGlobalFlags,
    stereo_mode_count: *mut c_int,
) {
    if !stereo_mode_count.is_null() {
        for i in 0..4 {
            *stereo_mode_count.add(i) = 0;
        }
    }
}

#[no_mangle]
pub unsafe extern "C" fn lame_bitrate_stereo_mode_hist(
    _gfp: *const LameGlobalFlags,
    bitrate_stmode_count: *mut [c_int; 4],
) {
    if !bitrate_stmode_count.is_null() {
        for i in 0..14 {
            *bitrate_stmode_count.add(i) = [0; 4];
        }
    }
}

#[no_mangle]
pub unsafe extern "C" fn lame_block_type_hist(
    _gfp: *const LameGlobalFlags,
    btype_count: *mut c_int,
) {
    if !btype_count.is_null() {
        for i in 0..6 {
            *btype_count.add(i) = 0;
        }
    }
}

#[no_mangle]
pub unsafe extern "C" fn lame_bitrate_block_type_hist(
    _gfp: *const LameGlobalFlags,
    bitrate_btype_count: *mut [c_int; 6],
) {
    if !bitrate_btype_count.is_null() {
        for i in 0..14 {
            *bitrate_btype_count.add(i) = [0; 6];
        }
    }
}

// Legacy deprecated decoder stubs (lamers is encoder-focused).
#[no_mangle]
pub unsafe extern "C" fn lame_decode_init() -> c_int {
    -1
}

#[no_mangle]
pub unsafe extern "C" fn lame_decode_exit() -> c_int {
    0
}

#[no_mangle]
pub unsafe extern "C" fn lame_decode(
    _mp3buf: *mut c_uchar,
    _len: c_int,
    _pcm_l: *mut i16,
    _pcm_r: *mut i16,
) -> c_int {
    -1
}

#[no_mangle]
pub unsafe extern "C" fn lame_decode1(
    _mp3buf: *mut c_uchar,
    _len: c_int,
    _pcm_l: *mut i16,
    _pcm_r: *mut i16,
) -> c_int {
    -1
}

#[no_mangle]
pub unsafe extern "C" fn lame_decode_headers(
    _mp3buf: *mut c_uchar,
    _len: c_int,
    _pcm_l: *mut i16,
    _pcm_r: *mut i16,
    _mp3data: *mut c_void,
) -> c_int {
    -1
}

#[no_mangle]
pub unsafe extern "C" fn lame_decode1_headers(
    _mp3buf: *mut c_uchar,
    _len: c_int,
    _pcm_l: *mut i16,
    _pcm_r: *mut i16,
    _mp3data: *mut c_void,
) -> c_int {
    -1
}

#[no_mangle]
pub unsafe extern "C" fn lame_decode1_headersB(
    _mp3buf: *mut c_uchar,
    _len: c_int,
    _pcm_l: *mut i16,
    _pcm_r: *mut i16,
    _mp3data: *mut c_void,
    _enc_delay: *mut c_int,
    _enc_padding: *mut c_int,
) -> c_int {
    -1
}

// Unused import guard for c_char if future stubs need it.
#[allow(dead_code)]
const _UNUSED_CHAR: Option<*const c_char> = None;
