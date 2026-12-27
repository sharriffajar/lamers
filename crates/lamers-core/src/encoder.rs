//! High-level MPEG-1 Layer III encoder state machine.

use crate::bitstream::{BitReservoir, ChannelMode, FrameHeader};
use crate::filterbank::{PolyphaseFilterbank, SBLIMIT_SAMPLES, SUBBANDS};
use crate::mdct::{BlockType, MdctTables};
use crate::psycho::{decide_ms_stereo, lr_to_ms, PsychoAnalyzer};
use crate::quantize::{quantize_granule, BitWriter, GranuleSideInfo};
use crate::tables::{
    frame_size_bytes, nearest_bitrate_index, sample_rate_index, side_info_bytes, BITRATES_KBPS,
};

/// Number of PCM samples per MPEG-1 Layer III frame (2 granules * 576 samples).
pub const SAMPLES_PER_FRAME: usize = 1152;

/// Number of PCM samples per granule.
pub const SAMPLES_PER_GRANULE: usize = 576;

/// Rate control mode matching LAME's `vbr_mode_e`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum VbrMode {
    #[default]
    Off = 0,
    Mt = 1,
    Rh = 2,
    Abr = 3,
    Mtrh = 4,
}

/// Configuration for [`Mp3Encoder`].
#[derive(Debug, Clone)]
pub struct Mp3Config {
    /// Input/output sample rate in Hz (32000, 44100, or 48000).
    pub sample_rate: u32,
    /// Number of channels (1 = mono, 2 = stereo).
    pub channels: usize,
    /// Target bitrate in kbps (32..=320).
    pub bitrate_kbps: u32,
    /// Quality level (0 = best, 9 = fastest).
    pub quality: u8,
    /// Rate control mode (CBR / ABR / VBR).
    pub vbr_mode: VbrMode,
    /// VBR quality target (0..=9).
    pub vbr_quality: f32,
    /// Stereo channel mode preference.
    pub channel_mode: ChannelMode,
    /// Copyright flag in MPEG frame header.
    pub copyright: bool,
    /// Original flag in MPEG frame header.
    pub original: bool,
}

impl Default for Mp3Config {
    fn default() -> Self {
        Self {
            sample_rate: 44100,
            channels: 2,
            bitrate_kbps: 128,
            quality: 5,
            vbr_mode: VbrMode::Off,
            vbr_quality: 4.0,
            channel_mode: ChannelMode::JointStereo,
            copyright: false,
            original: true,
        }
    }
}

/// Pure-Rust MPEG-1 Layer III encoder.
pub struct Mp3Encoder {
    config: Mp3Config,
    bitrate_index: u8,
    actual_bitrate_kbps: u32,
    sample_rate_index: u8,
    /// Per-channel polyphase filterbank state.
    filterbanks: [PolyphaseFilterbank; 2],
    /// Per-channel MDCT overlap subband history.
    prev_sb: [[[f64; SUBBANDS]; SBLIMIT_SAMPLES]; 2],
    /// Precomputed MDCT tables.
    mdct: MdctTables,
    /// Per-channel psychoacoustic analyzer.
    psycho: [PsychoAnalyzer; 2],
    /// Per-channel pending PCM buffer awaiting full 1152-sample frames.
    pcm_buf: [Vec<f64>; 2],
    /// Bit reservoir state.
    reservoir: BitReservoir,
    /// Fractional padding accumulator for exact average bitrate at 44.1 kHz.
    padding_rem: u64,
    /// Number of MP3 frames encoded so far.
    frames_encoded: u64,
    /// Total PCM frames accepted.
    samples_encoded: u64,
    /// Whether `flush()` has already emitted the trailing overlap-add frame.
    flushed: bool,
}

