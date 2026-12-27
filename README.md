# lamers

**Pure-Rust MP3 Encoder & Drop-In `libmp3lame.so.0`**

Pure-Rust MPEG-1 Layer III audio encoder targeting drop-in `libmp3lame.so.0` C ABI compatibility for FFmpeg, podcasting, and transcoding pipelines.

- **FFmpeg Map Target:** `aenc-mp3` (`libavcodec/libmp3lame.c (libmp3lame.so.0)`)
- **Target SONAME:** `libmp3lame.so.0`
- **Locked ABI Symbols:** 191 / 191 exact match against [docs/abi_symbols_lock.txt](docs/abi_symbols_lock.txt)
- **Design Doc:** [docs/designs/lamers_pure_rust_engine.md](docs/designs/lamers_pure_rust_engine.md)
- **Roadmap:** [docs/ROADMAP.md](docs/ROADMAP.md)
- **License:** Dual-licensed under MIT or Apache-2.0.

## Workspace Structure

- **`crates/lamers`**: Public safe Rust facade crate (`#![forbid(unsafe_code)]`).
- **`crates/lamers-core`**: Pure-Rust MPEG-1 Layer III engine (`#![forbid(unsafe_code)]`, zero external crates). Includes 32-subband polyphase analysis filterbank, 36-point long / 12-point short MDCT with anti-aliasing butterflies, lightweight psychoacoustic masking & M/S stereo decision, power-law quantizer, Huffman coder (Table 1 + Count1 A/B), and CBR/VBR/ABR framing.
- **`crates/lamers-capi`**: Quarantined C ABI layer (`cdylib` + `rlib`, SONAME `libmp3lame.so.0`). Exports all 191 locked `lame_*` symbols with `catch_unwind` and null-pointer guards.
- **`crates/lamers-diff-test`**: Differential parity and throughput benchmark harness comparing against system `/lib/x86_64-linux-gnu/libmp3lame.so.0` via FFmpeg.
- **`crates/lamers-web` & `web/`**: Zero-dependency `wasm32-unknown-unknown` MP3 encoder playground (`web/lamers_web.wasm`).

## Verification

```bash
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo build --release -p lamers-capi
ln -sf libmp3lame.so target/release/libmp3lame.so.0
cargo run --release -p lamers-diff-test
cargo build --release --target wasm32-unknown-unknown -p lamers-web
```

## Benchmarks & Real Corpus Parity

Measured with `cargo run --release -p lamers-diff-test` against system `/lib/x86_64-linux-gnu/libmp3lame.so.0` (both decoded via FFmpeg). Every case reports `d_samp = 0` (exact decoded sample count parity).

| Case | Rate / Ch / Bitrate | Before (`core` / `rms_ratio`) | After (`core` / `rms_ratio`) | Speedup | FFmpeg `sys` vs `LD_PRELOAD` |
| --- | --- | --- | --- | --- | --- |
| 1 kHz sine (2.0s) | 44.1 kHz / 1ch / 128k | 41.9x / 0.598 | 136.2x / 1.047 | 3.25x | 0.140s vs 0.132s |
| `car-horn.wav` | 48 kHz / 1ch / 96k | 39.2x / 0.547 | 127.4x / 0.996 | 3.25x | 0.210s vs 0.196s |
| `car-horn.wav` | 48 kHz / 1ch / 128k | 45.5x / 0.546 | 92.6x / 0.996 | 2.04x | 0.208s vs 0.180s |
| `demo_mixed_44k.wav` | 44.1 kHz / 2ch / 128k | 38.3x / 0.531 | 69.0x / 0.961 | 1.80x | 0.210s vs 0.195s |
| `demo_mixed_44k.wav` | 44.1 kHz / 2ch / 192k | 39.9x / 0.520 | 74.4x / 0.941 | 1.86x | 0.241s vs 0.205s |
| `speech_44k_stereo.wav` | 44.1 kHz / 2ch / 128k | 35.5x / 0.536 | 72.0x / 0.969 | 2.03x | 0.247s vs 0.206s |
| `speech_44k_stereo.wav` | 44.1 kHz / 2ch / 320k | 36.1x / 0.509 | 71.2x / 0.921 | 1.97x | 0.217s vs 0.189s |
| `test.mp3` | 44.1 kHz / 1ch / 128k | 53.0x / 0.469 | 129.6x / 0.845 | 2.45x | 0.271s vs 0.239s |
| `test.mp3` (32k) | 32 kHz / 1ch / 96k | 64.7x / 0.455 | 181.3x / 0.816 | 2.80x | 0.211s vs 0.210s |

Sine tonality: `76.96 dB` (`lamers`) vs `78.37 dB` (system `libmp3lame.so.0`). WASM bundle: `78 KB`.

## Live FFmpeg `LD_PRELOAD`

```bash
LD_PRELOAD=./target/release/libmp3lame.so.0 \
  ffmpeg -y -f lavfi -i "sine=frequency=440:duration=1:sample_rate=44100" \
  -c:a libmp3lame -b:a 128k output.mp3
```
