//! Power-law quantization, global_gain search, and Huffman encoding for MPEG-1 Layer III.

use crate::mdct::BlockType;
use crate::tables::{huff_c1b_code, HUFF_C1A_CODE, HUFF_C1A_LEN, HUFF_T1_CODE, HUFF_T1_LEN};

/// Bit writer for arbitrary MSB-first bit fields.
#[derive(Debug, Clone, Default)]
pub struct BitWriter {
    buf: Vec<u8>,
    acc: u64,
    bits_in_acc: u32,
    total_bits: usize,
}

impl BitWriter {
    /// Create a new empty bit writer.
    pub fn new() -> Self {
        Self::default()
    }

    /// Create a bit writer with pre-allocated byte capacity.
    pub fn with_capacity(bytes: usize) -> Self {
        Self {
            buf: Vec::with_capacity(bytes),
            acc: 0,
            bits_in_acc: 0,
            total_bits: 0,
        }
    }

    /// Write the lowest `count` bits of `value` (MSB first). `count` must be `<= 32`.
    #[inline]
    pub fn write_bits(&mut self, value: u32, count: u32) {
        if count == 0 {
            return;
        }
        let mask = if count >= 32 {
            u32::MAX
        } else {
            (1u32 << count) - 1
        };
        let v = (value & mask) as u64;
        self.acc = (self.acc << count) | v;
        self.bits_in_acc += count;
        self.total_bits += count as usize;

        while self.bits_in_acc >= 8 {
            self.bits_in_acc -= 8;
            let byte = (self.acc >> self.bits_in_acc) as u8;
            self.buf.push(byte);
            let keep = if self.bits_in_acc == 0 {
                0
            } else {
                (1u64 << self.bits_in_acc) - 1
            };
            self.acc &= keep;
        }
    }

    /// Total number of bits written so far.
    #[inline]
    pub fn bit_len(&self) -> usize {
        self.total_bits
    }

    /// Flush remaining bits (zero-padded to byte boundary) and return bytes.
    pub fn into_bytes(mut self) -> Vec<u8> {
        if self.bits_in_acc > 0 {
            let byte = (self.acc << (8 - self.bits_in_acc)) as u8;
            self.buf.push(byte);
            self.acc = 0;
            self.bits_in_acc = 0;
        }
        self.buf
    }

    /// Append individual bits from another bit slice `(bytes, total_bits)`.
    pub fn append_bits(&mut self, data: &[u8], total_bits: usize) {
        let full_bytes = total_bits / 8;
        let rem_bits = total_bits % 8;
        for &b in &data[..full_bytes] {
            self.write_bits(b as u32, 8);
        }
        if rem_bits > 0 {
            let last = data[full_bytes] >> (8 - rem_bits);
            self.write_bits(last as u32, rem_bits as u32);
        }
    }
}

/// Encoded metadata and payload bits for a single granule/channel.
#[derive(Debug, Clone)]
pub struct GranuleSideInfo {
    pub part2_3_length: u16,
    pub big_values: u16,
    pub global_gain: u8,
    pub scalefac_compress: u8,
    pub window_switching_flag: bool,
    pub block_type: BlockType,
    pub mixed_block_flag: bool,
    pub table_select: [u8; 3],
    pub subblock_gain: [u8; 3],
    pub region0_count: u8,
    pub region1_count: u8,
    pub preflag: bool,
    pub scalefac_scale: bool,
    pub count1table_select: u8,
}

impl Default for GranuleSideInfo {
    fn default() -> Self {
        Self {
            part2_3_length: 0,
            big_values: 0,
            global_gain: 210,
            scalefac_compress: 0,
            window_switching_flag: false,
            block_type: BlockType::Normal,
            mixed_block_flag: false,
            table_select: [0, 0, 0],
            subblock_gain: [0, 0, 0],
            region0_count: 0,
            region1_count: 0,
            preflag: false,
            scalefac_scale: false,
            count1table_select: 0,
        }
    }
}

/// Result of quantizing and Huffman-coding one granule/channel.
pub struct QuantizedGranule {
    pub side: GranuleSideInfo,
    pub data: Vec<u8>,
    pub bits: usize,
}

/// Quantize a single MDCT spectral line using the ISO/IEC 11172-3 power-law formula.
///
/// Inverse formula in decoder: `x_hat = sign(ix) * |ix|^(4/3) * 2^(0.25 * (global_gain - 210))`.
#[inline]
fn quantize_sample(x: f64, inv_step: f64, max_ix: i32) -> i32 {
    let ax = x.abs();
    if ax < 1e-18 {
        return 0;
    }
    let scaled = ax * inv_step;
    let q = (scaled.powf(0.75) + 0.4054).floor() as i32;
    let mag = q.clamp(0, max_ix);
    if x < 0.0 && mag > 0 {
        -mag
    } else {
        mag
    }
}

