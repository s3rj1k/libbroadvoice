//! Ported from the C library's src/floating/bv32/bv32ptdec.c: pitch tap
//! decoding.

use crate::ffi::slice_mut;
use crate::floating::bv32::bv32tables::bv32_pp9cb;
use crate::floating::common::typedef::Float;

/// The 3 pitch predictor taps `b` of the pitch tap codebook entry `idx`
pub fn pp3dec(idx: usize, b: &mut [Float]) {
    let fp = &bv32_pp9cb[idx * 9..];
    for i in 0..3 {
        b[i] = fp[i] * 0.5;
    }
}

// ---- C ABI -----------------------------------------------------------------

/// The C library's `bv32_pp3dec`.
///
/// # Safety
///
/// `b` must be valid for 3 elements, `idx` a codebook index.
#[unsafe(export_name = "bv32_pp3dec")]
pub unsafe extern "C" fn c_pp3dec(idx: i16, b: *mut Float) {
    unsafe {
        pp3dec(idx as usize, slice_mut(b, 3));
    }
}
