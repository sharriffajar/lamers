# Design: lamers

## 1. Objective

Pure-Rust MPEG-1/2 Layer III audio encoder targeting drop-in libmp3lame.so.0 C ABI compatibility for FFmpeg, podcasting, and transcoding pipelines.

Target surface: `libavcodec/libmp3lame.c (libmp3lame.so.0)` (FFmpeg map node `aenc-mp3`).

## 2. What It Eliminates

C libmp3lame.so.0 and legacy global-state encoder buffers.

## 3. Architecture

4-crate workspace matching NVM Lab drop-in conventions:

1. `lamers-core`: pure-Rust engine with `#![forbid(unsafe_code)]`.
2. `lamers`: idiomatic safe Rust facade crate.
3. `lamers-capi`: quarantined C ABI layer exporting locked `libmp3lame.so.0` symbols with `catch_unwind`.
4. `lamers-diff-test`: differential parity & throughput benchmark runner against system reference binaries/libraries.

## 4. Verification Criteria

- Unit tests green across all crates.
- Zero `unsafe` outside `lamers-capi`.
- Differential parity verified against system FFmpeg / C library.
- Clean `DT_NEEDED` without unnecessary C++ or OpenMP runtime libraries.
