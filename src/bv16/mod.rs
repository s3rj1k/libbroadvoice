//! BroadVoice16: 16 kbit/s coding of narrowband speech sampled at 8 kHz.
//!
//! A frame is [`FRAME_LEN`] 16-bit samples (5 ms), coded into
//! [`FRAME_BYTES`] bytes. The encoder and decoder keep state from frame to
//! frame, so a stream must go through the same [`Encoder`] or [`Decoder`]
//! in order; a lost packet is replaced with [`Decoder::conceal_frame`].
//!
//! ```
//! use broadvoice::bv16::{Decoder, Encoder, FRAME_LEN};
//!
//! let mut encoder = Encoder::new();
//! let mut decoder = Decoder::new();
//! let samples = [0i16; FRAME_LEN];
//! let packet = encoder.encode_frame(&samples);
//! let decoded = decoder.decode_frame(&packet);
//! let concealed = decoder.conceal_frame();
//! # let _ = (decoded, concealed);
//! ```

use crate::bv16::consts::FRSZ;
use crate::bv16::decoder::Bv16DecodeState;
use crate::bv16::encoder::Bv16EncodeState;
use alloc::boxed::Box;

// The codec, module by module of the C library's src/floating/bv16/
pub(crate) mod bitpack;
pub(crate) mod coarse_pitch;
pub(crate) mod consts;
pub(crate) mod decoder;
pub(crate) mod encoder;
pub(crate) mod excdec;
pub(crate) mod excquan;
pub(crate) mod fine_pitch;
pub(crate) mod gaindec;
pub(crate) mod gainquan;
pub(crate) mod levelest;
pub(crate) mod lspdec;
pub(crate) mod lspquan;
pub(crate) mod plc;
pub(crate) mod postfilter;
pub(crate) mod ptdec;
pub(crate) mod ptquan;
#[rustfmt::skip] // the C rows and columns
pub(crate) mod tables;

/// The sample rate in Hz
pub const SAMPLE_RATE: u32 = 8000;
/// Samples in a frame
pub const FRAME_LEN: usize = FRSZ;
/// Bytes in a coded frame
pub const FRAME_BYTES: usize = bitpack::FRAME_BYTES;

/// A BroadVoice16 encoder
#[derive(Clone, Debug)]
pub struct Encoder {
    state: Box<Bv16EncodeState>,
}

impl Default for Encoder {
    fn default() -> Self {
        Self::new()
    }
}

impl Encoder {
    /// A new encoder, at the start of a stream
    pub fn new() -> Self {
        Encoder {
            state: Box::new(Bv16EncodeState::new()),
        }
    }

    /// Start a new stream
    pub fn reset(&mut self) {
        *self.state = Bv16EncodeState::new();
    }

    /// Encode one frame
    pub fn encode_frame(&mut self, samples: &[i16; FRAME_LEN]) -> [u8; FRAME_BYTES] {
        let mut packet = [0; FRAME_BYTES];
        self.state.encode(&mut packet, samples);
        packet
    }

    /// Encode the whole frames of `samples` into `packets`, as many as both
    /// hold; return the number of bytes written. A trailing partial frame
    /// is not encoded.
    pub fn encode(&mut self, samples: &[i16], packets: &mut [u8]) -> usize {
        self.state.encode(packets, samples)
    }
}

/// A BroadVoice16 decoder
#[derive(Clone, Debug)]
pub struct Decoder {
    state: Box<Bv16DecodeState>,
}

impl Default for Decoder {
    fn default() -> Self {
        Self::new()
    }
}

impl Decoder {
    /// A new decoder, at the start of a stream
    pub fn new() -> Self {
        Decoder {
            state: Box::new(Bv16DecodeState::new()),
        }
    }

    /// Start a new stream
    pub fn reset(&mut self) {
        *self.state = Bv16DecodeState::new();
    }

    /// Decode one frame
    pub fn decode_frame(&mut self, packet: &[u8; FRAME_BYTES]) -> [i16; FRAME_LEN] {
        let mut samples = [0; FRAME_LEN];
        self.state.decode(&mut samples, packet);
        samples
    }

    /// Decode the whole frames of `packets` into `samples`, as many as both
    /// hold; return the number of samples written. A trailing partial
    /// packet is not decoded.
    pub fn decode(&mut self, packets: &[u8], samples: &mut [i16]) -> usize {
        self.state.decode(samples, packets)
    }

    /// A frame in place of a lost packet, extrapolated from the frames
    /// before it and fading out over long losses
    pub fn conceal_frame(&mut self) -> [i16; FRAME_LEN] {
        let mut samples = [0; FRAME_LEN];
        self.state.fillin(&mut samples);
        samples
    }
}
