# lamers

**Pure-Rust MP3 Encoder & Drop-In libmp3lame.so.0**

Pure-Rust MPEG-1/2 Layer III audio encoder targeting drop-in libmp3lame.so.0 C ABI compatibility for FFmpeg, podcasting, and transcoding pipelines.

- **FFmpeg Map Target:** `aenc-mp3` (`libavcodec/libmp3lame.c (libmp3lame.so.0)`)
- **Target SONAME:** `libmp3lame.so.0`
- **Design Doc:** [docs/designs/lamers_pure_rust_engine.md](docs/designs/lamers_pure_rust_engine.md)
- **Roadmap:** [docs/ROADMAP.md](docs/ROADMAP.md)
- **Locked ABI Symbols:** [docs/abi_symbols_lock.txt](docs/abi_symbols_lock.txt)
- **License:** Dual-licensed under MIT or Apache-2.0.

## Workspace Structure

- **`crates/lamers`**: Public facade crate (`#![forbid(unsafe_code)]`).
- **`crates/lamers-core`**: Pure-Rust core engine (`#![forbid(unsafe_code)]`).
- **`crates/lamers-capi`**: C ABI layer (`cdylib` + `rlib`, target SONAME `libmp3lame.so.0`). All `unsafe` code is isolated here with `catch_unwind` and null-pointer guards.
- **`crates/lamers-diff-test`**: Dev-only differential parity and benchmark harness.

## Quick Check

```bash
cargo test --workspace
```
