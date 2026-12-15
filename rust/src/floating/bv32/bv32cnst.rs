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

/// Log-gain predictor order
pub const LGPORDER: usize = 16;
/// Log-gain prediction error codebook size
pub const LGPECBSZ: usize = 32;
/// 1 / SFRSZ
pub const INVSFRSZ: Float = 1.0 / SFRSZ as Float;
/// Minimum log-gain (packet loss concealment)
pub const MINLG: Float = -2.0;
/// Threshold of the minimum log-gain
pub const TMINLG: Float = 0.25;
/// Log-gain predictor order (packet loss concealment)
pub const GPO: usize = 16;
/// Minimum decoded log-gain
pub const MINE: Float = -2.0;
/// Lower bound of the level, and of the log-gain change, in the log-gain
/// change limit table
pub const LGLB: Float = -24.0;
pub const GCLB: Float = -8.0;
/// Columns and rows of the log-gain change limit table
pub const NGB: usize = 18;
pub const NGCB: usize = 11;
/// Saturation of the count of frames held by the log-gain change limit
pub const NCLGLIM_TRAPPED: i16 = 50;

/// LSP predictor order
pub const LSPPORDER: usize = 8;
/// LSP codebook size, first stage
pub const LSPECBSZ1: usize = 128;
/// Second stage: dimension and size of the first split, then of the second
pub const SVD1: usize = 3;
pub const LSPECBSZ21: usize = 32;
pub const SVD2: usize = 5;
pub const LSPECBSZ22: usize = 32;
