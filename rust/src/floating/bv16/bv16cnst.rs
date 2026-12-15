//! Ported from src/floating/bv16/bv16cnst.h: the BV16 constants (those the
//! rewritten modules use so far).

use crate::floating::common::typedef::Float;

/// Frame size
pub const FRSZ: usize = 40;
/// Maximum pitch period
pub const MAXPP: usize = 137;
/// Minimum pitch period
pub const MINPP: usize = 10;
pub const MAXPP1: usize = MAXPP + 1;
/// Excitation vector dimension
pub const VDIM: usize = 4;
/// Excitation codebook size
pub const CBSZ: usize = 16;
/// Pitch predictor codebook size
pub const PPCBSZ: usize = 32;
/// Log-gain predictor order
pub const LGPORDER: usize = 8;

// Level estimation
pub const ESTL_ALPHA: Float = 4095.0 / 4096.0;
pub const ESTL_ALPHA1: Float = 255.0 / 256.0;
pub const ESTL_BETA: Float = 511.0 / 512.0;
pub const ESTL_BETA1: Float = 1.0 - ESTL_BETA;
pub const ESTL_A: Float = 255.0 / 256.0;
pub const ESTL_A1: Float = 1.0 - ESTL_A;
pub const ESTL_TH: Float = 0.2;
/// Frames of fast decay of the minimum level
pub const NFDM: i16 = 100;

/// Start of the current frame in the encoder's signal buffers
pub const XOFF: usize = MAXPP1;
/// Encoder buffer length
pub const LX: usize = XOFF + FRSZ;
/// Start of the current frame in the long-term synthesis memory
pub const LTMOFF: usize = MAXPP1;

/// Decimation factor of the coarse pitch search
pub const DECF: usize = 4;
