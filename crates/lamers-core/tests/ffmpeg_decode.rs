use lamers_core::{Mp3Config, Mp3Encoder, SAMPLES_PER_FRAME};
use std::f32::consts::TAU;
use std::io::Write;
use std::process::{Command, Stdio};

fn decode_with_ffmpeg(mp3: &[u8]) -> (Vec<f32>, String) {
    let mut child = Command::new("ffmpeg")
        .args(["-v", "error", "-f", "mp3", "-i", "-", "-f", "f32le", "-"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn ffmpeg");
    child.stdin.as_mut().unwrap().write_all(mp3).unwrap();
    let out = child.wait_with_output().unwrap();
    assert!(
        out.status.success(),
        "ffmpeg failed: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let samples: Vec<f32> = out
        .stdout
        .chunks_exact(4)
        .map(|b| f32::from_le_bytes([b[0], b[1], b[2], b[3]]))
        .collect();
    (samples, String::from_utf8_lossy(&out.stderr).into_owned())
}

fn goertzel_power(samples: &[f32], sample_rate: f32, freq_hz: f32) -> f32 {
    let w = TAU * freq_hz / sample_rate;
    let coeff = 2.0 * w.cos();
    let mut s1 = 0.0f64;
    let mut s2 = 0.0f64;
    for &x in samples {
        let s0 = x as f64 + coeff as f64 * s1 - s2;
        s2 = s1;
        s1 = s0;
    }
    let power = s1 * s1 + s2 * s2 - coeff as f64 * s1 * s2;
    (power as f32).max(0.0)
}

#[test]
fn ffmpeg_decodes_mono_sine_cleanly() {
    let sr = 44100u32;
    let freq = 1000.0f32;
    let frames = 25;
    let n = SAMPLES_PER_FRAME * frames;
    let left: Vec<f32> = (0..n)
        .map(|i| 0.5 * (TAU * freq * i as f32 / sr as f32).sin())
        .collect();

    let mut enc = Mp3Encoder::new(Mp3Config {
        sample_rate: sr,
        channels: 1,
        bitrate_kbps: 128,
        ..Mp3Config::default()
    });
    let mut mp3 = enc.encode_f32_planar(&left, &[]);
    mp3.extend_from_slice(&enc.flush());

    let (decoded, stderr) = decode_with_ffmpeg(&mp3);
    assert!(stderr.is_empty(), "ffmpeg stderr: {stderr}");

    let expected_samples = (frames + 1) * SAMPLES_PER_FRAME;
    assert_eq!(decoded.len(), expected_samples);

    let mid = &decoded[SAMPLES_PER_FRAME * 2..decoded.len() - SAMPLES_PER_FRAME * 2];
    let rms = (mid.iter().map(|s| s * s).sum::<f32>() / mid.len() as f32).sqrt();
    let p_target = goertzel_power(mid, sr as f32, freq);
    let p_off1 = goertzel_power(mid, sr as f32, 2300.0);
    let p_off2 = goertzel_power(mid, sr as f32, 3700.0);
    let ratio_db = 10.0 * (p_target / (p_off1 + p_off2 + 1e-12)).log10();
    eprintln!("mono 1kHz: rms={rms:.5}, target_vs_offband={ratio_db:.2} dB");

    assert!(rms > 0.05, "decoded RMS too low: {rms}");
    assert!(
        ratio_db > 15.0,
        "dominant 1 kHz tone not clear: {ratio_db:.2} dB"
    );
}

#[test]
fn ffmpeg_decodes_stereo_48k_and_32k() {
    for &(sr, br) in &[(48000u32, 192u32), (44100, 128), (32000, 128)] {
        let frames = 10;
        let n = SAMPLES_PER_FRAME * frames;
        let left: Vec<f32> = (0..n)
            .map(|i| 0.4 * (TAU * 440.0 * i as f32 / sr as f32).sin())
            .collect();
        let right: Vec<f32> = (0..n)
            .map(|i| 0.4 * (TAU * 880.0 * i as f32 / sr as f32).sin())
            .collect();

        let mut enc = Mp3Encoder::new(Mp3Config {
            sample_rate: sr,
            channels: 2,
            bitrate_kbps: br,
            ..Mp3Config::default()
        });
        let mut mp3 = enc.encode_f32_planar(&left, &right);
        mp3.extend_from_slice(&enc.flush());

        let (decoded, stderr) = decode_with_ffmpeg(&mp3);
        assert!(stderr.is_empty(), "ffmpeg stderr ({sr} Hz): {stderr}");
        assert_eq!(decoded.len(), (frames + 1) * SAMPLES_PER_FRAME * 2);
        let rms = (decoded.iter().map(|s| s * s).sum::<f32>() / decoded.len() as f32).sqrt();
        assert!(rms > 0.02, "stereo {sr} Hz decoded RMS too low: {rms}");
    }
}
