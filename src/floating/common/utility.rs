//! Ported from the C library's src/floating/common/utility.c: conversion to
//! 16-bit samples (its vector copy and clear are slice methods).

use super::typedef::Float;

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
