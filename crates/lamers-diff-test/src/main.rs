//! Differential parity and throughput harness comparing `lamers` (`libmp3lame.so.0`)
//! against the system `/lib/x86_64-linux-gnu/libmp3lame.so.0`, both decoded via FFmpeg.

use lamers_core::{Mp3Config, Mp3Encoder};
use std::f32::consts::TAU;
use std::io::Write;
use std::path::Path;
use std::process::{Command, Stdio};
use std::time::Instant;

const LAMERS_SO: &str = "/root/lamers/target/release/libmp3lame.so.0";
const SYSTEM_SO: &str = "/lib/x86_64-linux-gnu/libmp3lame.so.0";

fn decode_audio_file(path: &str, target_sr: u32, target_ch: usize) -> Vec<f32> {
    let out = Command::new("ffmpeg")
        .args([
            "-v",
            "error",
            "-i",
            path,
            "-ar",
            &target_sr.to_string(),
            "-ac",
            &target_ch.to_string(),
            "-f",
            "f32le",
            "-",
        ])
        .output()
        .expect("spawn ffmpeg decode_audio_file");
    assert!(
        out.status.success(),
        "ffmpeg decode file failed ({path}): {}",
        String::from_utf8_lossy(&out.stderr)
    );
    out.stdout
        .chunks_exact(4)
        .map(|b| f32::from_le_bytes([b[0], b[1], b[2], b[3]]))
        .collect()
}

