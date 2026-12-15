//! Ported from the C library's src/floating/common/a2lsp.c: LPC to LSP
//! conversion.

use super::consts::{LPCO, NGRD};
use super::tables::GRID;
use crate::math::acosf;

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
/// of Chebyshev polynomials, whose roots are searched on the GRID
/// `tables::GRID`, by bisection and linear interpolation; the roots of
/// the two polynomials interlace. If not all LPCO roots are found, `lsp` is
/// set to `old_lsp` (the LSPs of the previous frame); otherwise `old_lsp`
/// is set to `lsp`.
pub fn a2lsp(pc: &[f64], lsp: &mut [f64], old_lsp: &mut [f64]) {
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

    // Sample the polynomials on the GRID for sign changes, alternating
    // between ta and tb since their roots interlace
    let mut nf = 0;
    let mut on_tb = false;
    let mut t: &[f64] = &ta;
    let mut xroot = 2.0;
    let mut ngrd = 0;
    let mut xlow = GRID[0];
    let mut ylow = ev_cheb(xlow, t, nd2);
    while ngrd < NGRD - 1 && nf < LPCO {
        // New trial point
        ngrd += 1;
        let xhigh = xlow;
        let mut yhigh = ylow;
        xlow = GRID[ngrd];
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
        // Not all LPCO roots were found (the C library printed a warning)
        lsp[..LPCO].copy_from_slice(&old_lsp[..LPCO]);
    } else {
        // The LSPs of the previous frame for the next call
        old_lsp[..LPCO].copy_from_slice(&lsp[..LPCO]);
    }
}

/// The Chebyshev series with coefficients c[0..=nd2] at x
fn ev_cheb(x: f64, c: &[f64], nd2: usize) -> f64 {
    let t = x * 2.0;
    let mut b = [0.0; NAB];
    b[0] = c[nd2];
    b[1] = c[nd2 - 1] + t * b[0];
    for i in 2..nd2 {
        b[i] = c[nd2 - i] - b[i - 2] + t * b[i - 1];
    }
    c[0] - b[nd2 - 2] + x * b[nd2 - 1]
}

#[cfg(test)]
mod tests {
    // From the C library's tests/test_faults.c

    use super::*;
    use core::f64::consts::PI;

    fn spread_lsps() -> [f64; LPCO] {
        core::array::from_fn(|i| (i + 1) as f64 / (LPCO + 1) as f64)
    }

    fn assert_lsps_in_range(lsp: &[f64; LPCO]) {
        for (i, &v) in lsp.iter().enumerate() {
            assert!(v.is_finite() && (0.0..=1.0).contains(&v), "lsp[{i}] = {v}");
        }
    }

    #[test]
    fn non_minimum_phase_keeps_old() {
        // A predictor with a root well outside the unit circle has no valid LSPs
        let pc = [1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 4.0];
        let (mut lsp, mut old_lsp) = ([-1.0; LPCO], spread_lsps());
        a2lsp(&pc, &mut lsp, &mut old_lsp);
        assert_eq!(
            lsp, old_lsp,
            "a failed conversion should fall back to the previous LSPs"
        );
    }

    #[test]
    fn roots_on_unit_circle() {
        // A(z) with all its roots on the unit circle, at angles pi/12, 2pi/12,
        // 3pi/12 and 4pi/12: the sum and difference polynomials then share
        // roots. The root search must step past a shared root rather than
        // finding it twice or getting stuck on it.
        let mut pc = [0.0; LPCO + 1];
        pc[0] = 1.0;
        let mut order = 0;
        for k in 1..=LPCO / 2 {
            // Multiply by 1 - 2cos(theta)z^-1 + z^-2
            let c = -2.0 * (PI * k as f64 / 12.0).cos();
            for i in (0..=order + 2).rev() {
                let mut v = if i <= order { pc[i] } else { 0.0 };
                if i >= 1 && i - 1 <= order {
                    v += c * pc[i - 1];
                }
                if i >= 2 {
                    v += pc[i - 2];
                }
                pc[i] = v;
            }
            order += 2;
        }
        let (mut lsp, mut old_lsp) = ([0.0; LPCO], spread_lsps());
        a2lsp(&pc, &mut lsp, &mut old_lsp);
        assert_lsps_in_range(&lsp);
    }

    #[test]
    fn root_interpolation_zero_interval() {
        // After bisecting an interval, a2lsp interpolates the root linearly
        // from the values at both ends, dividing by their difference. If both
        // ends are exactly zero it must not divide by zero.
        // This predictor was found by search: its first LSP polynomial
        // evaluates to exactly 0.0, in IEEE double arithmetic without fused
        // multiply-add, at GRID[1] and at GRID[1] + (GRID[0] - GRID[1])/16,
        // which are the two ends of the final bisection interval. (The C
        // test's hexadecimal literals, as bits.)
        let pc = [
            f64::from_bits(0x3FF0_0000_0000_0000), // 0x1p+0
            f64::from_bits(0xC007_CCE2_0543_35E0), // -0x1.7cce2054335ep+1
            f64::from_bits(0x401F_E699_CBCD_2D28), // 0x1.fe699cbcd2d28p+2
            f64::from_bits(0xC02F_C006_21FE_3022), // -0x1.fc00621fe3022p+3
            f64::from_bits(0x4023_C094_E216_B000), // 0x1.3c094e216bp+3
            0.0,
            0.0,
            0.0,
            0.0,
        ];
        let (mut lsp, mut old_lsp) = ([0.0; LPCO], spread_lsps());
        a2lsp(&pc, &mut lsp, &mut old_lsp);
        assert_lsps_in_range(&lsp);
    }
}
