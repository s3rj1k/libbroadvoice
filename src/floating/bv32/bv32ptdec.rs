//! Ported from the C library's src/floating/bv32/bv32ptdec.c: pitch tap
//! decoding.

use crate::floating::bv32::bv32tables::bv32_pp9cb;
use crate::floating::common::typedef::Float;

/// The 3 pitch predictor taps `b` of the pitch tap codebook entry `idx`
pub fn pp3dec(idx: usize, b: &mut [Float]) {
    let fp = &bv32_pp9cb[idx * 9..];
    for i in 0..3 {
        b[i] = fp[i] * 0.5;
    }
}
