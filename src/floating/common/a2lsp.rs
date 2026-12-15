//! Ported from the C library's src/floating/common/a2lsp.c: LPC to LSP
//! conversion.

use super::bvcommon::{LPCO, NGRD};
use super::cmtables::grid;
use super::typedef::Float;
use crate::ffi::{printf, slice, slice_mut};
use crate::math::acosf;
use core::ffi::c_int;

/// The C library's value of pi (not f64::consts::PI: the results depend on it)
#[allow(clippy::approx_constant)]
const PI: f64 = 3.14159265358979;
const NAB: usize = (LPCO >> 1) + 1;
/// Number of bisections
const NBIS: usize = 4;

/// The line spectral pairs `lsp` (LPCO, ascending, each in 0..1 as a
/// fraction of pi) of the predictor coefficients `pc` (LPCO + 1, pc[0] = 1,
/// which must give a minimum phase prediction error filter).
///
/// The polynomials of the prediction error filter are expressed as series
/// of Chebyshev polynomials, whose roots are searched on the grid
/// `cmtables::grid`, by bisection and linear interpolation; the roots of
/// the two polynomials interlace. If not all LPCO roots are found, `lsp` is
/// set to `old_lsp` (the LSPs of the previous frame) and a warning is
/// printed, as the C library did; otherwise `old_lsp` is set to `lsp`.
pub fn a2lsp(pc: &[Float], lsp: &mut [Float], old_lsp: &mut [Float]) {
    let mut fa = [0.0; NAB];
    let mut fb = [0.0; NAB];
    fa[0] = 1.0;
    fb[0] = 1.0;
    let mut j = LPCO;
    for i in 1..=LPCO / 2 {
        fa[i] = pc[i] + pc[j] - fa[i - 1];
        fb[i] = pc[i] - pc[j] + fb[i - 1];
        j -= 1;
    }
    let nd2 = LPCO / 2;

    // The series in Chebyshev polynomials T(n, x) of Ga(D) and Gb(D):
    // ta[0] = fa[Nc - 1], ta[n] = 2 fa[Nc - 1 - n], and the same for tb
    let mut ta = [0.0; NAB];
    let mut tb = [0.0; NAB];
    ta[0] = fa[NAB - 1];
    tb[0] = fb[NAB - 1];
    for i in 1..NAB {
        let j = NAB - 1 - i;
        ta[i] = 2.0 * fa[j];
        tb[i] = 2.0 * fb[j];
    }

    // Sample the polynomials on the grid for sign changes, alternating
    // between ta and tb since their roots interlace
    let mut nf = 0;
    let mut on_tb = false;
    let mut t: &[Float] = &ta;
    let mut xroot = 2.0;
    let mut ngrd = 0;
    let mut xlow = grid[0];
    let mut ylow = ev_cheb(xlow, t, nd2);
    while ngrd < NGRD - 1 && nf < LPCO {
        // New trial point
        ngrd += 1;
        let xhigh = xlow;
        let mut yhigh = ylow;
        xlow = grid[ngrd];
        ylow = ev_cheb(xlow, t, nd2);
        if ylow * yhigh <= 0.0 {
            // Bisections of the interval with a sign change
            let mut dx = xhigh - xlow;
            for _ in 1..=NBIS {
                dx *= 0.5;
                let xmid = xlow + dx;
                let ymid = ev_cheb(xmid, t, nd2);
                if ylow * ymid <= 0.0 {
                    yhigh = ymid;
                } else {
                    ylow = ymid;
                    xlow = xmid;
                }
            }
            // Linear interpolation in the subinterval with the sign change
            // (take care if yhigh = ylow = 0)
            let mut xmid = if yhigh != ylow {
                xlow + dx * ylow / (ylow - yhigh)
            } else {
                xlow + dx
            };
            // New root position
            lsp[nf] = acosf(xmid) / PI;
            nf += 1;
            // Search the next polynomial from the root just found; if both
            // have a root there, start below it so as not to get stuck
            if xmid >= xroot {
                xmid = xlow - dx;
            }
            xroot = xmid;
            on_tb = !on_tb;
            t = if on_tb { &tb } else { &ta };
            xlow = xmid;
            ylow = ev_cheb(xlow, t, nd2);
        }
    }
    if nf != LPCO {
        // Not all LPCO roots were found
        // SAFETY: a valid C format string, whose two %d take the two ints
        unsafe {
            printf(
                c"\nWARNING: a2lsp failed to find all lsp nf=%d LPCO=%d\n".as_ptr(),
                nf as c_int,
                LPCO as c_int,
            );
        }
        lsp[..LPCO].copy_from_slice(&old_lsp[..LPCO]);
    } else {
        // The LSPs of the previous frame for the next call
        old_lsp[..LPCO].copy_from_slice(&lsp[..LPCO]);
    }
}

/// The Chebyshev series with coefficients c[0..=nd2] at x
fn ev_cheb(x: Float, c: &[Float], nd2: usize) -> Float {
    let t = x * 2.0;
    let mut b = [0.0; NAB];
    b[0] = c[nd2];
    b[1] = c[nd2 - 1] + t * b[0];
    for i in 2..nd2 {
        b[i] = c[nd2 - i] - b[i - 2] + t * b[i - 1];
    }
    c[0] - b[nd2 - 2] + x * b[nd2 - 1]
}

// ---- C ABI -----------------------------------------------------------------

/// The C library's `a2lsp`.
///
/// # Safety
///
/// `pc` must be valid for LPCO + 1 elements, `lsp` and `old_lsp` for LPCO.
#[unsafe(export_name = "a2lsp")]
pub unsafe extern "C" fn c_a2lsp(pc: *mut Float, lsp: *mut Float, old_lsp: *mut Float) {
    unsafe {
        let n = LPCO as c_int;
        a2lsp(slice(pc, n + 1), slice_mut(lsp, n), slice_mut(old_lsp, n));
    }
}