fn decode_mp3(mp3: &[u8]) -> Vec<f32> {
    let mut child = Command::new("ffmpeg")
        .args(["-v", "error", "-f", "mp3", "-i", "-", "-f", "f32le", "-"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn ffmpeg decoder");
    let mut stdin = child.stdin.take().expect("take stdin");
    let data = mp3.to_vec();
    let writer = std::thread::spawn(move || {
        let _ = stdin.write_all(&data);
    });
    let out = child.wait_with_output().unwrap();
    let _ = writer.join();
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

fn encode_with_ffmpeg(
    pcm_f32: &[f32],
    sample_rate: u32,
    channels: usize,
    bitrate_kbps: u32,
    preload: &str,
) -> (Vec<u8>, f64) {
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
    cmd.env_remove("LD_LIBRARY_PATH");
    cmd.env("LD_PRELOAD", preload);
    cmd.stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());

    let mut raw = Vec::with_capacity(pcm_f32.len() * 4);
    for &s in pcm_f32 {
        raw.extend_from_slice(&s.to_le_bytes());
    }

    let t0 = Instant::now();
    let mut child = cmd.spawn().expect("spawn ffmpeg encoder");
    let mut stdin = child.stdin.take().expect("take stdin");
    let writer = std::thread::spawn(move || {
        let _ = stdin.write_all(&raw);
    });
    let out = child.wait_with_output().unwrap();
    let _ = writer.join();
    let elapsed = t0.elapsed().as_secs_f64();
    assert!(
        out.status.success(),
        "ffmpeg encode failed ({preload}): {}",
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

fn deinterleave(pcm: &[f32], channels: usize) -> (Vec<f32>, Vec<f32>) {
    if channels == 1 {
        (pcm.to_vec(), Vec::new())
    } else {
        let frames = pcm.len() / 2;
        let mut l = Vec::with_capacity(frames);
        let mut r = Vec::with_capacity(frames);
        for i in 0..frames {
            l.push(pcm[i * 2]);
            r.push(pcm[i * 2 + 1]);
        }
        (l, r)
    }
}

fn run_corpus_case(label: &str, pcm: &[f32], sr: u32, ch: usize, br: u32) {
    let frames = pcm.len() / ch;
    let dur = frames as f64 / sr as f64;
    let (left, right) = deinterleave(pcm, ch);

    // Direct lamers-core throughput & decode check.
    let mut enc = Mp3Encoder::new(Mp3Config {
        sample_rate: sr,
        channels: ch,
        bitrate_kbps: br,
        ..Mp3Config::default()
    });
    let t0 = Instant::now();
    let mut core_mp3 = enc.encode_f32_planar(&left, &right);
    core_mp3.extend_from_slice(&enc.flush());
    let core_sec = t0.elapsed().as_secs_f64();
    let core_rt = dur / core_sec;
    let core_dec = decode_mp3(&core_mp3);

    // FFmpeg system vs LD_PRELOAD.
    let (sys_mp3, sys_sec) = encode_with_ffmpeg(pcm, sr, ch, br, SYSTEM_SO);
    let (lrs_mp3, lrs_sec) = encode_with_ffmpeg(pcm, sr, ch, br, LAMERS_SO);
    let sys_dec = decode_mp3(&sys_mp3);
    let lrs_dec = decode_mp3(&lrs_mp3);

    let trim = (4096 * ch).min(sys_dec.len() / 4).min(lrs_dec.len() / 4);
    let mid_sys = &sys_dec[trim..sys_dec.len() - trim];
    let mid_lrs = &lrs_dec[trim..lrs_dec.len() - trim];

    let sys_rms = rms(mid_sys);
    let lrs_rms = rms(mid_lrs);
    let rms_ratio = if sys_rms > 1e-6 {
        lrs_rms / sys_rms
    } else {
        1.0
    };
    let delta_samples = (lrs_dec.len() as isize - sys_dec.len() as isize) / ch as isize;
    let core_rms = rms(&core_dec[trim.min(core_dec.len() / 4)..core_dec.len() - trim.min(core_dec.len() / 4)]);

    println!(
        "{:<24} {:>5}Hz {}ch {:>3}k | core={:>5.1}x ({:.3}s) rms={:.4} | sys={:.3}s lrs={:.3}s | rms_ratio={:.3} d_samp={}",
        label, sr, ch, br, core_rt, core_sec, core_rms, sys_sec, lrs_sec, rms_ratio, delta_samples
    );
    assert!(core_rms > 0.005, "{label}: core decoded RMS too low: {core_rms}");
    assert!(lrs_rms > 0.005, "{label}: LD_PRELOAD decoded RMS too low: {lrs_rms}");
    assert_eq!(delta_samples, 0, "{label}: unexpected sample count delta");
}

fn main() {
    // 1. Synthetic 1 kHz sine baseline.
    let sample_rate = 44100u32;
    let duration_sec = 2.0f32;
    let n = (sample_rate as f32 * duration_sec) as usize;
    let freq = 1000.0f32;
    let mono: Vec<f32> = (0..n)
        .map(|i| 0.5 * (TAU * freq * i as f32 / sample_rate as f32).sin())
        .collect();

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

    let (sys_mp3, sys_sec) = encode_with_ffmpeg(&mono, sample_rate, 1, 128, SYSTEM_SO);
    let (lrs_mp3, lrs_sec) = encode_with_ffmpeg(&mono, sample_rate, 1, 128, LAMERS_SO);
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

    println!("=== Synthetic 1kHz Sine (44.1 kHz mono 128 kbps, 2.0s) ===");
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
    println!(
        "rms_ratio={:.3} decoded sample count delta={}",
        rms(mid_lrs) / rms(mid_sys),
        lrs_dec.len() as isize - sys_dec.len() as isize
    );

    assert!(core_tonality_db > 15.0, "core tonality too low");
    assert!(lrs_tonality_db > 15.0, "LD_PRELOAD tonality too low");

    // 2. Real audio corpus matrix.
    println!("\n=== Real Audio Corpus Matrix (core direct + FFmpeg LD_PRELOAD vs system libmp3lame) ===");
    let cases = [
        ("car-horn.wav", "/root/rubberbandrs/tests/data/car-horn.wav", 48000u32, 1usize, 96u32),
        ("car-horn.wav", "/root/rubberbandrs/tests/data/car-horn.wav", 48000, 1, 128),
        ("demo_mixed_44k.wav", "/root/rubberbandrs/tests/data/demo_mixed_44k.wav", 44100, 2, 128),
        ("demo_mixed_44k.wav", "/root/rubberbandrs/tests/data/demo_mixed_44k.wav", 44100, 2, 192),
        ("speech_44k_stereo.wav", "/root/rubberbandrs/tests/data/speech_44k_stereo.wav", 44100, 2, 128),
        ("speech_44k_stereo.wav", "/root/rubberbandrs/tests/data/speech_44k_stereo.wav", 44100, 2, 320),
        ("test.mp3", "/root/chromaprintrs/tests/data/test.mp3", 44100, 1, 128),
        ("test.mp3 (32k)", "/root/chromaprintrs/tests/data/test.mp3", 32000, 1, 96),
    ];

    for (label, path, sr, ch, br) in cases {
        if !Path::new(path).exists() {
            println!("{label}: skipped (file not found: {path})");
            continue;
        }
        let pcm = decode_audio_file(path, sr, ch);
        run_corpus_case(label, &pcm, sr, ch, br);
    }
}
