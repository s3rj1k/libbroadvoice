//! What the code BV16 and BV32 share needs of each codec: its constants and
//! tables. The C library had a copy of that code per codec; here it is
//! generic over [`Codec`], implemented by `bv16::consts::Bv16` and
//! `bv32::consts::Bv32`, and compiled once per codec.

/// A codec's constants and tables for the shared code
pub(crate) trait Codec {
    /// Frame size
    const FRSZ: usize;
    /// Minimum pitch period
    const MINPP: usize;
    /// Maximum pitch period
    const MAXPP: usize;
    /// The offset of the frame in the pitch analysis signal
    const XOFF: usize;
    /// The length of the pitch analysis signal (memory and frame)
    const LX: usize;
    /// The search range of the pitch period refinement around the coarse
    /// pitch period
    const PITCH_DEV: usize;
    /// Pitch tap codebook size
    const PPCBSZ: usize;
    /// The pitch tap codebook: the 9 terms of the prediction gain per entry
    const PP9CB: &'static [f64];
    /// Log-gain predictor order
    const LGPORDER: usize;
    /// Log-gain prediction error codebook size
    const LGPECBSZ: usize;
    /// Log-gain lower bound for the change limit table
    const LGLB: f64;
    /// Log-gain change lower bound for the change limit table
    const LGCLB: f64;
    /// The change limit table's dimensions: log-gains, log-gain changes
    const NGB: usize;
    const NGCB: usize;
    /// The log-gain change limit table (NGB x NGCB)
    const LGCLIMIT: &'static [f64];
    /// The log-gain mean
    const LGMEAN: f64;
    /// The log-gain predictor coefficients (LGPORDER)
    const LGP: &'static [f64];
    /// The log-gain prediction error codebook (LGPECBSZ)
    const LGPECB: &'static [f64];
    /// The codebook's indices in ascending order of its entries
    const IDXORD: &'static [usize];
}
