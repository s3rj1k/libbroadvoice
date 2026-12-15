//! Ported from the C library's src/floating/bv16/bv16cnst.h: the BV16 constants
//! (those the Rust code uses).

use crate::floating::common::typedef::Float;
use core::ffi::c_int;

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

/// Log-gain prediction error codebook size
pub const LGPECBSZ: usize = 16;
/// 1 / FRSZ
pub const INVFRSZ: Float = 1.0 / FRSZ as Float;
/// Minimum log-gain (packet loss concealment)
pub const MINLG: Float = 0.0;
/// Threshold of the minimum log-gain
pub const TMINLG: Float = 1.0;
/// Log-gain predictor order (packet loss concealment)
pub const GPO: usize = 8;
/// Lower bound of the level, and of the log-gain change, in the log-gain
/// change limit table
pub const LGLB: Float = -24.0;
pub const LGCLB: Float = -8.0;
/// Columns and rows of the log-gain change limit table
pub const NGB: usize = 18;
pub const NGCB: usize = 12;

/// Start of the current frame in the decoder's signal buffer
pub const XQOFF: usize = MAXPP1;
/// Decoder signal buffer length
pub const LXQ: usize = XQOFF + FRSZ;

// Long-term postfilter
/// Pitch search range around the decoded pitch
pub const DPPQNS: usize = 4;
/// Samples of interpolation from the previous postfilter
pub const NINT: usize = 20;
pub const ATHLD1: Float = 0.55;
pub const ATHLD2: Float = 0.80;
pub const SCLTPF: Float = 0.3;

/// LSP predictor order
pub const LSPPORDER: usize = 8;
/// LSP codebook sizes, first and second stage
pub const LSPECBSZ1: usize = 128;
pub const LSPECBSZ2: usize = 64;

/// Short-term noise feedback filter order
pub const NSTORDER: usize = 8;

// Coarse pitch search on the decimated signal
/// Decimated frame size
pub const FRSZD: usize = FRSZ / DECF;
/// Maximum decimated pitch period
pub const MAXPPD: usize = MAXPP / DECF;
/// Minimum decimated pitch period
pub const MINPPD: usize = MINPP / DECF;
/// Pitch analysis window size, and decimated
pub const PWSZ: usize = 120;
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
pub const CPP_QVALUE: u32 = 2;
pub const CPP_SCALE: c_int = 1 << CPP_QVALUE;
pub const MAX_NPEAKS: usize = 7;
/// Thresholds of the peaks at multiples, around the last pitch and at
/// sub-multiples
pub const MPTH4: Float = 0.3;
pub const DEVTH: Float = 0.25;
pub const TH1: Float = 0.73;
pub const TH2: Float = 0.4;
pub const LPTH1: Float = 0.79;
pub const LPTH2: Float = 0.43;
pub const MPDTH: Float = 0.065;
pub const SMDTH: Float = 0.095;
pub const SMDTH1: Float = 1.0 - SMDTH;
pub const SMDTH2: Float = 1.0 + SMDTH;
pub const MPR1: Float = 1.0 - MPDTH;
pub const MPR2: Float = 1.0 + MPDTH;

/// LPC analysis window size
pub const WINSZ: usize = 160;
/// High-pass filter order
pub const HPO: usize = 2;
/// Long-term noise feedback filter weight
pub const LTWFL: Float = 0.5;

// Packet loss concealment
pub const SCPLCGMIN: Float = 0.1;
pub const SCPLCGMAX: Float = 0.9;
pub const PEPLCGMIN: Float = 0.5;
pub const PEPLCGMAX: Float = 0.9;
pub const SCPLCG_B: Float = (SCPLCGMIN - SCPLCGMAX) / (PEPLCGMAX - PEPLCGMIN);
pub const SCPLCG_A: Float = SCPLCGMIN - SCPLCG_B * PEPLCGMAX;
/// Lost frames before attenuation, and frames of attenuation
pub const HOLDPLCG: i16 = 8;
pub const ATTNPLCG: i16 = 50;
pub const ATTNFACPLCG: Float = 1.0 / ATTNPLCG as Float;
