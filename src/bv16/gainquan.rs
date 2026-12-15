//! Ported from the C library's src/floating/bv16/bv16gainquan.c: gain
//! quantization.

use super::consts::{LGCLB, LGLB, LGPECBSZ, LGPORDER, NGB, NGCB};
use super::tables::{IDXORD, LGCLIMIT, LGMEAN, LGP, LGPECB};
use crate::math::{fabs, powf};

/// The index in the log-gain change limit table for the last two log-gains
/// `prevlg` and the input level `level`, both clamped to the table.
///
/// The C casts of values beyond the int range (undefined behaviour) gave
/// INT_MIN on x86 and saturated on arm64; here they saturate.
pub(crate) fn lgclimit_index(prevlg: &[f64], level: f64) -> usize {
    let i = (((prevlg[0] - level - LGLB) * 0.5) as i32).clamp(0, NGB as i32 - 1);
    let n = (((prevlg[0] - prevlg[1] - LGCLB) * 0.5) as i32).clamp(0, NGCB as i32 - 1);
    i as usize * NGCB + n as usize
}

/// Quantize the log-gain `lg` with the log-gain predictor memory `lgpm`
/// (LGPORDER), limiting the change from the last two quantized log-gains
/// `prevlg` (2) at the input level `level`; update `lgpm` and `prevlg`.
/// Return the codebook index and the quantized linear gain.
pub fn gainquan(lg: f64, lgpm: &mut [f64], prevlg: &mut [f64], level: f64) -> (usize, f64) {
    // The estimated log-gain
    let mut elg = LGMEAN;
    for i in 0..LGPORDER {
        elg += LGP[i] * lgpm[i];
    }
    // Scalar quantization of the prediction error, through the codebook in
    // ascending order
    let lgpe = lg - elg;
    let mut dmin = 1e30;
    let mut gidx = 0;
    for (i, &k) in IDXORD.iter().take(LGPECBSZ).enumerate() {
        let d = fabs(lgpe - LGPECB[k]);
        if d < dmin {
            dmin = d;
            gidx = i;
        }
    }
    let mut gainq = LGPECB[IDXORD[gidx]] + elg;
    // The quantized log-gain must not exceed the maximum change allowed
    let limit = prevlg[0] + LGCLIMIT[lgclimit_index(prevlg, level)];
    while gainq > limit && gidx > 0 {
        gidx -= 1;
        gainq = LGPECB[IDXORD[gidx]] + elg;
    }
    // The true codebook index
    let gidx = IDXORD[gidx];
    // Update the log-gain predictor memory
    prevlg[1] = prevlg[0];
    prevlg[0] = gainq;
    lgpm.copy_within(0..LGPORDER - 1, 1);
    lgpm[0] = LGPECB[gidx];
    // The linear gain
    (gidx, powf(2.0, 0.5 * gainq))
}
