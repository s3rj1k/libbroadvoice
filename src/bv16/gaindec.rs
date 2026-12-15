//! Ported from the C library's src/floating/bv16/bv16gaindec.c: gain decoding,
//! and the gain memory updates of packet loss concealment.

use super::consts::Bv16;
use super::consts::{GPO, INVFRSZ, LGPECBSZ, LGPORDER, MINLG, NFDM, TMINLG};
use super::tables::{LGCLIMIT, LGMEAN, LGP, LGPECB, LGPECB_NH};
use crate::common::gainquan::lgclimit_index;
use crate::math::{fabs, ln, powf};

/// A decoded gain
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Gain {
    /// The linear gain
    pub gain: f64,
    /// The log-gain
    pub lgq: f64,
    /// The log-gain for level estimation
    pub lg_el: f64,
}

/// Decode the gain of codebook index `gidx` with the log-gain predictor
/// memory `lgpm` (LGPORDER), limiting the change from the last two log-gains
/// `prevlg` (2) at the input level `level`; update `lgpm` and `prevlg`.
/// `nggalgc` counts the frames since the limit last applied (saturating
/// at NFDM + 1).
pub fn gaindec(
    gidx: usize,
    lgpm: &mut [f64],
    prevlg: &mut [f64],
    level: f64,
    nggalgc: &mut i16,
) -> Gain {
    // The estimated log-gain
    let mut elg = 0.0;
    for i in 0..LGPORDER {
        elg += LGP[i] * lgpm[i];
    }
    elg += LGMEAN;
    // The decoded log-gain
    let mut lgq = LGPECB[gidx] + elg;
    // Next higher gain: avoid thresholding when the encoder's quantization
    // made it just below the threshold
    if gidx < LGPECBSZ - 1 {
        let lgq_nh = LGPECB_NH[gidx] + elg;
        if lgq < 0.0 && fabs(lgq_nh) < fabs(lgq) {
            lgq = 0.0;
        }
    }
    // The maximum log-gain change allowed
    let limit = LGCLIMIT[lgclimit_index::<Bv16>(prevlg, level)];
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
        lgpm[0] = LGPECB[gidx];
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

/// Update the log-gain quantizer memory `lgeqm` (GPO) and the last two
/// quantized log-gains `lgqm` (2) from the energy `e` of the excitation of
/// a concealed frame
pub fn gainplc(e: f64, lgeqm: &mut [f64], lgqm: &mut [f64]) {
    let pe = INVFRSZ * e;
    let lg = if pe - TMINLG > 0.0 {
        ln(pe) / ln(2.0)
    } else {
        MINLG
    };
    let mrlg = lg - LGMEAN;
    let mut elg = 0.0;
    for k in 0..GPO {
        elg += LGP[k] * lgeqm[k];
    }
    // The predicted log-gain error
    let lge = mrlg - elg;
    lgeqm.copy_within(0..GPO - 1, 1);
    lgeqm[0] = lge;
    lgqm[1] = lgqm[0];
    lgqm[0] = lg;
}

// ---- C ABI -----------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;
    use crate::common::gainquan::gainquan;

    #[test]
    fn decoder_follows_the_encoder() {
        let (mut lgpm_e, mut prevlg_e) = ([0.0; LGPORDER], [10.0; 2]);
        let (mut lgpm_d, mut prevlg_d) = ([0.0; LGPORDER], [10.0; 2]);
        let mut count = 0;
        let level = 12.0;
        for k in 0..60 {
            let lg = 12.0 + 6.0 * ((k * 7 % 11) as f64 / 11.0);
            let (idx, gain_e) = gainquan::<Bv16>(lg, &mut lgpm_e, &mut prevlg_e, level);
            let g = gaindec(idx, &mut lgpm_d, &mut prevlg_d, level, &mut count);
            let (gain_d, lgq) = (g.gain, g.lgq);
            // The encoder sums the estimated log-gain as lgmean + sum, the
            // decoder as sum + lgmean (as in C): they can differ by rounding
            let close = |a: f64, b: f64| (a - b).abs() <= 1e-12 * b.abs().max(1.0);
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
        assert_eq!(lgeqm[0], MINLG - LGMEAN);
    }

    // From the C library's tests/test_faults.c

    const MAX_LGPORDER: usize = 16;

    /// Previous gains far outside the limit table must be clamped to its
    /// edges: prevlg[0], prevlg[1], level
    const EXTREME_PREVLG: [[f64; 3]; 2] = [[200.0, -200.0, -200.0], [-200.0, 200.0, 200.0]];

    #[test]
    fn extreme_history() {
        for (j, &[p0, p1, level]) in EXTREME_PREVLG.iter().enumerate() {
            for gidx in 0..16 {
                let mut lgpm = [0.0; MAX_LGPORDER];
                let mut prevlg = [p0, p1];
                let mut nggalgc = 0;
                let g = gaindec(gidx, &mut lgpm, &mut prevlg, level, &mut nggalgc);
                assert!(
                    g.gain.is_finite() && g.gain >= 0.0,
                    "case {j} gidx {gidx}: gain {}",
                    g.gain
                );
                assert!((prevlg[1] - p0).abs() <= 1e-12, "history not shifted");
                assert!((prevlg[0] - g.lgq).abs() <= 1e-12, "history not updated");
            }
        }
    }
}
