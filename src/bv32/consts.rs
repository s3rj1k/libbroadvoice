//! Ported from the C library's src/floating/bv32/bv32cnst.h: the BV32 constants
//! (those the Rust code uses).

use super::tables;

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
pub const ESTL_ALPHA: f64 = 8191.0 / 8192.0;
pub const ESTL_BETA: f64 = 1023.0 / 1024.0;
pub const ESTL_BETA1: f64 = 1.0 - ESTL_BETA;
pub const ESTL_A: f64 = 511.0 / 512.0;
pub const ESTL_A1: f64 = 1.0 - ESTL_A;
pub const ESTL_TH: f64 = 0.2;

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
pub const INVSFRSZ: f64 = 1.0 / SFRSZ as f64;
/// Minimum log-gain (packet loss concealment)
pub const MINLG: f64 = -2.0;
/// Threshold of the minimum log-gain
pub const TMINLG: f64 = 0.25;
/// Log-gain predictor order (packet loss concealment)
pub const GPO: usize = 16;
/// Minimum decoded log-gain
pub const MINE: f64 = -2.0;
/// Lower bound of the level, and of the log-gain change, in the log-gain
/// change limit table
pub const LGLB: f64 = -24.0;
pub const GCLB: f64 = -8.0;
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
pub const CPP_SCALE: i32 = 1 << CPP_QVALUE;
pub const MAX_NPEAKS: usize = 7;
/// Thresholds of the peaks at multiples, around the last pitch and at
/// sub-multiples
pub const MPTH4: f64 = 0.3;
pub const DEVTH: f64 = 0.25;
pub const TH1: f64 = 0.73;
pub const TH2: f64 = 0.4;
pub const LPTH1: f64 = 0.78;
pub const LPTH2: f64 = 0.43;
pub const MPDTH: f64 = 0.06;
pub const SMDTH: f64 = 0.095;
pub const SMDTH1: f64 = 1.0 - SMDTH;
pub const SMDTH2: f64 = 1.0 + SMDTH;
pub const MPR1: f64 = 1.0 - MPDTH;
pub const MPR2: f64 = 1.0 + MPDTH;
/// Decimation factor of the coarse pitch search
pub const DECF: usize = 8;

/// LPC analysis window size
pub const WINSZ: usize = 160;
/// High-pass filter order
pub const HPO: usize = 2;
/// Long-term noise feedback filter weight
pub const LTWFL: f64 = 0.5;
/// Threshold of the minimum excitation energy
pub const TMINE: f64 = SFRSZ as f64 * 0.25;
/// De-emphasis filter order, and its coefficients in concealment
pub const PFO: usize = 1;
pub const PEAPFC: f64 = 0.75;
pub const PEAZFC: f64 = 0.5;
/// Frames the gain change limiter holds before releasing for level
/// convergence
pub const LEVEL_CONVERGENCE_TIME: i16 = 100;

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
/// Subframes of a concealed frame
pub const FECNSF: usize = 2;

/// The BV32 constants and tables for the code shared with BV16
pub(crate) struct Bv32;

impl crate::common::codec::Codec for Bv32 {
    const FRSZ: usize = FRSZ;
    const MINPP: usize = MINPP;
    const MAXPP: usize = MAXPP;
    const XOFF: usize = XOFF;
    const LX: usize = LX;
    const PITCH_DEV: usize = 6;
    const PPCBSZ: usize = PPCBSZ;
    const PP9CB: &'static [f64] = &tables::PP9CB;
    const LGPORDER: usize = LGPORDER;
    const LGPECBSZ: usize = LGPECBSZ;
    const LGLB: f64 = LGLB;
    const LGCLB: f64 = GCLB;
    const NGB: usize = NGB;
    const NGCB: usize = NGCB;
    const LGCLIMIT: &'static [f64] = &tables::LGCLIMIT;
    const LGMEAN: f64 = tables::LGMEAN;
    const LGP: &'static [f64] = &tables::LGP;
    const LGPECB: &'static [f64] = &tables::LGPECB;
    const IDXORD: &'static [usize] = &tables::IDXORD;
}
