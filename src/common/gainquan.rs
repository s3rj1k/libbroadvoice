//! Ported from the C library's src/floating/bv16/bv16gainquan.c and
//! src/floating/bv32/bv32gainquan.c: gain quantization.

use super::codec::Codec;
use crate::math::{fabs, powf};

/// The index in the log-gain change limit table for the last two log-gains
/// `prevlg` and the input level `level`, both clamped to the table.
///
/// The C casts of values beyond the int range (undefined behaviour) gave
/// INT_MIN on x86 and saturated on arm64; here they saturate.
pub(crate) fn lgclimit_index<C: Codec>(prevlg: &[f64], level: f64) -> usize {
    let i = (((prevlg[0] - level - C::LGLB) * 0.5) as i32).clamp(0, C::NGB as i32 - 1);
    let n = (((prevlg[0] - prevlg[1] - C::LGCLB) * 0.5) as i32).clamp(0, C::NGCB as i32 - 1);
    i as usize * C::NGCB + n as usize
}

/// Quantize the log-gain `lg` with the log-gain predictor memory `lgpm`
/// (LGPORDER), limiting the change from the last two quantized log-gains
/// `prevlg` (2) at the input level `level`; update `lgpm` and `prevlg`.
/// Return the codebook index and the quantized linear gain.
pub fn gainquan<C: Codec>(
    lg: f64,
    lgpm: &mut [f64],
    prevlg: &mut [f64],
    level: f64,
) -> (usize, f64) {
    let (lgpecb, idxord) = (C::LGPECB, C::IDXORD);
    // The estimated log-gain
    let mut elg = C::LGMEAN;
    for (&p, &m) in C::LGP.iter().zip(lgpm.iter()).take(C::LGPORDER) {
        elg += p * m;
    }
    // Scalar quantization of the prediction error, through the codebook in
    // ascending order
    let lgpe = lg - elg;
    let mut dmin = 1e30;
    let mut gidx = 0;
    for (i, &k) in idxord.iter().take(C::LGPECBSZ).enumerate() {
        let d = fabs(lgpe - lgpecb[k]);
        if d < dmin {
            dmin = d;
            gidx = i;
        }
    }
    let mut gainq = lgpecb[idxord[gidx]] + elg;
    // The quantized log-gain must not exceed the maximum change allowed
    let limit = prevlg[0] + C::LGCLIMIT[lgclimit_index::<C>(prevlg, level)];
    while gainq > limit && gidx > 0 {
        gidx -= 1;
        gainq = lgpecb[idxord[gidx]] + elg;
    }
    // The true codebook index
    let gidx = idxord[gidx];
    // Update the log-gain predictor memory
    prevlg[1] = prevlg[0];
    prevlg[0] = gainq;
    lgpm.copy_within(0..C::LGPORDER - 1, 1);
    lgpm[0] = lgpecb[gidx];
    // The linear gain
    (gidx, powf(2.0, 0.5 * gainq))
}

#[cfg(test)]
mod tests {
    // From the C library's tests/test_faults.c

    use super::*;
    use crate::bv16::consts::Bv16;
    use crate::bv32::consts::Bv32;

    const MAX_LGPORDER: usize = 16;

    /// Previous gains far outside the limit table must be clamped to its
    /// edges: prevlg[0], prevlg[1], level
    const EXTREME_PREVLG: [[f64; 3]; 2] = [[200.0, -200.0, -200.0], [-200.0, 200.0, 200.0]];

    /// Extreme gain history must be clamped to the edges of the limit table,
    /// and the chosen index must stay inside the gain codebook
    #[test]
    fn extreme_history() {
        for (j, &[p0, p1, level]) in EXTREME_PREVLG.iter().enumerate() {
            for lg in [-100.0, 0.0, 100.0] {
                let (mut lgpm, mut prevlg) = ([0.0; MAX_LGPORDER], [p0, p1]);
                let (idx, gainq) = gainquan::<Bv16>(lg, &mut lgpm, &mut prevlg, level);
                assert!(idx < 16, "bv16 case {j}/{lg}: index {idx} out of range");
                assert!(gainq.is_finite(), "bv16 case {j}/{lg}: gain not finite");
                let (mut lgpm, mut prevlg) = ([0.0; MAX_LGPORDER], [p0, p1]);
                let (idx, gainq) = gainquan::<Bv32>(lg, &mut lgpm, &mut prevlg, level);
                assert!(idx < 32, "bv32 case {j}/{lg}: index {idx} out of range");
                assert!(gainq.is_finite(), "bv32 case {j}/{lg}: gain not finite");
            }
        }
    }
}
