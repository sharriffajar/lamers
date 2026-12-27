//! Public safe Rust facade for `lamers`.

#![forbid(unsafe_code)]

pub use lamers_core::{
    ChannelMode, Mp3Config, Mp3Encoder, VbrMode, MAP_ID, SAMPLES_PER_FRAME, SAMPLES_PER_GRANULE,
    VERSION,
};
