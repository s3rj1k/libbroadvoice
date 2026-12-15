//! Ported from src/floating/bv32/bv32cnst.h: the BV32 constants (those the
//! rewritten modules use so far).

use crate::floating::common::typedef::Float;
use core::ffi::c_int;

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

/// Excitation vectors per subframe
pub const NVPSSF: usize = SFRSZ / VDIM;

// Coarse pitch search on the decimated signal
/// Decimated frame size
pub const FRSZD: usize = FRSZ / DECF;
/// Maximum decimated pitch period
pub const MAXPPD: usize = MAXPP / DECF;
/// Minimum decimated pitch period
pub const MINPPD: usize = MINPP / DECF;
/// Pitch analysis window size, and decimated
pub const PWSZ: usize = 240;
pub const PWSZD: usize = PWSZ / DECF;
/// Decimation filter order
pub const DFO: usize = 4;
pub const MAXPPD1: usize = MAXPPD + 1;
/// Decimated signal buffer length, and start of the frame in it
pub const LXD: usize = MAXPPD1 + PWSZD;
pub const XDOFF: usize = LXD - FRSZD;
pub const HMAXPPD: usize = MAXPPD / 2;
pub const M1: usize = MINPPD - 1;
pub const M2: usize = MAXPPD1;
pub const HDECF: usize = DECF / 2;
/// 1 / DECF, in single precision as in C
pub const INVDECF: f32 = 1.0 / DECF as f32;
/// Coarse pitch period scale
pub const CPP_QVALUE: u32 = 3;
pub const CPP_SCALE: c_int = 1 << CPP_QVALUE;
pub const MAX_NPEAKS: usize = 7;
/// Thresholds of the peaks at multiples, around the last pitch and at
/// sub-multiples
pub const MPTH4: Float = 0.3;
pub const DEVTH: Float = 0.25;
pub const TH1: Float = 0.73;
pub const TH2: Float = 0.4;
pub const LPTH1: Float = 0.78;
pub const LPTH2: Float = 0.43;
pub const MPDTH: Float = 0.06;
pub const SMDTH: Float = 0.095;
pub const SMDTH1: Float = 1.0 - SMDTH;
pub const SMDTH2: Float = 1.0 + SMDTH;
pub const MPR1: Float = 1.0 - MPDTH;
pub const MPR2: Float = 1.0 + MPDTH;
/// Decimation factor of the coarse pitch search
pub const DECF: usize = 8;
