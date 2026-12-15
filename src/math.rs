//! The libm functions the codecs use. The crate is `no_std`, so they are
//! called directly; Rust's standard library calls the same libm functions
//! (and `sqrt` is exact either way), so the results are the same.

use crate::floating::common::typedef::Float;

#[link(name = "m")]
unsafe extern "C" {
    fn log(x: f64) -> f64;
    fn pow(x: f64, y: f64) -> f64;
    fn sqrt(x: f64) -> f64;
    fn cos(x: f64) -> f64;
    fn acos(x: f64) -> f64;
}

// Safety, for all of them: the libm functions take any double (NaN and
// out-of-domain values give NaN) and touch no memory.

/// The natural logarithm
#[inline]
pub(crate) fn ln(x: Float) -> Float {
    unsafe { log(x) }
}

/// `x` to the power `y`
#[inline]
pub(crate) fn powf(x: Float, y: Float) -> Float {
    unsafe { pow(x, y) }
}

/// The square root
#[inline]
pub(crate) fn sqrtf(x: Float) -> Float {
    unsafe { sqrt(x) }
}

/// The cosine
#[inline]
pub(crate) fn cosf(x: Float) -> Float {
    unsafe { cos(x) }
}

/// The arc cosine
#[inline]
pub(crate) fn acosf(x: Float) -> Float {
    unsafe { acos(x) }
}

/// The absolute value (C's `fabs`): the sign bit cleared
#[inline]
pub(crate) fn fabs(x: Float) -> Float {
    Float::from_bits(x.to_bits() & !(1 << 63))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The same results as the standard library's methods
    #[test]
    fn same_as_std() {
        for &x in &[
            0.0,
            -0.0,
            1e-300,
            0.3,
            0.999,
            1.0,
            2.0,
            37.5,
            1e300,
            f64::INFINITY,
        ] {
            assert_eq!(ln(x).to_bits(), x.ln().to_bits(), "ln {x}");
            assert_eq!(sqrtf(x).to_bits(), x.sqrt().to_bits(), "sqrt {x}");
            assert_eq!(powf(2.0, x).to_bits(), 2f64.powf(x).to_bits(), "pow {x}");
            assert_eq!(cosf(x).to_bits(), x.cos().to_bits(), "cos {x}");
            assert_eq!(fabs(-x).to_bits(), x.abs().to_bits(), "fabs {x}");
            if x <= 1.0 {
                assert_eq!(acosf(x).to_bits(), x.acos().to_bits(), "acos {x}");
                assert_eq!(acosf(-x).to_bits(), (-x).acos().to_bits(), "acos -{x}");
            }
        }
        assert!(ln(-1.0).is_nan() && sqrtf(-1.0).is_nan() && acosf(2.0).is_nan());
    }
}
