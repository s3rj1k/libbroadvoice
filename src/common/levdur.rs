//! Ported from the C library's src/floating/common/levdur.c: Levinson-Durbin
//! recursion.

/// The LPC coefficients `a` of order m = `a.len() - 1` (m >= 1) from the
/// autocorrelations `r` (m + 1 values), by Levinson-Durbin recursion.
///
/// If the recursion is ill-conditioned, `a` is set to `old_a`, the
/// coefficients of the previous frame; otherwise `old_a` is set to `a`.
pub fn levinson(r: &[f64], a: &mut [f64], old_a: &mut [f64]) {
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

    // From the C library's tests/test_faults.c

    use crate::common::consts::LPCO;

    fn close(a: f64, b: f64, eps: f64) -> bool {
        (a - b).abs() <= eps
    }

    /// An ill-conditioned autocorrelation must leave the previous frame's
    /// coefficients in place rather than produce an unstable filter
    fn check_levinson_keeps_old(r: &[f64; LPCO + 1]) {
        let old: [f64; LPCO + 1] =
            core::array::from_fn(|i| if i == 0 { 1.0 } else { 0.1 * i as f64 });
        let (mut a, mut old_a) = ([-99.0; LPCO + 1], old);
        levinson(r, &mut a, &mut old_a);
        for i in 0..=LPCO {
            assert!(
                close(a[i], old[i], 1e-12),
                "a[{i}] = {}, expected the previous {}",
                a[i],
                old[i]
            );
            assert!(close(old_a[i], old[i], 1e-12), "old_a[{i}] was modified");
        }
    }

    fn autocorrelation(head: &[f64]) -> [f64; LPCO + 1] {
        let mut r = [0.0; LPCO + 1];
        r[..head.len()].copy_from_slice(head);
        r
    }

    #[test]
    fn zero_energy() {
        check_levinson_keeps_old(&[0.0; LPCO + 1]);
    }

    #[test]
    fn ill_conditioned_first_order() {
        // |r[1]| > r[0] gives a reflection coefficient beyond the unit circle
        check_levinson_keeps_old(&autocorrelation(&[1.0, 2.0]));
    }

    #[test]
    fn ill_conditioned_later_order() {
        // Fine at order 1, but not positive definite at order 2
        check_levinson_keeps_old(&autocorrelation(&[1.0, 0.0, 2.0]));
    }

    #[test]
    fn well_conditioned_updates_old() {
        // A first order AR process
        let r: [f64; LPCO + 1] = core::array::from_fn(|i| 0.9f64.powi(i as i32));
        let (mut a, mut old_a) = ([0.0; LPCO + 1], [0.0; LPCO + 1]);
        levinson(&r, &mut a, &mut old_a);
        assert!(close(a[0], 1.0, 1e-12));
        assert!(close(a[1], -0.9, 1e-9));
        for (i, &v) in a.iter().enumerate().skip(2) {
            assert!(close(v, 0.0, 1e-9), "a[{i}] = {v}");
        }
        assert_eq!(a, old_a, "old_a should be updated on success");
    }
}
