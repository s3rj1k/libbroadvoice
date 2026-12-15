//! Ported from the C library's src/floating/bv32/bv32gainquan.c: gain
//! quantization.

use super::bv32cnst::{GCLB, LGLB, LGPECBSZ, LGPORDER, NGB, NGCB};
use super::bv32tables::{bv32_idxord, bv32_lgclimit, bv32_lgmean, bv32_lgp, bv32_lgpecb};
use crate::ffi::slice_mut;
use crate::floating::common::typedef::Float;
use crate::math::{fabs, powf};
use core::ffi::c_int;

/// The index in the log-gain change limit table for the last two log-gains
/// `prevlg` and the input level `level`, both clamped to the table.
///
/// The C casts of values beyond the int range (undefined behaviour) gave
/// INT_MIN on x86 and saturated on arm64; here they saturate.
pub(crate) fn lgclimit_index(prevlg: &[Float], level: Float) -> usize {
    let i = (((prevlg[0] - level - LGLB) * 0.5) as c_int).clamp(0, NGB as c_int - 1);
    let n = (((prevlg[0] - prevlg[1] - GCLB) * 0.5) as c_int).clamp(0, NGCB as c_int - 1);
    i as usize * NGCB + n as usize
}

/// Quantize the log-gain `lg` with the log-gain predictor memory `lgpm`
/// (LGPORDER), limiting the change from the last two quantized log-gains
/// `prevlg` (2) at the input level `level`; update `lgpm` and `prevlg`.
/// Return the codebook index and the quantized linear gain.
pub fn gainquan(
    lg: Float,
    lgpm: &mut [Float],
    prevlg: &mut [Float],
    level: Float,
) -> (usize, Float) {
    // The estimated log-gain
    let mut elg = bv32_lgmean;
    for i in 0..LGPORDER {
        elg += bv32_lgp[i] * lgpm[i];
    }
    // Scalar quantization of the prediction error, through the codebook in
    // ascending order
    let lgpe = lg - elg;
    let mut dmin = 1e30;
    let mut gidx = 0;
    for (i, &k) in bv32_idxord.iter().take(LGPECBSZ).enumerate() {
        let d = fabs(lgpe - bv32_lgpecb[k as usize]);
        if d < dmin {
            dmin = d;
            gidx = i;
        }
    }
    let mut gainq = bv32_lgpecb[bv32_idxord[gidx] as usize] + elg;
    // The quantized log-gain must not exceed the maximum change allowed
    let limit = prevlg[0] + bv32_lgclimit[lgclimit_index(prevlg, level)];
    while gainq > limit && gidx > 0 {
        gidx -= 1;
        gainq = bv32_lgpecb[bv32_idxord[gidx] as usize] + elg;
    }
    // The true codebook index
    let gidx = bv32_idxord[gidx] as usize;
    // Update the log-gain predictor memory
    prevlg[1] = prevlg[0];
    prevlg[0] = gainq;
    lgpm.copy_within(0..LGPORDER - 1, 1);
    lgpm[0] = bv32_lgpecb[gidx];
    // The linear gain
    (gidx, powf(2.0, 0.5 * gainq))
}

// ---- C ABI -----------------------------------------------------------------

/// The C library's `bv32_gainquan`.
///
/// # Safety
///
/// `gainq` must be valid for one element, `lgpm` for LGPORDER and
/// `prevlg` for 2.
#[unsafe(export_name = "bv32_gainquan")]
pub unsafe extern "C" fn c_gainquan(
    gainq: *mut Float,
    lg: Float,
    lgpm: *mut Float,
    prevlg: *mut Float,
    level: Float,
) -> c_int {
    unsafe {
        let (gidx, g) = gainquan(
            lg,
            slice_mut(lgpm, LGPORDER as c_int),
            slice_mut(prevlg, 2),
            level,
        );
        *gainq = g;
        gidx as c_int
    }
}
