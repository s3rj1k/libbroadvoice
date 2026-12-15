//! Ported from the C library's src/floating/common/levdur.c: Levinson-Durbin
//! recursion.

use super::typedef::Float;
use crate::ffi::{slice, slice_mut};
use core::ffi::c_int;

/// The LPC coefficients `a` of order m = `a.len() - 1` (m >= 1) from the
/// autocorrelations `r` (m + 1 values), by Levinson-Durbin recursion.
///
/// If the recursion is ill-conditioned, `a` is set to `old_a`, the
/// coefficients of the previous frame; otherwise `old_a` is set to `a`.
pub fn levinson(r: &[Float], a: &mut [Float], old_a: &mut [Float]) {
    let m = a.len() - 1;
    a[0] = 1.0;
    'ill_conditioned: {
        if r[0] <= 0.0 {
            break 'ill_conditioned;
        }
        // Start Durbin's recursion
        let mut rc = -r[1] / r[0];
        a[1] = rc;
        let mut alpha = r[0] + r[1] * rc;
        if alpha <= 0.0 {
            break 'ill_conditioned;
        }
        for minc in 2..=m {
            let mut a0 = 0.0;
            for ip in 0..minc {
                a0 += r[minc - ip] * a[ip];
            }
            rc = -a0 / alpha;
            for ip in 1..=minc / 2 {
                let (i, j) = (ip, minc - ip);
                let a1 = a[i] + rc * a[j];
                a[j] += rc * a[i];
                a[i] = a1;
            }
            a[minc] = rc;
            alpha += rc * a0;
            if alpha <= 0.0 {
                break 'ill_conditioned;
            }
        }
        old_a[..=m].copy_from_slice(&a[..=m]);
        return;
    }
    a[..=m].copy_from_slice(&old_a[..=m]);
}

// ---- C ABI -----------------------------------------------------------------

/// The C library's `Levinson`.
///
/// # Safety
///
/// `r`, `a` and `old_a` must be valid for `m + 1` elements, `m >= 1`.
#[unsafe(export_name = "Levinson")]
pub unsafe extern "C" fn c_levinson(r: *mut Float, a: *mut Float, old_a: *mut Float, m: c_int) {
    unsafe {
        levinson(
            slice(r, m + 1),
            slice_mut(a, m + 1),
            slice_mut(old_a, m + 1),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn first_order() {
        let r = [2.0, 1.0];
        let (mut a, mut old) = ([0.0; 2], [9.0; 2]);
        levinson(&r, &mut a, &mut old);
        assert_eq!(a, [1.0, -0.5]);
        assert_eq!(old, a);
    }

    #[test]
    fn ill_conditioned_keeps_the_old_coefficients() {
        let r = [0.0, 1.0, 0.5];
        let (mut a, mut old) = ([0.0; 3], [1.0, 0.25, -0.125]);
        levinson(&r, &mut a, &mut old);
        assert_eq!(a, [1.0, 0.25, -0.125]);
    }
}
