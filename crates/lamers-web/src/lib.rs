//! Minimal zero-dependency `wasm32-unknown-unknown` MP3 encoder exports.

use lamers_core::{Mp3Config, Mp3Encoder};
use std::alloc::{alloc, dealloc, Layout};
use std::cell::RefCell;
use std::slice;

thread_local! {
    static LAST_OUT: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
}

/// Allocate `size` bytes in WASM linear memory.
///
/// # Safety
/// Caller must eventually release the buffer using `lamers_dealloc` with the same `size`.
#[no_mangle]
pub unsafe extern "C" fn lamers_alloc(size: usize) -> *mut u8 {
    if size == 0 {
        return std::ptr::null_mut();
    }
    let layout = Layout::from_size_align_unchecked(size, 4);
    alloc(layout)
}

/// Free a buffer previously allocated by `lamers_alloc`.
///
/// # Safety
/// `ptr` must have been allocated by `lamers_alloc` with the same `size`.
#[no_mangle]
pub unsafe extern "C" fn lamers_dealloc(ptr: *mut u8, size: usize) {
    if !ptr.is_null() && size > 0 {
        let layout = Layout::from_size_align_unchecked(size, 4);
        dealloc(ptr, layout);
    }
}

/// Encode planar `f32` PCM samples into MP3 bytes stored in the internal output buffer.
///
/// Returns the output byte length. Fetch the pointer with `lamers_out_ptr()`.
///
/// # Safety
/// `left_ptr` (and `right_ptr` when `channels == 2`) must be valid for `frames` `f32` elements.
#[no_mangle]
pub unsafe extern "C" fn lamers_encode_f32(
    left_ptr: *const f32,
    right_ptr: *const f32,
    frames: usize,
    sample_rate: u32,
    channels: usize,
    bitrate_kbps: u32,
) -> usize {
    if left_ptr.is_null() || frames == 0 {
        return 0;
    }
    let ch = channels.clamp(1, 2);
    let left = slice::from_raw_parts(left_ptr, frames);
    let right = if ch == 2 && !right_ptr.is_null() {
        slice::from_raw_parts(right_ptr, frames)
    } else {
        &[]
    };

    let mut enc = Mp3Encoder::new(Mp3Config {
        sample_rate,
        channels: ch,
        bitrate_kbps,
        ..Mp3Config::default()
    });
    let mut out = enc.encode_f32_planar(left, right);
    out.extend_from_slice(&enc.flush());

    let len = out.len();
    LAST_OUT.with(|cell| {
        *cell.borrow_mut() = out;
    });
    len
}

/// Pointer to the most recently encoded MP3 output buffer.
#[no_mangle]
pub extern "C" fn lamers_out_ptr() -> *const u8 {
    LAST_OUT.with(|cell| cell.borrow().as_ptr())
}

/// Length of the most recently encoded MP3 output buffer.
#[no_mangle]
pub extern "C" fn lamers_out_len() -> usize {
    LAST_OUT.with(|cell| cell.borrow().len())
}
