//! Ported from the C library's src/floating/bv32/bv32ptdec.c: pitch tap
//! decoding.

use crate::bv32::tables::PP9CB;

/// The 3 pitch predictor taps `b` of the pitch tap codebook entry `idx`
pub fn pp3dec(idx: usize, b: &mut [f64]) {
    let fp = &PP9CB[idx * 9..];
    for i in 0..3 {
        b[i] = fp[i] * 0.5;
    }
}
