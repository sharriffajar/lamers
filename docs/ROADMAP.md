# lamers Roadmap

Target FFmpeg node: `aenc-mp3` (`libavcodec/libmp3lame.c (libmp3lame.so.0)`).
Goal: C libmp3lame.so.0 and legacy global-state encoder buffers.

## Phases

- [ ] **Phase 0:** Polyphase analysis filterbank & 36-point MDCT with window switching
- [ ] **Phase 1:** Psychoacoustic masking model (GPSYCHO-style SMR & M/S stereo decision)
- [ ] **Phase 2:** Bit reservoir, Huffman table coding, and CBR/VBR/ABR rate control
- [ ] **Phase 3:** Locked libmp3lame.so.0 C ABI drop-in + FFmpeg LD_PRELOAD parity
- [ ] **Release v0.1.0:** Differential parity green, WASM studio demo built, showcase page published on `nvm.web.id/lamers/`.
