//! Ported from the C library's src/floating/common/allzero.c: all-zero (FIR)
//! filter.

use super::allpole::{MAXDIM, MAXORDER};

/// All-zero filter of order m = `mem.len()`:
/// y[n] = a[0] x[n] + a[1] x[n-1] + ... + a[m] x[n-m], for n < `x.len()`.
///
/// `mem` holds the last m inputs of the previous call, most recent first.
/// With `update`, `mem` is set to the last m inputs of this call.
pub fn azfilter(a: &[f64], x: &[f64], y: &mut [f64], mem: &mut [f64], update: bool) {
    let m = mem.len();
    let lg = x.len();
    // Filter memory, oldest first, then the input: avoids shifting memory
    let mut buf = [0.0; MAXORDER + MAXDIM];
    for i in 0..m {
        buf[i] = mem[m - 1 - i];
    }
    for n in 0..lg {
        // Multiply-adds along the delay line
        let mut a0 = 0.0;
        for i in (1..=m).rev() {
            a0 += buf[n + m - i] * a[i];
        }
        buf[n + m] = x[n];
        y[n] = a0 + x[n] * a[0];
    }
    if update {
        for i in 0..m {
            mem[i] = buf[lg + m - 1 - i];
        }
    }
}

/// [`azfilter`] with the output written over the input
pub fn azfilter_in_place(a: &[f64], xy: &mut [f64], mem: &mut [f64], update: bool) {
    let mut x = [0.0; MAXDIM];
    let x = &mut x[..xy.len()];
    x.copy_from_slice(xy);
    azfilter(a, x, xy, mem, update);
}

// ---- C ABI -----------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    const A: [f64; 3] = [0.5, -0.9, 0.2];

    #[test]
    fn fir() {
        let x = [1.0, 2.0, 3.0, 4.0];
        let (mut y, mut mem) = ([0.0; 4], [0.0; 2]);
        azfilter(&A, &x, &mut y, &mut mem, true);
        let want = [0.5, 0.1, -0.1, -0.3];
        for (y, want) in y.iter().zip(want) {
            assert!((y - want).abs() < 1e-12, "{y} != {want}");
        }
        assert_eq!(mem, [4.0, 3.0]);
    }

    #[test]
    fn in_place_is_the_same() {
        let x: Vec<f64> = (0..30).map(|n| (n % 7) as f64 - 3.0).collect();
        let (mut y, mut mem1) = (vec![0.0; x.len()], [1.0, -1.0]);
        azfilter(&A, &x, &mut y, &mut mem1, true);
        let (mut xy, mut mem2) = (x.clone(), [1.0, -1.0]);
        azfilter_in_place(&A, &mut xy, &mut mem2, true);
        assert_eq!((y, mem1), (xy, mem2));
    }

    // From the C library's tests/test_filters.c: against a direct reference

    const ORDER: usize = crate::common::consts::LPCO;
    /// Three 40 sample chunks; within the filters' limit
    const LEN: usize = 120;
    const CHUNK: usize = 40;

    /// A8 stable 8th order filter: poles at radius 0.8
    const A8: [f64; ORDER + 1] = [1.0, -0.8, 0.32, -0.1, 0.05, -0.02, 0.01, -0.005, 0.002];

    fn input() -> Vec<f64> {
        let mut seed: u32 = 777;
        (0..LEN)
            .map(|_| {
                seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
                ((seed >> 16) as i32 - 32768) as f64
            })
            .collect()
    }

    fn assert_close(got: &[f64], want: &[f64], what: &str) {
        for (n, (g, w)) in got.iter().zip(want).enumerate() {
            assert!(
                (g - w).abs() <= 1e-9 * (1.0 + w.abs()),
                "{what}: sample {n} is {g}, expected {w}"
            );
        }
    }

    fn reference(x: &[f64]) -> Vec<f64> {
        (0..x.len())
            .map(|n| (0..=ORDER.min(n)).map(|i| A8[i] * x[n - i]).sum())
            .collect()
    }

    #[test]
    fn matches_the_reference() {
        let x = input();
        let (mut y, mut mem) = (vec![0.0; LEN], [0.0; ORDER]);
        azfilter(&A8, &x, &mut y, &mut mem, true);
        assert_close(&y, &reference(&x), "azfilter");
    }

    /// Filtering in chunks, carrying the memory, must equal filtering in one go
    #[test]
    fn chunked_matches_the_reference() {
        let x = input();
        let (mut y, mut mem) = (vec![0.0; LEN], [0.0; ORDER]);
        for n in (0..LEN).step_by(CHUNK) {
            azfilter(&A8, &x[n..n + CHUNK], &mut y[n..n + CHUNK], &mut mem, true);
        }
        assert_close(&y, &reference(&x), "chunked azfilter");
    }

    /// Without update the output is the same but the memory is untouched, so
    /// filtering the same chunk again gives the same result
    #[test]
    fn no_update_preserves_memory() {
        let x = input();
        let (mut y1, mut y2) = ([0.0; CHUNK], [0.0; CHUNK]);
        let mut mem = [0.0; ORDER];
        // Prime the memory with a first chunk
        azfilter(&A8, &x[..CHUNK], &mut y1, &mut mem, true);
        let saved = mem;
        let next = &x[CHUNK..2 * CHUNK];
        azfilter(&A8, next, &mut y1, &mut mem, false);
        assert_eq!(mem, saved, "azfilter changed its memory without update");
        azfilter(&A8, next, &mut y2, &mut mem, true);
        assert_close(&y1, &y2, "azfilter without and with update");
    }

    /// Filtering zero samples must leave the filter memory as it was
    #[test]
    fn zero_length_keeps_memory() {
        let saved: [f64; ORDER] = core::array::from_fn(|i| (i + 1) as f64);
        let mut mem = saved;
        azfilter(&A8, &[], &mut [], &mut mem, true);
        assert_eq!(
            mem, saved,
            "azfilter changed its memory when filtering 0 samples"
        );
    }
}