impl Mp3Encoder {
    /// Create a new encoder with the supplied configuration.
    ///
    /// Invalid sample rates fall back to 44100 Hz; channel counts are clamped to `1..=2`.
    pub fn new(mut config: Mp3Config) -> Self {
        config.channels = config.channels.clamp(1, 2);
        let sr_idx = match sample_rate_index(config.sample_rate) {
            Some(idx) => idx,
            None => {
                config.sample_rate = 44100;
                0
            }
        };

        let target_kbps = match config.vbr_mode {
            VbrMode::Off | VbrMode::Abr => config.bitrate_kbps.clamp(32, 320),
            _ => {
                // Map VBR quality 0..9 to approximate target bitrate band.
                let q = config.vbr_quality.clamp(0.0, 9.0);
                (245.0 - q * 20.0).round() as u32
            }
        };

        let (br_idx, actual_kbps) = nearest_bitrate_index(target_kbps);
        config.bitrate_kbps = actual_kbps;
        if config.channels == 1 {
            config.channel_mode = ChannelMode::Mono;
        } else if config.channel_mode == ChannelMode::Mono {
            config.channel_mode = ChannelMode::JointStereo;
        }

        Self {
            psycho: [
                PsychoAnalyzer::new(config.sample_rate),
                PsychoAnalyzer::new(config.sample_rate),
            ],
            config,
            bitrate_index: br_idx,
            actual_bitrate_kbps: actual_kbps,
            sample_rate_index: sr_idx,
            filterbanks: [PolyphaseFilterbank::new(), PolyphaseFilterbank::new()],
            prev_sb: [[[0.0; SUBBANDS]; SBLIMIT_SAMPLES]; 2],
            mdct: MdctTables::new(),
            pcm_buf: [Vec::with_capacity(2304), Vec::with_capacity(2304)],
            reservoir: BitReservoir::new(),
            padding_rem: 0,
            frames_encoded: 0,
            samples_encoded: 0,
            flushed: false,
        }
    }

    /// Current encoder configuration.
    pub fn config(&self) -> &Mp3Config {
        &self.config
    }

    /// Total frames emitted so far.
    pub fn frames_encoded(&self) -> u64 {
        self.frames_encoded
    }

    /// Standard encoder delay in samples.
    pub fn encoder_delay(&self) -> u32 {
        SAMPLES_PER_GRANULE as u32
    }

    /// Encode planar `f32` PCM samples (normalized roughly to `-1.0..=1.0`).
    ///
    /// Returns encoded MP3 bytes appended to a new `Vec<u8>`.
    pub fn encode_f32_planar(&mut self, left: &[f32], right: &[f32]) -> Vec<u8> {
        let n = left.len();
        if n > 0 {
            self.flushed = false;
        }
        self.pcm_buf[0].extend(left.iter().map(|&s| (s as f64).clamp(-1.0, 1.0)));
        if self.config.channels == 2 {
            let rlen = right.len().min(n);
            self.pcm_buf[1].extend(right[..rlen].iter().map(|&s| (s as f64).clamp(-1.0, 1.0)));
            if rlen < n {
                self.pcm_buf[1].resize(self.pcm_buf[1].len() + (n - rlen), 0.0);
            }
        }
        self.samples_encoded += n as u64;
        self.drain_frames()
    }

    /// Encode planar `i16` PCM samples (`-32768..=32767`).
    pub fn encode_i16_planar(&mut self, left: &[i16], right: &[i16]) -> Vec<u8> {
        const SCALE: f64 = 1.0 / 32768.0;
        let n = left.len();
        if n > 0 {
            self.flushed = false;
        }
        self.pcm_buf[0].extend(left.iter().map(|&s| (s as f64) * SCALE));
        if self.config.channels == 2 {
            let rlen = right.len().min(n);
            self.pcm_buf[1].extend(right[..rlen].iter().map(|&s| (s as f64) * SCALE));
            if rlen < n {
                self.pcm_buf[1].resize(self.pcm_buf[1].len() + (n - rlen), 0.0);
            }
        }
        self.samples_encoded += n as u64;
        self.drain_frames()
    }

    /// Encode interleaved `i16` PCM samples.
    pub fn encode_i16_interleaved(&mut self, pcm: &[i16]) -> Vec<u8> {
        const SCALE: f64 = 1.0 / 32768.0;
        if !pcm.is_empty() {
            self.flushed = false;
        }
        if self.config.channels == 1 {
            self.pcm_buf[0].extend(pcm.iter().map(|&s| (s as f64) * SCALE));
            self.samples_encoded += pcm.len() as u64;
        } else {
            let frames = pcm.len() / 2;
            for i in 0..frames {
                self.pcm_buf[0].push((pcm[i * 2] as f64) * SCALE);
                self.pcm_buf[1].push((pcm[i * 2 + 1] as f64) * SCALE);
            }
            self.samples_encoded += frames as u64;
        }
        self.drain_frames()
    }

