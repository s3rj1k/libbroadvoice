//! Ported from the C library's src/floating/bv16/bv16gaindec.c: gain decoding,
//! and the gain memory updates of packet loss concealment.

use super::bv16cnst::{GPO, INVFRSZ, LGPECBSZ, LGPORDER, MINLG, NFDM, TMINLG};
use super::bv16gainquan::lgclimit_index;
use super::bv16tables::{bv16_lgclimit, bv16_lgmean, bv16_lgp, bv16_lgpecb, bv16_lgpecb_nh};
use crate::ffi::slice_mut;
use crate::floating::common::typedef::Float;
use crate::math::{fabs, ln, powf};

/// A decoded gain
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Gain {
    /// The linear gain
    pub gain: Float,
    /// The log-gain
    pub lgq: Float,
    /// The log-gain for level estimation
    pub lg_el: Float,
}

/// Decode the gain of codebook index `gidx` with the log-gain predictor
/// memory `lgpm` (LGPORDER), limiting the change from the last two log-gains
/// `prevlg` (2) at the input level `level`; update `lgpm` and `prevlg`.
/// `nggalgc` counts the frames since the limit last applied (saturating
/// at NFDM + 1).
pub fn gaindec(
    gidx: usize,
    lgpm: &mut [Float],
    prevlg: &mut [Float],
    level: Float,
    nggalgc: &mut i16,
) -> Gain {
    // The estimated log-gain
    let mut elg = 0.0;
    for i in 0..LGPORDER {
        elg += bv16_lgp[i] * lgpm[i];
    }
    elg += bv16_lgmean;
    // The decoded log-gain
    let mut lgq = bv16_lgpecb[gidx] + elg;
    // Next higher gain: avoid thresholding when the encoder's quantization
    // made it just below the threshold
    if gidx < LGPECBSZ - 1 {
        let lgq_nh = bv16_lgpecb_nh[gidx] + elg;
        if lgq < 0.0 && fabs(lgq_nh) < fabs(lgq) {
            lgq = 0.0;
        }
    }
    // The maximum log-gain change allowed
    let limit = bv16_lgclimit[lgclimit_index(prevlg, level)];
    // Update the log-gain predictor memory; if the decoded log-gain exceeds
    // the limit, use the log-gain of the previous frame
    lgpm.copy_within(0..LGPORDER - 1, 1);
    let lgc = lgq - prevlg[0];
    let lg_el = if lgc > limit && gidx > 0 {
        lgq = prevlg[0];
        lgpm[0] = lgq - elg;
        *nggalgc = 0;
        limit + prevlg[0]
    } else {
        lgpm[0] = bv16_lgpecb[gidx];
        *nggalgc += 1;
        if *nggalgc > NFDM {
            *nggalgc = NFDM + 1;
        }
        lgq
    };
    prevlg[1] = prevlg[0];
    prevlg[0] = lgq;
    Gain {
        gain: powf(2.0, 0.5 * lgq),
        lgq,
        lg_el,
    }
}

/// Update the log-gain predictor memory `lgpm` (LGPORDER) for a lost frame
/// with the last log-gain `lgq_last`, and return it
pub fn gaindec_fe(lgq_last: Float, lgpm: &mut [Float]) -> Float {
    // The estimated log-gain
    let mut elg = 0.0;
    for i in 0..LGPORDER {
        elg += bv16_lgp[i] * lgpm[i];
    }
    lgpm.copy_within(0..LGPORDER - 1, 1);
    lgpm[0] = lgq_last - bv16_lgmean - elg;
    lgq_last
}

/// Update the log-gain quantizer memory `lgeqm` (GPO) and the last two
/// quantized log-gains `lgqm` (2) from the energy `e` of the excitation of
/// a concealed frame
pub fn gainplc(e: Float, lgeqm: &mut [Float], lgqm: &mut [Float]) {
    let pe = INVFRSZ * e;
    let lg = if pe - TMINLG > 0.0 {
        ln(pe) / ln(2.0)
    } else {
        MINLG
    };
    let mrlg = lg - bv16_lgmean;
    let mut elg = 0.0;
    for k in 0..GPO {
        elg += bv16_lgp[k] * lgeqm[k];
    }
    // The predicted log-gain error
    let lge = mrlg - elg;
    lgeqm.copy_within(0..GPO - 1, 1);
    lgeqm[0] = lge;
    lgqm[1] = lgqm[0];
    lgqm[0] = lg;
}

// ---- C ABI -----------------------------------------------------------------

/// The C library's `gaindec`.
///
/// # Safety
///
/// `lgpm` must be valid for LGPORDER elements, `prevlg` for 2, the others
/// for one; `gidx` a codebook index.
#[unsafe(export_name = "gaindec")]
pub unsafe extern "C" fn c_gaindec(
    lgq: *mut Float,
    gidx: i16,
    lgpm: *mut Float,
    prevlg: *mut Float,
    level: Float,
    nggalgc: *mut i16,
    lg_el: *mut Float,
) -> Float {
    unsafe {
        let g = gaindec(
            gidx as usize,
            slice_mut(lgpm, LGPORDER as i32),
            slice_mut(prevlg, 2),
            level,
            &mut *nggalgc,
        );
        *lgq = g.lgq;
        *lg_el = g.lg_el;
        g.gain
    }
}

/// The C library's `gaindec_fe`.
///
/// # Safety
///
/// `lgpm` must be valid for LGPORDER elements.
#[unsafe(export_name = "gaindec_fe")]
pub unsafe extern "C" fn c_gaindec_fe(lgq_last: Float, lgpm: *mut Float) -> Float {
    unsafe { gaindec_fe(lgq_last, slice_mut(lgpm, LGPORDER as i32)) }
}

/// The C library's `gainplc`.
///
/// # Safety
///
/// `lgeqm` must be valid for GPO elements, `lgqm` for 2.
#[unsafe(export_name = "gainplc")]
pub unsafe extern "C" fn c_gainplc(e: Float, lgeqm: *mut Float, lgqm: *mut Float) {
    unsafe {
        gainplc(e, slice_mut(lgeqm, GPO as i32), slice_mut(lgqm, 2));
    }
}

#[cfg(test)]
mod tests {
    use super::super::bv16gainquan::gainquan;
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
            let g = gaindec(idx, &mut lgpm_d, &mut prevlg_d, level, &mut count);
            let (gain_d, lgq) = (g.gain, g.lgq);
            // The encoder sums the estimated log-gain as lgmean + sum, the
            // decoder as sum + lgmean (as in C): they can differ by rounding
            let close = |a: Float, b: Float| (a - b).abs() <= 1e-12 * b.abs().max(1.0);
            assert!(close(gain_d, gain_e), "frame {k}: {gain_d} vs {gain_e}");
            assert!(close(lgq, prevlg_e[0]));
            assert!(prevlg_d.iter().zip(&prevlg_e).all(|(&d, &e)| close(d, e)));
            assert_eq!(lgpm_d, lgpm_e);
        }
    }

    #[test]
    fn plc_with_silence_uses_the_minimum() {
        let (mut lgeqm, mut lgqm) = ([0.0; GPO], [5.0, 6.0]);
        gainplc(0.0, &mut lgeqm, &mut lgqm);
        assert_eq!(lgqm, [MINLG, 5.0]);
        assert_eq!(lgeqm[0], MINLG - bv16_lgmean);
    }
}
