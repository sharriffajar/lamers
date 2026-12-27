//! MPEG-1 Layer III frame header, side info, and bit reservoir packer.

use crate::mdct::BlockType;
use crate::quantize::{BitWriter, GranuleSideInfo};
use crate::tables::{frame_size_bytes, side_info_bytes};

/// Channel stereo mode header values.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChannelMode {
    Stereo = 0,
    JointStereo = 1,
    DualChannel = 2,
    Mono = 3,
}

/// MPEG-1 Layer III frame header parameters.
#[derive(Debug, Clone, Copy)]
pub struct FrameHeader {
    pub bitrate_index: u8,
    pub sample_rate_index: u8,
    pub padding: bool,
    pub mode: ChannelMode,
    pub mode_extension: u8,
    pub copyright: bool,
    pub original: bool,
}

impl FrameHeader {
    /// Write the 32-bit MPEG-1 Layer III frame header into `bw`.
    pub fn write_to(&self, bw: &mut BitWriter) {
        bw.write_bits(0x7FF, 11); // syncword
        bw.write_bits(0b11, 2); // MPEG-1
        bw.write_bits(0b01, 2); // Layer III
        bw.write_bits(1, 1); // protection_bit = 1 (no CRC)
        bw.write_bits(self.bitrate_index as u32, 4);
        bw.write_bits(self.sample_rate_index as u32, 2);
        bw.write_bits(u32::from(self.padding), 1);
        bw.write_bits(0, 1); // private_bit
        bw.write_bits(self.mode as u32, 2);
        bw.write_bits(self.mode_extension as u32, 2);
        bw.write_bits(u32::from(self.copyright), 1);
        bw.write_bits(u32::from(self.original), 1);
        bw.write_bits(0, 2); // emphasis = none
    }
}

/// Write MPEG-1 Layer III side information (17 bytes mono, 32 bytes stereo).
pub fn write_side_info(
    bw: &mut BitWriter,
    channels: usize,
    main_data_begin: u16,
    granules: &[[GranuleSideInfo; 2]; 2], // [gr][ch]
) {
    bw.write_bits(main_data_begin.min(511) as u32, 9);
    if channels == 1 {
        bw.write_bits(0, 5); // private_bits (mono)
        bw.write_bits(0, 4); // scfsi (ch 0)
    } else {
        bw.write_bits(0, 3); // private_bits (stereo)
        bw.write_bits(0, 4); // scfsi (ch 0)
        bw.write_bits(0, 4); // scfsi (ch 1)
    }

    for gr_pair in granules {
        for side in gr_pair.iter().take(channels) {
            bw.write_bits(side.part2_3_length as u32, 12);
            bw.write_bits(side.big_values as u32, 9);
            bw.write_bits(side.global_gain as u32, 8);
            bw.write_bits(side.scalefac_compress as u32, 4);
            bw.write_bits(u32::from(side.window_switching_flag), 1);

            if side.window_switching_flag {
                bw.write_bits(side.block_type as u32, 2);
                bw.write_bits(u32::from(side.mixed_block_flag), 1);
                bw.write_bits(side.table_select[0] as u32, 5);
                bw.write_bits(side.table_select[1] as u32, 5);
                bw.write_bits(side.subblock_gain[0] as u32, 3);
                bw.write_bits(side.subblock_gain[1] as u32, 3);
                bw.write_bits(side.subblock_gain[2] as u32, 3);
            } else {
                bw.write_bits(side.table_select[0] as u32, 5);
                bw.write_bits(side.table_select[1] as u32, 5);
                bw.write_bits(side.table_select[2] as u32, 5);
                bw.write_bits(side.region0_count as u32, 4);
                bw.write_bits(side.region1_count as u32, 3);
            }

            bw.write_bits(u32::from(side.preflag), 1);
            bw.write_bits(u32::from(side.scalefac_scale), 1);
            bw.write_bits(side.count1table_select as u32, 1);
        }
    }

    let _ = BlockType::Normal;
}

/// Bit reservoir tracking carry-over bytes across MPEG-1 Layer III frames.
#[derive(Debug, Default)]
pub struct BitReservoir {
    /// Bytes waiting to be placed into upcoming frame slots (FIFO).
    pending: Vec<u8>,
}

impl BitReservoir {
    /// Create a new empty bit reservoir.
    pub fn new() -> Self {
        Self::default()
    }

    /// Current available backlog bytes (clamped to protocol max 511 for `main_data_begin`).
    pub fn available_bytes(&self) -> usize {
        self.pending.len().min(511)
    }

    /// Reset reservoir state.
    pub fn reset(&mut self) {
        self.pending.clear();
    }

    /// Pack a single complete MPEG-1 Layer III frame directly into `out`.
    ///
    /// Currently emits zero-backpointer self-contained frames (`main_data_begin = 0`)
    /// so every frame can be decoded independently and concatenated cleanly while
    /// reserving the API for cross-frame reservoir tracking.
    #[allow(clippy::too_many_arguments)]
    pub fn pack_frame_into(
        &mut self,
        header: FrameHeader,
        bitrate_kbps: u32,
        sample_rate: u32,
        channels: usize,
        granules: &[[GranuleSideInfo; 2]; 2],
        main_data_bytes: &[u8],
        out: &mut Vec<u8>,
    ) {
        let frame_bytes = frame_size_bytes(bitrate_kbps, sample_rate, header.padding);
        let side_bytes = side_info_bytes(channels);
        let payload_bytes = frame_bytes - 4 - side_bytes;

        let mut bw = BitWriter::with_capacity(4 + side_bytes);
        header.write_to(&mut bw);
        write_side_info(&mut bw, channels, 0, granules);
        let hdr_side = bw.into_bytes();
        debug_assert_eq!(hdr_side.len(), 4 + side_bytes);

        let start = out.len();
        out.extend_from_slice(&hdr_side);
        let copy_len = main_data_bytes.len().min(payload_bytes);
        out.extend_from_slice(&main_data_bytes[..copy_len]);
        if out.len() - start < frame_bytes {
            out.resize(start + frame_bytes, 0);
        }
    }

    /// Pack a single complete MPEG-1 Layer III frame into a new `Vec<u8>`.
    pub fn pack_frame(
        &mut self,
        header: FrameHeader,
        bitrate_kbps: u32,
        sample_rate: u32,
        channels: usize,
        granules: &[[GranuleSideInfo; 2]; 2],
        main_data_bytes: &[u8],
    ) -> Vec<u8> {
        let frame_bytes = frame_size_bytes(bitrate_kbps, sample_rate, header.padding);
        let mut frame = Vec::with_capacity(frame_bytes);
        self.pack_frame_into(
            header,
            bitrate_kbps,
            sample_rate,
            channels,
            granules,
            main_data_bytes,
            &mut frame,
        );
        frame
    }
}
