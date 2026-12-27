use mp3lame::{
    lame_close, lame_encode_buffer, lame_encode_buffer_ieee_float, lame_encode_buffer_interleaved,
    lame_encode_flush, lame_get_brate, lame_get_encoder_delay, lame_get_framesize,
    lame_get_in_samplerate, lame_get_num_channels, lame_get_version, lame_init, lame_init_params,
    lame_set_VBR, lame_set_brate, lame_set_in_samplerate, lame_set_num_channels, lame_set_quality,
    lamers_version,
};
use std::f32::consts::TAU;
use std::ptr;

#[test]
fn null_pointer_guards_do_not_crash() {
    unsafe {
        assert!(!lamers_version().is_null());
        assert_eq!(lame_close(ptr::null_mut()), 0);
        assert_eq!(lame_init_params(ptr::null_mut()), -1);
        assert_eq!(lame_set_in_samplerate(ptr::null_mut(), 44100), -1);
        assert_eq!(lame_get_in_samplerate(ptr::null()), -1);
        assert_eq!(lame_set_num_channels(ptr::null_mut(), 2), -1);
        assert_eq!(lame_get_num_channels(ptr::null()), -1);
        assert_eq!(lame_set_brate(ptr::null_mut(), 128), -1);
        assert_eq!(lame_get_brate(ptr::null()), -1);
        assert_eq!(lame_set_quality(ptr::null_mut(), 2), -1);
        assert_eq!(lame_set_VBR(ptr::null_mut(), 0), -1);
        assert_eq!(lame_get_version(ptr::null()), -1);
        assert_eq!(lame_get_framesize(ptr::null()), 0);
        assert_eq!(lame_get_encoder_delay(ptr::null()), -1);
        assert_eq!(
            lame_encode_buffer(ptr::null_mut(), ptr::null(), ptr::null(), 10, ptr::null_mut(), 0),
            -1
        );
        assert_eq!(
            lame_encode_buffer_interleaved(ptr::null_mut(), ptr::null(), 10, ptr::null_mut(), 0),
            -1
        );
        assert_eq!(lame_encode_flush(ptr::null_mut(), ptr::null_mut(), 0), -1);
    }
}

#[test]
fn invalid_parameters_and_small_buffers_fail_safely() {
    unsafe {
        let gfp = lame_init();
        assert!(!gfp.is_null());
        assert_eq!(lame_set_in_samplerate(gfp, -1), -1);
        assert_eq!(lame_set_num_channels(gfp, 0), -1);
        assert_eq!(lame_set_num_channels(gfp, 5), -1);
        assert_eq!(lame_set_in_samplerate(gfp, 44100), 0);
        assert_eq!(lame_set_num_channels(gfp, 2), 0);
        assert_eq!(lame_set_brate(gfp, 128), 0);
        assert_eq!(lame_init_params(gfp), 0);

        let left = vec![0i16; 1152 * 2];
        let right = vec![0i16; 1152 * 2];
        // Negative sample count rejected.
        let mut tiny = vec![0u8; 8];
        assert_eq!(
            lame_encode_buffer(gfp, left.as_ptr(), right.as_ptr(), -5, tiny.as_mut_ptr(), 8),
            -1
        );
        // Zero sample count returns 0 without touching output.
        assert_eq!(
            lame_encode_buffer(gfp, ptr::null(), ptr::null(), 0, ptr::null_mut(), 0),
            0
        );
        // Output buffer too small returns -1.
        assert_eq!(
            lame_encode_buffer(
                gfp,
                left.as_ptr(),
                right.as_ptr(),
                1152 * 2,
                tiny.as_mut_ptr(),
                8
            ),
            -1
        );

        assert_eq!(lame_close(gfp), 0);
    }
}

#[test]
fn encoder_lifecycle_and_flush_idempotence() {
    unsafe {
        let gfp = lame_init();
        assert!(!gfp.is_null());
        assert_eq!(lame_set_in_samplerate(gfp, 48000), 0);
        assert_eq!(lame_set_num_channels(gfp, 1), 0);
        assert_eq!(lame_set_brate(gfp, 128), 0);
        assert_eq!(lame_set_quality(gfp, 2), 0);
        assert_eq!(lame_init_params(gfp), 0);
        assert_eq!(lame_get_version(gfp), 1);
        assert_eq!(lame_get_framesize(gfp), 1152);
        assert_eq!(lame_get_encoder_delay(gfp), 576);

        let n = 1152 * 6;
        let pcm: Vec<f32> = (0..n)
            .map(|i| 0.5 * (TAU * 440.0 * i as f32 / 48000.0).sin())
            .collect();
        let mut mp3 = vec![0u8; 32768];
        let written = lame_encode_buffer_ieee_float(
            gfp,
            pcm.as_ptr(),
            ptr::null(),
            n,
            mp3.as_mut_ptr(),
            mp3.len() as i32,
        );
        assert!(written > 0);
        assert_eq!(mp3[0], 0xFF);
        assert_eq!(mp3[1] & 0xFE, 0xFA);

        let flushed1 = lame_encode_flush(gfp, mp3.as_mut_ptr(), mp3.len() as i32);
        assert!(flushed1 > 0);
        // Subsequent flush calls must return 0 (required by FFmpeg's libmp3lame loop).
        let flushed2 = lame_encode_flush(gfp, mp3.as_mut_ptr(), mp3.len() as i32);
        assert_eq!(flushed2, 0);

        assert_eq!(lame_close(gfp), 0);
    }
}
