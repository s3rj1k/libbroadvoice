//! Ported from the C library's src/floating/bv32/bv32gaindec.c: gain decoding,
//! and the gain memory updates of packet loss concealment.

use super::consts::Bv32;
use super::consts::{GPO, INVSFRSZ, LGPECBSZ, LGPORDER, MINE, MINLG, NCLGLIM_TRAPPED, TMINLG};
use super::tables::{LGCLIMIT, LGMEAN, LGP, LGPECB, LGPECB_NH};
use crate::common::gainquan::lgclimit_index;
use crate::math::{fabs, ln, powf};

/// Decode the gain of codebook index `gidx` with the log-gain predictor
/// memory `lgpm` (LGPORDER), limiting the change from the last two log-gains
/// `prevlg` (2) at the input level `level` unless `lctimer` is running;
/// update `lgpm` and `prevlg`. `nclglim` counts the consecutive frames held
/// by the limit (saturating at NCLGLIM_TRAPPED). Return the linear gain and
/// the log-gain.
pub fn gaindec(
    gidx: usize,
    lgpm: &mut [f64],
    prevlg: &mut [f64],
    level: f64,
    nclglim: &mut i16,
    lctimer: i16,
) -> (f64, f64) {
    // The estimated log-gain, with the mean restored
    let mut elg = LGMEAN;
    for i in 0..LGPORDER {
        elg += LGP[i] * lgpm[i];
    }
    // The decoded log-gain
    let mut lgq = LGPECB[gidx] + elg;
    // Next higher gain: avoid thresholding when the encoder's quantization
    // made it just below the threshold
    if gidx < LGPECBSZ - 1 {
        let lgq_nh = LGPECB_NH[gidx] + elg;
        if lgq < MINE && fabs(lgq_nh - MINE) < fabs(lgq - MINE) {
            lgq = MINE;
        }
    }
    // The maximum log-gain change allowed
    let limit = LGCLIMIT[lgclimit_index::<Bv32>(prevlg, level)];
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
        lgpm[0] = LGPECB[gidx];
        *nclglim = 0;
    }
    prevlg[1] = prevlg[0];
    prevlg[0] = lgq;
    (powf(2.0, 0.5 * lgq), lgq)
}

/// Update the log-gain quantizer memory `lgeqm` (GPO) and the last two
/// quantized log-gains `lgqm` (2) from the energy `e` of the excitation of
/// a concealed subframe
pub fn gainplc(e: f64, lgeqm: &mut [f64], lgqm: &mut [f64]) {
    let pe = INVSFRSZ * e;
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
            let (idx, gain_e) = gainquan::<Bv32>(lg, &mut lgpm_e, &mut prevlg_e, level);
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
            for gidx in 0..32 {
                let mut lgpm = [0.0; MAX_LGPORDER];
                let mut prevlg = [p0, p1];
                let mut nclglim = 0;
                let (gain, _) = gaindec(gidx, &mut lgpm, &mut prevlg, level, &mut nclglim, 0);
                assert!(
                    gain.is_finite() && gain >= 0.0,
                    "case {j} gidx {gidx}: gain {gain}"
                );
            }
        }
        // Keep hitting the gain change limit: the counter must saturate
        let mut lgpm = [0.0; MAX_LGPORDER];
        let (mut nclglim, mut last) = (0, 0);
        for _ in 0..200 {
            let mut prevlg = [-30.0, -30.0];
            gaindec(31, &mut lgpm, &mut prevlg, -30.0, &mut nclglim, 0);
            assert!(nclglim >= last, "limit counter went backwards");
            last = nclglim;
        }
        assert!(nclglim > 0, "the gain change limit was never hit");
        assert!(nclglim <= 50, "the limit counter did not saturate");
    }
}
