//! Ported from the C library's src/floating/common/lsp2a.c: LSP to LPC
//! conversion.

use super::bvcommon::LPCO;
use super::typedef::Float;
use crate::ffi::{slice, slice_mut};
use crate::math::cosf;

/// Maximum LPC order + 1
const OR: usize = LPCO + 1;
/// The C library's value of pi (not f64::consts::PI: the results depend on it)
#[allow(clippy::approx_constant)]
const PI: f64 = 3.14159265358979;

/// The LPC coefficients `a` (LPCO + 1) of the LSP vector `lsp` (LPCO)
pub fn lsp2a(lsp: &[Float], a: &mut [Float]) {
    let mut p = [0.0; OR];
    let mut q = [0.0; OR];
    // The Q and P polynomials less the (1 +- z-1) (or (1 +- z-2)) factor
    p[0] = 1.0;
    q[0] = 1.0;
    for n in 1..=LPCO / 2 {
        let nor = 2 * n;
        let c1 = 2.0 * cosf(PI * lsp[nor - 1]);
        let c2 = 2.0 * cosf(PI * lsp[nor - 2]);
        for i in (2..=nor).rev() {
            q[i] += q[i - 2] - c1 * q[i - 1];
            p[i] += p[i - 2] - c2 * p[i - 1];
        }
        q[1] -= c1;
        p[1] -= c2;
    }
    // The predictor coefficients
    a[0] = 1.0;
    a[1] = 0.5 * (p[1] + q[1]);
    for i in 1..LPCO {
        let n = i + 1;
        a[n] = 0.5 * (p[i] + p[n] + q[n] - q[i]);
    }
}

// ---- C ABI -----------------------------------------------------------------

/// The C library's `lsp2a`.
///
/// # Safety
///
/// `lsp` must be valid for LPCO elements, `a` for LPCO + 1.
#[unsafe(export_name = "lsp2a")]
pub unsafe extern "C" fn c_lsp2a(lsp: *mut Float, a: *mut Float) {
    unsafe {
        lsp2a(slice(lsp, LPCO as i32), slice_mut(a, LPCO as i32 + 1));
    }
}
