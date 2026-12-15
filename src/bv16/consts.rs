//! Ported from the C library's src/floating/bv16/bv16cnst.h: the BV16 constants
//! (those the Rust code uses).

use super::tables;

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
pub const ESTL_ALPHA: f64 = 4095.0 / 4096.0;
pub const ESTL_ALPHA1: f64 = 255.0 / 256.0;
pub const ESTL_BETA: f64 = 511.0 / 512.0;
pub const ESTL_BETA1: f64 = 1.0 - ESTL_BETA;
pub const ESTL_A: f64 = 255.0 / 256.0;
pub const ESTL_A1: f64 = 1.0 - ESTL_A;
pub const ESTL_TH: f64 = 0.2;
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
pub const INVFRSZ: f64 = 1.0 / FRSZ as f64;
/// Minimum log-gain (packet loss concealment)
pub const MINLG: f64 = 0.0;
/// Threshold of the minimum log-gain
pub const TMINLG: f64 = 1.0;
/// Log-gain predictor order (packet loss concealment)
pub const GPO: usize = 8;
/// Lower bound of the level, and of the log-gain change, in the log-gain
/// change limit table
pub const LGLB: f64 = -24.0;
pub const LGCLB: f64 = -8.0;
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
pub const ATHLD1: f64 = 0.55;
pub const ATHLD2: f64 = 0.80;
pub const SCLTPF: f64 = 0.3;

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
pub const CPP_SCALE: i32 = 1 << CPP_QVALUE;
pub const MAX_NPEAKS: usize = 7;
/// Thresholds of the peaks at multiples, around the last pitch and at
/// sub-multiples
pub const MPTH4: f64 = 0.3;
pub const DEVTH: f64 = 0.25;
pub const TH1: f64 = 0.73;
pub const TH2: f64 = 0.4;
pub const LPTH1: f64 = 0.79;
pub const LPTH2: f64 = 0.43;
pub const MPDTH: f64 = 0.065;
pub const SMDTH: f64 = 0.095;
pub const SMDTH1: f64 = 1.0 - SMDTH;
pub const SMDTH2: f64 = 1.0 + SMDTH;
pub const MPR1: f64 = 1.0 - MPDTH;
pub const MPR2: f64 = 1.0 + MPDTH;

/// LPC analysis window size
pub const WINSZ: usize = 160;
/// High-pass filter order
pub const HPO: usize = 2;
/// Long-term noise feedback filter weight
pub const LTWFL: f64 = 0.5;

// Packet loss concealment
pub const SCPLCGMIN: f64 = 0.1;
pub const SCPLCGMAX: f64 = 0.9;
pub const PEPLCGMIN: f64 = 0.5;
pub const PEPLCGMAX: f64 = 0.9;
pub const SCPLCG_B: f64 = (SCPLCGMIN - SCPLCGMAX) / (PEPLCGMAX - PEPLCGMIN);
pub const SCPLCG_A: f64 = SCPLCGMIN - SCPLCG_B * PEPLCGMAX;
/// Lost frames before attenuation, and frames of attenuation
pub const HOLDPLCG: i16 = 8;
pub const ATTNPLCG: i16 = 50;
pub const ATTNFACPLCG: f64 = 1.0 / ATTNPLCG as f64;

/// The BV16 constants and tables for the code shared with BV32
pub(crate) struct Bv16;

impl crate::common::codec::Codec for Bv16 {
    const FRSZ: usize = FRSZ;
    const MINPP: usize = MINPP;
    const MAXPP: usize = MAXPP;
    const XOFF: usize = XOFF;
    const LX: usize = LX;
    const PITCH_DEV: usize = DECF - 1;
    const PPCBSZ: usize = PPCBSZ;
    const PP9CB: &'static [f64] = &tables::PP9CB;
    const LGPORDER: usize = LGPORDER;
    const LGPECBSZ: usize = LGPECBSZ;
    const LGLB: f64 = LGLB;
    const LGCLB: f64 = LGCLB;
    const NGB: usize = NGB;
    const NGCB: usize = NGCB;
    const LGCLIMIT: &'static [f64] = &tables::LGCLIMIT;
    const LGMEAN: f64 = tables::LGMEAN;
    const LGP: &'static [f64] = &tables::LGP;
    const LGPECB: &'static [f64] = &tables::LGPECB;
    const IDXORD: &'static [usize] = &tables::IDXORD;
}
