//! Ported from the C library's src/floating/common/stblchck.c: LSP stability
//! check.

use super::typedef::Float;
use crate::ffi::slice;
use core::ffi::c_int;

/// Whether the LSP vector `x` is stable: x[0] >= 0 and in ascending order.
/// An empty vector is stable.
pub fn stblchck(x: &[Float]) -> bool {
    let Some(&x0) = x.first() else {
        return true;
    };
    if x0 < 0.0 {
        return false;
    }
    let mut stbl = true;
    for k in 1..x.len() {
        if x[k] - x[k - 1] < 0.0 {
            stbl = false;
        }
    }
    stbl
}

// ---- C ABI -----------------------------------------------------------------

/// The C library's `stblchck`.
///
/// # Safety
///
/// `x` must be valid for `vdim` elements, and at least one.
#[unsafe(export_name = "stblchck")]
pub unsafe extern "C" fn c_stblchck(x: *mut Float, vdim: c_int) -> c_int {
    unsafe {
        // The C function reads x[0] whatever vdim is
        stblchck(slice(x, vdim.max(1))) as c_int
    }
}
