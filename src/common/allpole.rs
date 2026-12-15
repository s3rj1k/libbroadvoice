//! Ported from the C library's src/floating/common/allpole.c: all-pole
//! (synthesis) filter.

use super::consts::LPCO;

/// Maximum vector dimension
pub(crate) const MAXDIM: usize = 160;
/// Maximum filter order
pub(crate) const MAXORDER: usize = LPCO;

/// All-pole filter of order m = `mem.len()`:
/// y[n] = x[n] - a[1] y[n-1] - ... - a[m] y[n-m], for n < `x.len()`.
///
/// `a` holds the m + 1 prediction coefficients (a[0] is not used), `mem`
/// the last m outputs of the previous call, most recent first. With
/// `update`, `mem` is set to the last m outputs of this call.
pub fn apfilter(a: &[f64], x: &[f64], y: &mut [f64], mem: &mut [f64], update: bool) {
    let m = mem.len();
    let lg = x.len();
    // Filter memory, oldest first, then the output: avoids shifting memory
    let mut buf = [0.0; MAXORDER + MAXDIM];
    for i in 0..m {
        buf[i] = mem[m - 1 - i];
    }
    for n in 0..lg {
        // Multiply-adds along the delay line
        let mut a0 = x[n];
        for i in (1..=m).rev() {
            a0 -= buf[n + m - i] * a[i];
        }
        y[n] = a0;
        buf[n + m] = a0;
    }
    if update {
        for i in 0..m {
            mem[i] = buf[lg + m - 1 - i];
        }
    }
}

/// [`apfilter`] with the output written over the input
pub fn apfilter_in_place(a: &[f64], xy: &mut [f64], mem: &mut [f64], update: bool) {
    let mut x = [0.0; MAXDIM];
    let x = &mut x[..xy.len()];
    x.copy_from_slice(xy);
    apfilter(a, x, xy, mem, update);
}

// ---- C ABI -----------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    const A: [f64; 3] = [1.0, -0.9, 0.2];

    fn signal() -> Vec<f64> {
        (0..40)
            .map(|n| ((n * 37 % 23) as f64 - 11.0) * 0.5)
            .collect()
    }

    #[test]
    fn impulse_response() {
        let mut x = [0.0; 4];
        x[0] = 1.0;
        let mut y = [0.0; 4];
        let mut mem = [0.0; 2];
        apfilter(&A, &x, &mut y, &mut mem, true);
        // y[n] = x[n] + 0.9 y[n-1] - 0.2 y[n-2]
        assert_eq!(
            y,
            [
                1.0,
                0.9,
                0.9 * 0.9 - 0.2,
                0.9 * (0.9 * 0.9 - 0.2) - 0.2 * 0.9
            ]
        );
        assert_eq!(mem, [y[3], y[2]]);
    }

    #[test]
    fn chunks_continue_the_whole() {
        let x = signal();
        let (mut whole, mut mem) = (vec![0.0; x.len()], [0.0; 2]);
        apfilter(&A, &x, &mut whole, &mut mem, true);
        let (mut chunked, mut mem) = (vec![0.0; x.len()], [0.0; 2]);
        for (x, y) in x.chunks(10).zip(chunked.chunks_mut(10)) {
            apfilter(&A, x, y, &mut mem, true);
        }
        assert_eq!(whole, chunked);
    }

    #[test]
    fn in_place_is_the_same() {
        let x = signal();
        let (mut y, mut mem1) = (vec![0.0; x.len()], [0.5, -0.25]);
        apfilter(&A, &x, &mut y, &mut mem1, true);
        let (mut xy, mut mem2) = (x.clone(), [0.5, -0.25]);
        apfilter_in_place(&A, &mut xy, &mut mem2, true);
        assert_eq!((y, mem1), (xy, mem2));
    }

    #[test]
    fn no_update_keeps_the_memory() {
        let x = signal();
        let (mut y, mut mem) = (vec![0.0; x.len()], [0.5, -0.25]);
        apfilter(&A, &x, &mut y, &mut mem, false);
        assert_eq!(mem, [0.5, -0.25]);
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
        let mut y = vec![0.0; x.len()];
        for n in 0..x.len() {
            y[n] = x[n];
            for i in 1..=ORDER.min(n) {
                y[n] -= A8[i] * y[n - i];
            }
        }
        y
    }

    #[test]
    fn matches_the_reference() {
        let x = input();
        let (mut y, mut mem) = (vec![0.0; LEN], [0.0; ORDER]);
        apfilter(&A8, &x, &mut y, &mut mem, true);
        assert_close(&y, &reference(&x), "apfilter");
    }

    /// Filtering in chunks, carrying the memory, must equal filtering in one go
    #[test]
    fn chunked_matches_the_reference() {
        let x = input();
        let (mut y, mut mem) = (vec![0.0; LEN], [0.0; ORDER]);
        for n in (0..LEN).step_by(CHUNK) {
            apfilter(&A8, &x[n..n + CHUNK], &mut y[n..n + CHUNK], &mut mem, true);
        }
        assert_close(&y, &reference(&x), "chunked apfilter");
    }

    /// Without update the output is the same but the memory is untouched, so
    /// filtering the same chunk again gives the same result
    #[test]
    fn no_update_preserves_memory() {
        let x = input();
        let (mut y1, mut y2) = ([0.0; CHUNK], [0.0; CHUNK]);
        let mut mem = [0.0; ORDER];
        // Prime the memory with a first chunk
        apfilter(&A8, &x[..CHUNK], &mut y1, &mut mem, true);
        let saved = mem;
        let next = &x[CHUNK..2 * CHUNK];
        apfilter(&A8, next, &mut y1, &mut mem, false);
        assert_eq!(mem, saved, "apfilter changed its memory without update");
        apfilter(&A8, next, &mut y2, &mut mem, true);
        assert_close(&y1, &y2, "apfilter without and with update");
    }

    /// Filtering zero samples must leave the filter memory as it was
    #[test]
    fn zero_length_keeps_memory() {
        let saved: [f64; ORDER] = core::array::from_fn(|i| (i + 1) as f64);
        let mut mem = saved;
        apfilter(&A8, &[], &mut [], &mut mem, true);
        assert_eq!(
            mem, saved,
            "apfilter changed its memory when filtering 0 samples"
        );
    }
}
