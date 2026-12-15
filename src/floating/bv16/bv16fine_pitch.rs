//! Ported from the C library's src/floating/bv16/bv16fine_pitch.c: pitch period
//! refinement.

use super::bv16cnst::{DECF, FRSZ, LX, MAXPP, MINPP, XOFF};
use crate::ffi::slice;
use crate::floating::common::typedef::Float;
use core::ffi::c_int;

/// Search range around the coarse pitch period
const DEV: usize = DECF - 1;

/// Refine the coarse pitch period `cpp` on the signal `x` (LX: the
/// memory, then the frame at XOFF), searching within DEV of it for the
/// highest normalized correlation. Return the refined pitch period and its
/// optimal single-tap predictor gain.
pub fn refinepitch(x: &[Float], cpp: c_int) -> (usize, Float) {
    let x = &x[..LX];
    let cpp = cpp.clamp(MINPP as c_int, MAXPP as c_int - 1) as usize;
    // The search range; MAXPP itself is never selected
    let lb = cpp.saturating_sub(DEV).max(MINPP);
    let ub = (cpp + DEV).min(MAXPP - 1);

    // Start the search from the lower bound
    let frame = &x[XOFF..XOFF + FRSZ];
    let mut cor = 0.0;
    let mut energy = 0.0;
    for (j, &f) in frame.iter().enumerate() {
        let d = x[XOFF - lb + j];
        energy += d * d;
        cor += f * d;
    }
    let mut pp = lb;
    let mut cormax = cor;
    let mut cor2max = cor * cor;
    let mut energymax = energy;
    for i in lb + 1..=ub {
        let mut cor = 0.0;
        for (j, &f) in frame.iter().enumerate() {
            cor += f * x[XOFF - i + j];
        }
        let cor2 = cor * cor;
        // Slide the energy window one sample back
        let (enter, leave) = (x[XOFF - i], x[XOFF + FRSZ - i]);
        energy += enter * enter - leave * leave;
        if cor2 * energymax > cor2max * energy {
            pp = i;
            cormax = cor;
            cor2max = cor2;
            energymax = energy;
        }
    }
    let ppt = if energymax != 0.0 {
        cormax / energymax
    } else {
        0.0
    };
    (pp, ppt)
}

// ---- C ABI -----------------------------------------------------------------

/// The C library's `refinepitch`.
///
/// # Safety
///
/// `x` must be valid for LX elements, `ppt` for one.
#[unsafe(export_name = "refinepitch")]
pub unsafe extern "C" fn c_refinepitch(x: *mut Float, cpp: c_int, ppt: *mut Float) -> c_int {
    unsafe {
        let (pp, t) = refinepitch(slice(x, LX as c_int), cpp);
        *ppt = t;
        pp as c_int
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_the_period_near_the_coarse_one() {
        // A pulse train of period 50 with some shape
        let x: Vec<Float> = (0..LX)
            .map(|n| match n % 50 {
                0 => 1000.0,
                1 => -400.0,
                2 => 150.0,
                _ => 0.0,
            })
            .collect();
        let (pp, ppt) = refinepitch(&x, 49);
        assert_eq!(pp, 50);
        assert!((ppt - 1.0).abs() < 1e-9, "{ppt}");
    }
}
