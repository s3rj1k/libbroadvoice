//! Ported from src/floating/bv32/bv32cnst.h: the BV32 constants (those the
//! rewritten modules use so far).

use crate::floating::common::typedef::Float;

/// Frame size
pub const FRSZ: usize = 80;
/// Maximum pitch period
pub const MAXPP: usize = 265;
/// Minimum pitch period
pub const MINPP: usize = 10;
/// Number of subframes
pub const NSF: usize = 2;
/// Subframe size
pub const SFRSZ: usize = 40;
pub const MAXPP1: usize = MAXPP + 1;
/// Excitation vector dimension
pub const VDIM: usize = 4;
/// Excitation codebook size
pub const CBSZ: usize = 32;
/// Pitch predictor codebook size
pub const PPCBSZ: usize = 32;
/// Excitation vectors per frame
pub const NVPSF: usize = FRSZ / VDIM;

// Level estimation
pub const ESTL_ALPHA: Float = 8191.0 / 8192.0;
pub const ESTL_BETA: Float = 1023.0 / 1024.0;
pub const ESTL_BETA1: Float = 1.0 - ESTL_BETA;
pub const ESTL_A: Float = 511.0 / 512.0;
pub const ESTL_A1: Float = 1.0 - ESTL_A;
pub const ESTL_TH: Float = 0.2;

/// Start of the current frame in the long-term synthesis memory
pub const LTMOFF: usize = MAXPP1;
/// Start of the current frame in the encoder's signal buffers
pub const XOFF: usize = MAXPP1;
/// Encoder buffer length
pub const LX: usize = XOFF + FRSZ;
