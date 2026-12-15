//! Ported from the C library's src/floating/bv16/bv16ptquan.c: pitch tap
//! quantization.

use super::bv16cnst::{FRSZ, LX, PPCBSZ, XOFF};
use super::bv16tables::bv16_pp9cb;
use crate::ffi::{slice, slice_mut};
use crate::floating::common::typedef::Float;
use core::ffi::c_int;

/// Quantize the 3-tap pitch predictor of the frame of `x` (LX: the memory,
/// then the frame at XOFF) at pitch period `pp` (MINPP to MAXPP - 1) with
/// the pitch tap codebook, which holds for each entry the 9 terms of the
/// prediction gain; `b` gets the 3 taps of the best entry. Return the codebook index and the energy of the prediction error.
pub fn pitchtapquan(x: &[Float], pp: usize, b: &mut [Float]) -> (usize, Float) {
    let x = &x[..LX];
    let frame = &x[XOFF..XOFF + FRSZ];
    // The correlations of the frame with the signal one pitch period earlier
    // (taps at pp - 1, pp and pp + 1), then the energies and cross terms of
    // those 3 delayed signals
    let mut p = [0.0; 9];
    for (i, p) in p.iter_mut().take(3).enumerate() {
        let d = XOFF + 1 - pp - i;
        let mut t = 0.0;
        for (j, &f) in frame.iter().enumerate() {
            t += f * x[d + j];
        }
        *p = t;
    }
    let k0 = XOFF - pp - 1;
    let (s0, s1, s2) = (x[k0], x[k0 + 1], x[k0 + 2]);
    let t0 = s0 * s0;
    let t1 = s0 * s1;
    p[8] = t0;
    p[4] = t1;
    p[5] = s0 * s2;
    let (s0, s1, s2) = (x[k0 + 1], x[k0 + 2], x[k0 + 3]);
    let t2 = s0 * s0;
    p[8] += t2;
    p[4] += s0 * s1;
    p[5] += s0 * s2;
    for k in k0 + 2..k0 + FRSZ {
        let (s0, s1, s2) = (x[k], x[k + 1], x[k + 2]);
        p[8] += s0 * s0;
        p[4] += s0 * s1;
        p[5] += s0 * s2;
    }
    let (s0, s1) = (x[k0 + FRSZ], x[k0 + FRSZ + 1]);
    p[7] = p[8] + s0 * s0 - t0;
    p[3] = p[4] + s0 * s1 - t1;
    p[6] = p[7] + s1 * s1 - t2;

    // The codebook entry with the highest prediction gain
    let mut cormax = -1.0e30;
    let mut qidx = 0;
    for (i, cb) in bv16_pp9cb.chunks_exact(9).take(PPCBSZ).enumerate() {
        let mut cor = 0.0;
        for (&c, &p) in cb.iter().zip(&p) {
            cor += c * p;
        }
        if cor > cormax {
            cormax = cor;
            qidx = i;
        }
    }
    for i in 0..3 {
        b[i] = bv16_pp9cb[qidx * 9 + i] * 0.5;
    }

    // The energy of the prediction error
    let mut t = 0.0;
    for (i, &f) in frame.iter().enumerate() {
        let d = XOFF + 1 - pp + i;
        let t0 = f - b[0] * x[d] - b[1] * x[d - 1] - b[2] * x[d - 2];
        t += t0 * t0;
    }
    (qidx, t)
}

// ---- C ABI -----------------------------------------------------------------

/// The C library's `pitchtapquan`.
///
/// # Safety
///
/// `x` must be valid for LX elements, `b` for 3, `re` for one; `pp` from
/// MINPP to MAXPP - 1.
#[unsafe(export_name = "pitchtapquan")]
pub unsafe extern "C" fn c_pitchtapquan(
    x: *mut Float,
    pp: c_int,
    b: *mut Float,
    re: *mut Float,
) -> c_int {
    unsafe {
        let (qidx, e) = pitchtapquan(slice(x, LX as c_int), pp as usize, slice_mut(b, 3));
        *re = e;
        qidx as c_int
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn taps_of_a_periodic_signal() {
        let x: Vec<Float> = (0..LX)
            .map(|n| ((n % 37) as Float - 18.0) * 100.0)
            .collect();
        let mut b = [0.0; 3];
        let q = pitchtapquan(&x, 37, &mut b);
        // The chosen entry's taps are the codebook's, halved
        let (q, re) = q;
        let energy: Float = x[XOFF..].iter().map(|v| v * v).sum();
        assert!(re < 0.1 * energy, "error {re} of {energy}");
        for i in 0..3 {
            assert_eq!(b[i], bv16_pp9cb[q * 9 + i] * 0.5);
        }
        // Most of the weight is on the middle tap, at the period
        assert!(
            b[1] > 0.5 && b[0].abs() < b[1] && b[2].abs() < b[1],
            "{b:?}"
        );
    }
}
