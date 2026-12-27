//! Differential parity and throughput harness comparing `lamers` (`libmp3lame.so.0`)
//! against the system `/lib/x86_64-linux-gnu/libmp3lame.so.0`, both decoded via FFmpeg.

use lamers_core::{Mp3Config, Mp3Encoder};
use std::f32::consts::TAU;
use std::io::Write;
use std::process::{Command, Stdio};
use std::time::Instant;

fn decode_mp3(mp3: &[u8]) -> Vec<f32> {
    let mut child = Command::new("ffmpeg")
        .args(["-v", "error", "-f", "mp3", "-i", "-", "-f", "f32le", "-"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn ffmpeg decoder");
    child.stdin.as_mut().unwrap().write_all(mp3).unwrap();
    let out = child.wait_with_output().unwrap();
    assert!(
        out.status.success(),
        "ffmpeg decode failed: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    out.stdout
        .chunks_exact(4)
        .map(|b| f32::from_le_bytes([b[0], b[1], b[2], b[3]]))
        .collect()
}

fn encode_with_ffmpeg(pcm_f32: &[f32], sample_rate: u32, channels: usize, bitrate_kbps: u32, preload: Option<&str>) -> (Vec<u8>, f64) {
    let mut cmd = Command::new("ffmpeg");
    cmd.args([
        "-v",
        "error",
        "-f",
        "f32le",
        "-ar",
        &sample_rate.to_string(),
        "-ac",
        &channels.to_string(),
        "-i",
        "-",
        "-c:a",
        "libmp3lame",
        "-b:a",
        &format!("{bitrate_kbps}k"),
        "-f",
        "mp3",
        "-",
    ]);
    if let Some(lib) = preload {
        cmd.env("LD_PRELOAD", lib);
    } else {
        cmd.env_remove("LD_LIBRARY_PATH");
        cmd.env("LD_PRELOAD", "/lib/x86_64-linux-gnu/libmp3lame.so.0");
    }
    cmd.stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());

    let mut raw = Vec::with_capacity(pcm_f32.len() * 4);
    for &s in pcm_f32 {
        raw.extend_from_slice(&s.to_le_bytes());
    }

    let t0 = Instant::now();
    let mut child = cmd.spawn().expect("spawn ffmpeg encoder");
    child.stdin.as_mut().unwrap().write_all(&raw).unwrap();
    let out = child.wait_with_output().unwrap();
    let elapsed = t0.elapsed().as_secs_f64();
    assert!(
        out.status.success(),
        "ffmpeg encode failed ({preload:?}): {}",
        String::from_utf8_lossy(&out.stderr)
    );
    (out.stdout, elapsed)
}

fn rms(samples: &[f32]) -> f32 {
    if samples.is_empty() {
        return 0.0;
    }
    (samples.iter().map(|s| s * s).sum::<f32>() / samples.len() as f32).sqrt()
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
    ((s1 * s1 + s2 * s2 - coeff as f64 * s1 * s2) as f32).max(0.0)
}

fn main() {
    let sample_rate = 44100u32;
    let duration_sec = 2.0f32;
    let n = (sample_rate as f32 * duration_sec) as usize;
    let freq = 1000.0f32;

    let mono: Vec<f32> = (0..n)
        .map(|i| 0.5 * (TAU * freq * i as f32 / sample_rate as f32).sin())
        .collect();

    // 1. Direct lamers-core throughput benchmark.
    let mut enc = Mp3Encoder::new(Mp3Config {
        sample_rate,
        channels: 1,
        bitrate_kbps: 128,
        ..Mp3Config::default()
    });
    let t0 = Instant::now();
    let mut core_mp3 = enc.encode_f32_planar(&mono, &[]);
    core_mp3.extend_from_slice(&enc.flush());
    let core_sec = t0.elapsed().as_secs_f64();
    let core_rt = duration_sec as f64 / core_sec;

    let core_dec = decode_mp3(&core_mp3);
    let mid_core = &core_dec[4096..core_dec.len() - 4096];
    let p_sig = goertzel_power(mid_core, sample_rate as f32, freq);
    let p_off = goertzel_power(mid_core, sample_rate as f32, 2300.0)
        + goertzel_power(mid_core, sample_rate as f32, 3700.0);
    let core_tonality_db = 10.0 * (p_sig / (p_off + 1e-12)).log10();

    // 2. Compare system libmp3lame.so.0 vs LD_PRELOAD lamers libmp3lame.so.0 via FFmpeg.
    let lamers_so = "/root/lamers/target/release/libmp3lame.so.0";
    let (sys_mp3, sys_sec) = encode_with_ffmpeg(&mono, sample_rate, 1, 128, None);
    let (lrs_mp3, lrs_sec) = encode_with_ffmpeg(&mono, sample_rate, 1, 128, Some(lamers_so));

    let sys_dec = decode_mp3(&sys_mp3);
    let lrs_dec = decode_mp3(&lrs_mp3);
    let mid_sys = &sys_dec[4096..sys_dec.len() - 4096];
    let mid_lrs = &lrs_dec[4096..lrs_dec.len() - 4096];

    let sys_tonality_db = 10.0
        * (goertzel_power(mid_sys, sample_rate as f32, freq)
            / (goertzel_power(mid_sys, sample_rate as f32, 2300.0)
                + goertzel_power(mid_sys, sample_rate as f32, 3700.0)
                + 1e-12))
            .log10();
    let lrs_tonality_db = 10.0
        * (goertzel_power(mid_lrs, sample_rate as f32, freq)
            / (goertzel_power(mid_lrs, sample_rate as f32, 2300.0)
                + goertzel_power(mid_lrs, sample_rate as f32, 3700.0)
                + 1e-12))
            .log10();

    println!("=== lamers vs system libmp3lame.so.0 (44.1 kHz mono 128 kbps, 2.0s 1kHz sine) ===");
    println!(
        "lamers-core direct:  bytes={} decoded={} rms={:.4} tonality={:.2} dB time={:.3}s ({:.1}x realtime)",
        core_mp3.len(),
        core_dec.len(),
        rms(mid_core),
        core_tonality_db,
        core_sec,
        core_rt
    );
    println!(
        "FFmpeg system lame:  bytes={} decoded={} rms={:.4} tonality={:.2} dB time={:.3}s",
        sys_mp3.len(),
        sys_dec.len(),
        rms(mid_sys),
        sys_tonality_db,
        sys_sec
    );
    println!(
        "FFmpeg LD_PRELOAD:   bytes={} decoded={} rms={:.4} tonality={:.2} dB time={:.3}s",
        lrs_mp3.len(),
        lrs_dec.len(),
        rms(mid_lrs),
        lrs_tonality_db,
        lrs_sec
    );

    assert!(core_tonality_db > 15.0, "core tonality too low");
    assert!(lrs_tonality_db > 15.0, "LD_PRELOAD tonality too low");
    assert!(rms(mid_lrs) > 0.05, "LD_PRELOAD rms too low");
    let dur_diff = (lrs_dec.len() as isize - sys_dec.len() as isize).unsigned_abs();
    println!("decoded sample count delta vs system lame: {dur_diff} samples");
}
