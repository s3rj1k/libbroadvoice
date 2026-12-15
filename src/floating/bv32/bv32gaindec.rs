//! Ported from the C library's src/floating/bv32/bv32gaindec.c: gain decoding,
//! and the gain memory updates of packet loss concealment.

use super::bv32cnst::{GPO, INVSFRSZ, LGPECBSZ, LGPORDER, MINE, MINLG, NCLGLIM_TRAPPED, TMINLG};
use super::bv32gainquan::lgclimit_index;
use super::bv32tables::{bv32_lgclimit, bv32_lgmean, bv32_lgp, bv32_lgpecb, bv32_lgpecb_nh};
use crate::ffi::slice_mut;
use crate::floating::common::typedef::Float;
use crate::math::{fabs, ln, powf};

/// Decode the gain of codebook index `gidx` with the log-gain predictor
/// memory `lgpm` (LGPORDER), limiting the change from the last two log-gains
/// `prevlg` (2) at the input level `level` unless `lctimer` is running;
/// update `lgpm` and `prevlg`. `nclglim` counts the consecutive frames held
/// by the limit (saturating at NCLGLIM_TRAPPED). Return the linear gain and
/// the log-gain.
pub fn gaindec(
    gidx: usize,
    lgpm: &mut [Float],
    prevlg: &mut [Float],
    level: Float,
    nclglim: &mut i16,
    lctimer: i16,
) -> (Float, Float) {
    // The estimated log-gain, with the mean restored
    let mut elg = bv32_lgmean;
    for i in 0..LGPORDER {
        elg += bv32_lgp[i] * lgpm[i];
    }
    // The decoded log-gain
    let mut lgq = bv32_lgpecb[gidx] + elg;
    // Next higher gain: avoid thresholding when the encoder's quantization
    // made it just below the threshold
    if gidx < LGPECBSZ - 1 {
        let lgq_nh = bv32_lgpecb_nh[gidx] + elg;
        if lgq < MINE && fabs(lgq_nh - MINE) < fabs(lgq - MINE) {
            lgq = MINE;
        }
    }
    // The maximum log-gain change allowed
    let limit = bv32_lgclimit[lgclimit_index(prevlg, level)];
    // Update the log-gain predictor memory; if the decoded log-gain exceeds
    // the limit, use the log-gain of the previous frame
    lgpm.copy_within(0..LGPORDER - 1, 1);
    let lgc = lgq - prevlg[0];
    if lgc > limit && gidx > 0 && lctimer == 0 {
        lgq = prevlg[0];
        lgpm[0] = lgq - elg;
        *nclglim += 1;
        if *nclglim > NCLGLIM_TRAPPED {
            *nclglim = NCLGLIM_TRAPPED;
        }
    } else {
        lgpm[0] = bv32_lgpecb[gidx];
        *nclglim = 0;
    }
    prevlg[1] = prevlg[0];
    prevlg[0] = lgq;
    (powf(2.0, 0.5 * lgq), lgq)
}

/// Update the log-gain quantizer memory `lgeqm` (GPO) and the last two
/// quantized log-gains `lgqm` (2) from the energy `e` of the excitation of
/// a concealed subframe
pub fn gainplc(e: Float, lgeqm: &mut [Float], lgqm: &mut [Float]) {
    let pe = INVSFRSZ * e;
    let lg = if pe - TMINLG > 0.0 {
        ln(pe) / ln(2.0)
    } else {
        MINLG
    };
    let mrlg = lg - bv32_lgmean;
    let mut elg = 0.0;
    for k in 0..GPO {
        elg += bv32_lgp[k] * lgeqm[k];
    }
    // The predicted log-gain error
    let lge = mrlg - elg;
    lgeqm.copy_within(0..GPO - 1, 1);
    lgeqm[0] = lge;
    lgqm[1] = lgqm[0];
    lgqm[0] = lg;
}

// ---- C ABI -----------------------------------------------------------------

/// The C library's `bv32_gaindec`.
///
/// # Safety
///
/// `lgpm` must be valid for LGPORDER elements, `prevlg` for 2, the others
/// for one; `gidx` a codebook index.
#[unsafe(export_name = "bv32_gaindec")]
pub unsafe extern "C" fn c_gaindec(
    lgq: *mut Float,
    gidx: i16,
    lgpm: *mut Float,
    prevlg: *mut Float,
    level: Float,
    nclglim: *mut i16,
    lctimer: i16,
) -> Float {
    unsafe {
        let (gain, l) = gaindec(
            gidx as usize,
            slice_mut(lgpm, LGPORDER as i32),
            slice_mut(prevlg, 2),
            level,
            &mut *nclglim,
            lctimer,
        );
        *lgq = l;
        gain
    }
}

/// The C library's `bv32_gainplc`.
///
/// # Safety
///
/// `lgeqm` must be valid for GPO elements, `lgqm` for 2.
#[unsafe(export_name = "bv32_gainplc")]
pub unsafe extern "C" fn c_gainplc(e: Float, lgeqm: *mut Float, lgqm: *mut Float) {
    unsafe {
        gainplc(e, slice_mut(lgeqm, GPO as i32), slice_mut(lgqm, 2));
    }
}

#[cfg(test)]
mod tests {
    use super::super::bv32gainquan::gainquan;
    use super::*;

    #[test]
    fn decoder_follows_the_encoder() {
        let (mut lgpm_e, mut prevlg_e) = ([0.0; LGPORDER], [10.0; 2]);
        let (mut lgpm_d, mut prevlg_d) = ([0.0; LGPORDER], [10.0; 2]);
        let mut count = 0;
        let level = 12.0;
        for k in 0..60 {
            let lg = 12.0 + 6.0 * ((k * 7 % 11) as Float / 11.0);
            let (idx, gain_e) = gainquan(lg, &mut lgpm_e, &mut prevlg_e, level);
            let (gain_d, lgq) = gaindec(idx, &mut lgpm_d, &mut prevlg_d, level, &mut count, 0);
            assert_eq!(gain_d, gain_e, "frame {k}");
            assert_eq!(lgq, prevlg_e[0]);
            assert_eq!((lgpm_d, prevlg_d), (lgpm_e, prevlg_e));
        }
    }

    #[test]
    fn plc_with_silence_uses_the_minimum() {
        let (mut lgeqm, mut lgqm) = ([0.0; GPO], [5.0, 6.0]);
        gainplc(0.0, &mut lgeqm, &mut lgqm);
        assert_eq!(lgqm, [MINLG, 5.0]);
        assert_eq!(lgeqm[0], MINLG - bv32_lgmean);
    }
}
