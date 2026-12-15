//! Ported from the C library's src/floating/common/autocor.c: windowed
//! autocorrelation.

use super::typedef::Float;
use crate::ffi::{slice, slice_mut};
use core::ffi::c_int;

/// Maximum analysis window size
const WINSZ: usize = 320;

/// The autocorrelations r[0..r.len()] of `x` (as long as `window`) after
/// applying the analysis `window`
pub fn autocor(r: &mut [Float], x: &[Float], window: &[Float]) {
    let l_window = window.len();
    // Apply the analysis window
    let mut buf = [0.0; WINSZ];
    for n in 0..l_window {
        buf[n] = x[n] * window[n];
    }
    // Autocorrelation coefficients up to the lag order
    for (i, r) in r.iter_mut().enumerate() {
        let mut a0 = 0.0;
        for n in i..l_window {
            a0 += buf[n] * buf[n - i];
        }
        *r = a0;
    }
}

// ---- C ABI -----------------------------------------------------------------

/// The C library's `Autocor`.
///
/// # Safety
///
/// `r` must be valid for `m + 1` elements, `x` and `window` for `l_window`
/// (at most 320).
#[unsafe(export_name = "Autocor")]
pub unsafe extern "C" fn c_autocor(
    r: *mut Float,
    x: *mut Float,
    window: *const Float,
    l_window: c_int,
    m: c_int,
) {
    unsafe {
        autocor(
            slice_mut(r, m + 1),
            slice(x, l_window),
            slice(window, l_window),
        );
    }
}
