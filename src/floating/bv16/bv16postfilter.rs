//! Ported from the C library's src/floating/bv16/bv16postfilter.c: the
//! long-term (pitch) postfilter of the BV16 decoder.

use super::bv16cnst::{ATHLD1, ATHLD2, DPPQNS, FRSZ, LXQ, MAXPP, MINPP, NINT, SCLTPF, XQOFF};
use crate::ffi::{slice, slice_mut};
use crate::floating::common::typedef::Float;
use crate::math::sqrtf;
use core::ffi::c_int;

/// The postfilter's state (fields of the decoder state)
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Postfilter {
    /// Moving average of the postfilter coefficient
    pub ma_a: Float,
    /// The previous frame's filter: gain and pitch tap
    pub b_prv: [Float; 2],
    /// The previous frame's pitch period
    pub pp_prv: c_int,
}

/// Postfilter the frame of `s` (LXQ: the memory, then the frame at XQOFF)
/// into `e` (FRSZ): a pitch search within DPPQNS of the decoded pitch
/// period `pp`, an all-zero pitch filter normalized to the frame's energy,
/// interpolated over the first NINT samples from the previous frame's.
pub fn postfilter(s: &[Float], pp: c_int, st: &mut Postfilter, e: &mut [Float]) {
    let s = &s[..LXQ];
    let e = &mut e[..FRSZ];
    let x0 = &s[XQOFF..XQOFF + FRSZ];
    // At sample n of the frame, the signal ppt samples earlier
    let past = |n: usize, ppt: usize| s[XQOFF + n - ppt];

    // Pitch search around the decoded pitch
    let (dpp, minpp, maxpp) = (DPPQNS as c_int, MINPP as c_int, MAXPP as c_int);
    let (mut pptmin, mut pptmax) = (pp - dpp, pp + dpp);
    if pptmin < minpp {
        pptmin = minpp;
        pptmax = pptmin + 2 * dpp;
    } else if pptmax > maxpp {
        pptmax = maxpp;
        pptmin = pptmax - 2 * dpp;
    }
    let (pptmin, pptmax) = (pptmin as usize, pptmax as usize);
    let mut rx0 = 0.0;
    let mut rx1 = 0.0;
    let mut rx0x1 = 0.0;
    for (n, &x) in x0.iter().enumerate() {
        rx0 += x * x;
        rx1 += past(n, pptmin) * past(n, pptmin);
        rx0x1 += x * past(n, pptmin);
    }
    let mut ppnew = pptmin;
    let mut rx0rx1max = rx0 * rx1;
    let mut rx0x1max = rx0x1;
    let mut rx0x1sqmax = rx0x1 * rx0x1;
    for ppt in pptmin + 1..=pptmax {
        // Slide the energy window one sample back
        rx1 -= past(FRSZ, ppt) * past(FRSZ, ppt);
        rx1 += past(0, ppt) * past(0, ppt);
        let rx0rx1 = rx0 * rx1;
        let mut rx0x1 = 0.0;
        for (n, &x) in x0.iter().enumerate() {
            rx0x1 += x * past(n, ppt);
        }
        let rx0x1sq = rx0x1 * rx0x1;
        if rx0x1sq * rx0rx1max > rx0x1sqmax * rx0rx1 {
            ppnew = ppt;
            rx0x1sqmax = rx0x1sq;
            rx0x1max = rx0x1;
            rx0rx1max = rx0rx1;
        }
    }

    // The all-zero pitch postfilter
    let mut a = if rx0rx1max == 0.0 || rx0x1max <= 0.0 {
        0.0
    } else {
        rx0x1max / sqrtf(rx0rx1max)
    };
    st.ma_a = 0.75 * st.ma_a + 0.25 * a;
    if st.ma_a < ATHLD1 && a < ATHLD2 {
        a = 0.0;
    }
    let b1 = SCLTPF * a;

    // The normalization energies
    let mut rxf = 0.0;
    for n in 0..FRSZ {
        e[n] = x0[n] + b1 * past(n, ppnew);
        rxf += e[n] * e[n];
    }
    // Rx0 == 0 implies Rxf == 0, and Rxf cannot be 0 otherwise; the check
    // is kept as a division guard
    let gain = if rx0 == 0.0 || rxf == 0.0 {
        1.0
    } else {
        sqrtf(rx0 / rxf)
    };

    // Interpolate from the previous postfilter to the current one
    let b = [gain, gain * b1];
    let pp_prv = st.pp_prv as usize;
    for n in 0..NINT {
        let w1 = (n + 1) as Float / (NINT + 1) as Float;
        let w2 = 1.0 - w1;
        let bi0 = w1 * b[0] + w2 * st.b_prv[0];
        let bi1c = w1 * b[1];
        let bi1p = w2 * st.b_prv[1];
        e[n] = bi1c * past(n, ppnew) + bi1p * past(n, pp_prv) + bi0 * x0[n];
    }
    for v in &mut e[NINT..] {
        *v *= gain;
    }

    // Save the state
    st.b_prv = b;
    st.pp_prv = ppnew as c_int;
}

// ---- C ABI -----------------------------------------------------------------

/// The C library's `postfilter`.
///
/// # Safety
///
/// `s` must be valid for LXQ elements, `e` for FRSZ (not overlapping `s`),
/// `b_prv` for 2, `ma_a` and `pp_prv` for one.
#[unsafe(export_name = "postfilter")]
pub unsafe extern "C" fn c_postfilter(
    s: *mut Float,
    pp: c_int,
    ma_a: *mut Float,
    b_prv: *mut Float,
    pp_prv: *mut c_int,
    e: *mut Float,
) {
    unsafe {
        let mut st = Postfilter {
            ma_a: *ma_a,
            b_prv: [*b_prv, *b_prv.add(1)],
            pp_prv: *pp_prv,
        };
        postfilter(
            slice(s, LXQ as c_int),
            pp,
            &mut st,
            slice_mut(e, FRSZ as c_int),
        );
        *ma_a = st.ma_a;
        *b_prv = st.b_prv[0];
        *b_prv.add(1) = st.b_prv[1];
        *pp_prv = st.pp_prv;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn silence_stays_silent() {
        let s = [0.0; LXQ];
        let mut e = [1.0; FRSZ];
        let mut st = Postfilter {
            ma_a: 0.0,
            b_prv: [1.0, 0.0],
            pp_prv: 50,
        };
        postfilter(&s, 50, &mut st, &mut e);
        assert!(e.iter().all(|&v| v == 0.0));
        assert_eq!(st.b_prv, [1.0, 0.0]);
    }

    #[test]
    fn locks_on_the_period_and_keeps_the_energy() {
        let s: Vec<Float> = (0..LXQ)
            .map(|n| ((n % 45) as Float - 22.0) * 50.0)
            .collect();
        let mut st = Postfilter {
            ma_a: 0.9,
            b_prv: [1.0, 0.0],
            pp_prv: 45,
        };
        let mut e = [0.0; FRSZ];
        for _ in 0..3 {
            postfilter(&s, 46, &mut st, &mut e);
        }
        assert_eq!(st.pp_prv, 45);
        assert!(st.b_prv[1] > 0.0);
        // The filter is normalized to the frame's energy
        let ein: Float = s[XQOFF..].iter().map(|v| v * v).sum();
        let eout: Float = e.iter().map(|v| v * v).sum();
        assert!((eout / ein - 1.0).abs() < 1e-9, "{eout} vs {ein}");
    }
}
