# lamers Roadmap

Target FFmpeg node: `aenc-mp3` (`libavcodec/libmp3lame.c (libmp3lame.so.0)`).
Goal: C libmp3lame.so.0 and legacy global-state encoder buffers.

## Phases

- [x] **Phase 0:** Polyphase analysis filterbank & 36-point MDCT with window switching
- [x] **Phase 1:** Psychoacoustic masking model (GPSYCHO-style SMR & M/S stereo decision)
- [x] **Phase 2:** Bit reservoir interface, Huffman table coding, and CBR/VBR/ABR rate control
- [x] **Phase 3:** Locked libmp3lame.so.0 C ABI drop-in (191/191 symbols) + FFmpeg LD_PRELOAD parity
- [x] **Release v0.1.0:** Differential parity green, WASM studio demo built (`web/lamers_web.wasm`), CI workflow added.