/// Encode quantized spectrum `ix[0..576]` (values in `-1..=1` for Table 1 + Count1)
/// into Huffman bits. Returns `(side_info, bytes, bit_count)`.
fn encode_huffman_t1_c1(
    ix: &[i32; 576],
    global_gain: u8,
    block_type: BlockType,
) -> QuantizedGranule {
    // Find last nonzero line (rounded up to a multiple of 4 for count1 quadruples).
    let mut last_nz = 0usize;
    for i in (0..576).rev() {
        if ix[i] != 0 {
            last_nz = i + 1;
            break;
        }
    }

    if last_nz == 0 {
        return QuantizedGranule {
            side: GranuleSideInfo {
                global_gain,
                block_type,
                window_switching_flag: block_type != BlockType::Normal,
                ..GranuleSideInfo::default()
            },
            data: Vec::new(),
            bits: 0,
        };
    }

    // Use count1 region for the entire active spectrum up to multiple of 4.
    let count1_end = last_nz.div_ceil(4) * 4;
    let count1_end = count1_end.min(576);

    // Try both Count1 Table A (table 32) and Table B (table 33), pick shorter.
    let mut bw_a = BitWriter::with_capacity(64);
    let mut bw_b = BitWriter::with_capacity(64);

    for chunk_start in (0..count1_end).step_by(4) {
        let v = ix[chunk_start];
        let w = ix[chunk_start + 1];
        let x = ix[chunk_start + 2];
        let y = ix[chunk_start + 3];

        let av = u8::from(v != 0);
        let aw = u8::from(w != 0);
        let ax = u8::from(x != 0);
        let ay = u8::from(y != 0);
        let idx = ((av << 3) | (aw << 2) | (ax << 1) | ay) as usize;

        bw_a.write_bits(HUFF_C1A_CODE[idx] as u32, HUFF_C1A_LEN[idx] as u32);
        let (code_b, len_b) = huff_c1b_code(idx as u8);
        bw_b.write_bits(code_b as u32, len_b as u32);

        for &val in &[v, w, x, y] {
            if val != 0 {
                let sign = u32::from(val < 0);
                bw_a.write_bits(sign, 1);
                bw_b.write_bits(sign, 1);
            }
        }
    }

    let mut bw_t1 = BitWriter::with_capacity(64);
    let big_pairs = last_nz.div_ceil(2);
    for p in 0..big_pairs {
        let x = ix[p * 2];
        let y = ix[p * 2 + 1];
        let ax = usize::from(x != 0);
        let ay = usize::from(y != 0);
        let idx = ax * 2 + ay;
        bw_t1.write_bits(HUFF_T1_CODE[idx] as u32, HUFF_T1_LEN[idx] as u32);
        if ax != 0 {
            bw_t1.write_bits(u32::from(x < 0), 1);
        }
        if ay != 0 {
            bw_t1.write_bits(u32::from(y < 0), 1);
        }
    }

    let bits_a = bw_a.bit_len();
    let bits_b = bw_b.bit_len();
    let bits_t1 = bw_t1.bit_len();

    let (chosen_data, chosen_bits, big_values, table0, c1_select) =
        if bits_t1 <= bits_a && bits_t1 <= bits_b {
            (bw_t1.into_bytes(), bits_t1, big_pairs as u16, 1u8, 0u8)
        } else if bits_a <= bits_b {
            (bw_a.into_bytes(), bits_a, 0u16, 0u8, 0u8)
        } else {
            (bw_b.into_bytes(), bits_b, 0u16, 0u8, 1u8)
        };

    // For normal blocks, keep region0_count + region1_count + 2 <= 22.
    let window_switching = block_type != BlockType::Normal;
    let (region0_count, region1_count) = if window_switching {
        if block_type == BlockType::Short {
            (8, 0)
        } else {
            (7, 0)
        }
    } else {
        (10, 6)
    };

    let side = GranuleSideInfo {
        part2_3_length: chosen_bits as u16,
        big_values,
        global_gain,
        scalefac_compress: 0,
        window_switching_flag: window_switching,
        block_type,
        mixed_block_flag: false,
        table_select: [table0, table0, table0],
        subblock_gain: [0, 0, 0],
        region0_count,
        region1_count,
        preflag: false,
        scalefac_scale: false,
        count1table_select: c1_select,
    };

    QuantizedGranule {
        side,
        data: chosen_data,
        bits: chosen_bits,
    }
}

/// Quantize and Huffman-encode one granule within `max_bits` budget.
///
/// Uses binary search over `global_gain` (0..=255) to maximize spectral fidelity
/// while staying strictly within `max_bits`.
pub fn quantize_granule(
    xr: &[f64; 576],
    block_type: BlockType,
    max_bits: usize,
    quality: u8,
) -> QuantizedGranule {
    if max_bits < 16 {
        return encode_huffman_t1_c1(&[0i32; 576], 210, block_type);
    }

    let max_xr = xr.iter().fold(0.0f64, |m, &v| m.max(v.abs()));
    if max_xr < 1e-12 {
        return encode_huffman_t1_c1(&[0i32; 576], 210, block_type);
    }

    // Clamp lower bound so the peak MDCT coefficient matches max_ix without under-scaling.
    // Inverse formula: x_hat = sign(ix) * |ix|^(4/3) * 2^(0.25 * (global_gain - 210)).
    // For max_ix = 1, peak matches at global_gain = 210 + 4 * log2(max_xr).
    let peak_gain = (210.0 + 4.0 * max_xr.log2()).ceil() as i32;
    let qual_floor = if quality >= 7 { 80 } else { 0 };
    let mut lo: i32 = peak_gain.max(qual_floor).clamp(0, 255);
    let mut hi: i32 = 255;
    let mut best: Option<QuantizedGranule> = None;

    // Binary search for lowest global_gain (highest fidelity) that fits in max_bits.
    let mut ix = [0i32; 576];
    while lo <= hi {
        let mid = (lo + hi) / 2;
        let inv_step = 2.0f64.powf(-0.25 * (mid - 210) as f64);
        for i in 0..576 {
            ix[i] = quantize_sample(xr[i], inv_step, 1);
        }
        let encoded = encode_huffman_t1_c1(&ix, mid as u8, block_type);
        if encoded.bits <= max_bits {
            best = Some(encoded);
            hi = mid - 1;
        } else {
            lo = mid + 1;
        }
    }

    best.unwrap_or_else(|| encode_huffman_t1_c1(&[0i32; 576], 255, block_type))
}
