//! Ported from the C library's src/floating/common/utility.c: vector copy,
//! clear and conversion to 16-bit samples.

use super::typedef::Float;
use crate::ffi::{overlap, slice, slice_mut};
use core::ffi::c_int;

/// y = x (the lengths must be equal)
pub fn fcopy(y: &mut [Float], x: &[Float]) {
    y.copy_from_slice(x);
}

/// x = 0
pub fn fzero(x: &mut [Float]) {
    x.fill(0.0);
}

/// Round each value of `f` to the nearest 16-bit sample, saturating, into
/// the same position of `s`
pub fn f2s(s: &mut [i16], f: &[Float]) {
    for (s, &f) in s.iter_mut().zip(f) {
        let mut t = f;
        // Rounding
        if t >= 0.0 {
            t += 0.5;
        } else {
            t -= 0.5;
        }
        *s = if t > 32767.0 {
            32767
        } else if t < -32768.0 {
            -32768
        } else {
            t as i16
        };
    }
}

// ---- C ABI -----------------------------------------------------------------

/// The C library's `Fcopy`.
///
/// # Safety
///
/// `y` and `x` must be valid for `size` elements.
#[unsafe(export_name = "Fcopy")]
pub unsafe extern "C" fn c_fcopy(y: *mut Float, x: *mut Float, size: c_int) {
    unsafe {
        if overlap(y, x, size) {
            // The C loop copies forwards, one element at a time
            for i in 0..size.max(0) as usize {
                *y.add(i) = *x.add(i);
            }
        } else {
            fcopy(slice_mut(y, size), slice(x, size));
        }
    }
}

/// The C library's `Fzero`.
///
/// # Safety
///
/// `x` must be valid for `size` elements.
#[unsafe(export_name = "Fzero")]
pub unsafe extern "C" fn c_fzero(x: *mut Float, size: c_int) {
    unsafe {
        fzero(slice_mut(x, size));
    }
}

/// The C library's `F2s`.
///
/// # Safety
///
/// `s` and `f` must be valid for `size` elements.
#[unsafe(export_name = "F2s")]
pub unsafe extern "C" fn c_f2s(s: *mut i16, f: *mut Float, size: c_int) {
    unsafe {
        f2s(slice_mut(s, size), slice(f, size));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn f2s_rounds_and_saturates() {
        let f = [0.4, 0.5, -0.5, -1.49, 32766.6, 40000.0, -40000.0, f64::NAN];
        let mut s = [99; 8];
        f2s(&mut s, &f);
        assert_eq!(s, [0, 1, -1, -1, 32767, 32767, -32768, 0]);
    }
}
