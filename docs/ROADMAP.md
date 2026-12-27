# lamers Roadmap

Target FFmpeg node: `aenc-mp3` (`libavcodec/libmp3lame.c (libmp3lame.so.0)`).
Goal: C libmp3lame.so.0 and legacy global-state encoder buffers.

## Phases

- [x] **Phase 0:** Polyphase analysis filterbank & 36-point MDCT with window switching
- [x] **Phase 1:** Psychoacoustic masking model (GPSYCHO-style SMR & M/S stereo decision)
- [x] **Phase 2:** Bit reservoir interface, Huffman table coding, and CBR/VBR/ABR rate control
- [x] **Phase 3:** Locked libmp3lame.so.0 C ABI drop-in (191/191 symbols) + FFmpeg LD_PRELOAD parity
- [x] **Release v0.1.0:** Differential parity green, WASM studio demo built (`web/lamers_web.wasm`, 78 KB), CI workflow added.
- [x] **Phase 2 & 3 (Real Corpus + Opt Pass):** Verified 8 real-corpus cases across `car-horn.wav`, `demo_mixed_44k.wav`, `speech_44k_stereo.wav`, and `test.mp3` (32/44.1/48 kHz, mono/stereo, 96/128/192/320k) with 0 sample delta vs system `libmp3lame.so.0`. Pre-windowed MDCT basis, precomputed `|xr|^(3/4)` + allocation-free Huffman bit counting, single-drain batching, `pack_frame_into`, and analysis window gain calibration raised core throughput from 35.5-64.7x to 69.0-181.3x realtime (1.8-3.25x speedup) and RMS ratio from 0.455-0.598 to 0.816-1.047.