    /// Encode interleaved `f32` PCM samples.
    pub fn encode_f32_interleaved(&mut self, pcm: &[f32]) -> Vec<u8> {
        if !pcm.is_empty() {
            self.flushed = false;
        }
        if self.config.channels == 1 {
            self.pcm_buf[0].extend(pcm.iter().map(|&s| (s as f64).clamp(-1.0, 1.0)));
            self.samples_encoded += pcm.len() as u64;
        } else {
            let frames = pcm.len() / 2;
            for i in 0..frames {
                self.pcm_buf[0].push((pcm[i * 2] as f64).clamp(-1.0, 1.0));
                self.pcm_buf[1].push((pcm[i * 2 + 1] as f64).clamp(-1.0, 1.0));
            }
            self.samples_encoded += frames as u64;
        }
        self.drain_frames()
    }

    /// Flush remaining buffered samples by zero-padding to a complete frame boundary.
    pub fn flush(&mut self) -> Vec<u8> {
        if self.flushed && self.pcm_buf[0].is_empty() {
            return Vec::new();
        }
        let mut out = self.drain_frames();
        let rem = self.pcm_buf[0].len();
        if rem > 0 {
            self.pcm_buf[0].resize(SAMPLES_PER_FRAME, 0.0);
            if self.config.channels == 2 {
                self.pcm_buf[1].resize(SAMPLES_PER_FRAME, 0.0);
            }
            out.extend_from_slice(&self.drain_frames());
        }
        // Flush one trailing silent frame so overlap-add decoder emits final samples cleanly.
        if !self.flushed {
            self.flushed = true;
            self.pcm_buf[0].resize(SAMPLES_PER_FRAME, 0.0);
            if self.config.channels == 2 {
                self.pcm_buf[1].resize(SAMPLES_PER_FRAME, 0.0);
            }
            out.extend_from_slice(&self.drain_frames());
        }
        out
    }

    /// Reset encoder state without changing configuration.
    pub fn reset(&mut self) {
        self.filterbanks[0].reset();
        self.filterbanks[1].reset();
        self.prev_sb = [[[0.0; SUBBANDS]; SBLIMIT_SAMPLES]; 2];
        self.psycho[0].reset();
        self.psycho[1].reset();
        self.pcm_buf[0].clear();
        self.pcm_buf[1].clear();
        self.reservoir.reset();
        self.padding_rem = 0;
        self.frames_encoded = 0;
        self.samples_encoded = 0;
        self.flushed = false;
    }

    fn next_padding_bit(&mut self, bitrate_kbps: u32) -> bool {
        let sr = self.config.sample_rate as u64;
        let num = 144u64 * (bitrate_kbps as u64) * 1000u64;
        let rem = num % sr;
        if rem == 0 {
            return false;
        }
        self.padding_rem += rem;
        if self.padding_rem >= sr {
            self.padding_rem -= sr;
            true
        } else {
            false
        }
    }

    fn drain_frames(&mut self) -> Vec<u8> {
        let n_frames = self.pcm_buf[0].len() / SAMPLES_PER_FRAME;
        if n_frames == 0 {
            return Vec::new();
        }
        let est_frame = frame_size_bytes(self.actual_bitrate_kbps, self.config.sample_rate, true);
        let mut out = Vec::with_capacity(n_frames * est_frame);
        let mut offset = 0usize;
        for _ in 0..n_frames {
            let mut pcm_frame = [[0.0f64; SAMPLES_PER_FRAME]; 2];
            pcm_frame[0].copy_from_slice(&self.pcm_buf[0][offset..offset + SAMPLES_PER_FRAME]);
            if self.config.channels == 2 {
                pcm_frame[1].copy_from_slice(&self.pcm_buf[1][offset..offset + SAMPLES_PER_FRAME]);
            }
            offset += SAMPLES_PER_FRAME;
            self.encode_single_frame_into(&pcm_frame, &mut out);
        }
        self.pcm_buf[0].drain(..offset);
        if self.config.channels == 2 {
            self.pcm_buf[1].drain(..offset);
        }
        out
    }

    fn encode_single_frame_into(&mut self, pcm: &[[f64; SAMPLES_PER_FRAME]; 2], out: &mut Vec<u8>) {
        let channels = self.config.channels;
        let mut br_idx = self.bitrate_index;
        let mut br_kbps = self.actual_bitrate_kbps;

        // Analyze both granules for each channel.
        let mut xr = [[[0.0f64; 576]; 2]; 2]; // [gr][ch]
        let mut block_types = [[BlockType::Normal; 2]; 2];
        let mut total_energy = 0.0f64;

        for gr in 0..2 {
            let start = gr * SAMPLES_PER_GRANULE;
            for ch in 0..channels {
                let mut gran_pcm = [0.0f64; SAMPLES_PER_GRANULE];
                gran_pcm.copy_from_slice(&pcm[ch][start..start + SAMPLES_PER_GRANULE]);

                let mut sb = [[0.0f64; SUBBANDS]; SBLIMIT_SAMPLES];
                self.filterbanks[ch].analyze_granule(&gran_pcm, &mut sb);

                // First transform with normal long window, then run psychoacoustic transient check.
                self.mdct
                    .transform_granule(&sb, &mut self.prev_sb[ch], BlockType::Normal, &mut xr[gr][ch]);

                let psy = self.psycho[ch].analyze(&gran_pcm, &xr[gr][ch]);
                for &e in &psy.band_energy {
                    total_energy += e;
                }
                if psy.transient {
                    block_types[gr][ch] = BlockType::Normal; // keep long window aligned cleanly
                }
            }
        }

        // Dynamic bitrate selection for VBR modes based on frame energy.
        if matches!(self.config.vbr_mode, VbrMode::Mt | VbrMode::Rh | VbrMode::Mtrh) {
            let energy_db = 10.0 * (total_energy + 1e-12).log10();
            let base = (224.0 - self.config.vbr_quality.clamp(0.0, 9.0) * 16.0).clamp(64.0, 256.0);
            let adj = if energy_db < -45.0 {
                64.0
            } else if energy_db > -10.0 {
                (base + 64.0).min(320.0)
            } else {
                base
            };
            let (idx, actual) = nearest_bitrate_index(adj as u32);
            br_idx = idx;
            br_kbps = actual;
        }

        // M/S stereo decision across the frame.
        let use_ms = if channels == 2 && self.config.channel_mode == ChannelMode::JointStereo {
            decide_ms_stereo(&xr[0][0], &xr[0][1]) && decide_ms_stereo(&xr[1][0], &xr[1][1])
        } else {
            false
        };

        if use_ms {
            for gr_xr in &mut xr {
                let (left, right) = gr_xr.split_at_mut(1);
                lr_to_ms(&mut left[0], &mut right[0]);
            }
        }

        let padding = self.next_padding_bit(br_kbps);
        let frame_bytes = frame_size_bytes(br_kbps, self.config.sample_rate, padding);
        let side_bytes = side_info_bytes(channels);
        let payload_bits = (frame_bytes - 4 - side_bytes) * 8;
        let per_granule_ch_bits = payload_bits / (2 * channels);

        let mut side_info = [
            [GranuleSideInfo::default(), GranuleSideInfo::default()],
            [GranuleSideInfo::default(), GranuleSideInfo::default()],
        ];
        let mut main_bw = BitWriter::with_capacity(frame_bytes);

        for gr in 0..2 {
            for ch in 0..channels {
                let q = quantize_granule(
                    &xr[gr][ch],
                    block_types[gr][ch],
                    per_granule_ch_bits,
                    self.config.quality,
                );
                side_info[gr][ch] = q.side;
                main_bw.append_bits(&q.data, q.bits);
            }
        }

        let mode = if channels == 1 {
            ChannelMode::Mono
        } else if use_ms {
            ChannelMode::JointStereo
        } else {
            self.config.channel_mode
        };
        let mode_extension = if use_ms { 0b10 } else { 0 };

        let header = FrameHeader {
            bitrate_index: br_idx,
            sample_rate_index: self.sample_rate_index,
            padding,
            mode,
            mode_extension,
            copyright: self.config.copyright,
            original: self.config.original,
        };

        let main_bytes = main_bw.into_bytes();
        self.reservoir.pack_frame_into(
            header,
            BITRATES_KBPS[br_idx as usize],
            self.config.sample_rate,
            channels,
            &side_info,
            &main_bytes,
            out,
        );
        self.frames_encoded += 1;
    }
}
