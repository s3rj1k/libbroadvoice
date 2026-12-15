//! Ported from the C library's src/floating/common/allpole.c: all-pole
//! (synthesis) filter.

use super::bvcommon::LPCO;
use super::typedef::Float;
use crate::ffi::{overlap, slice, slice_mut};
use core::ffi::c_int;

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
pub fn apfilter(a: &[Float], x: &[Float], y: &mut [Float], mem: &mut [Float], update: bool) {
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
pub fn apfilter_in_place(a: &[Float], xy: &mut [Float], mem: &mut [Float], update: bool) {
    let mut x = [0.0; MAXDIM];
    let x = &mut x[..xy.len()];
    x.copy_from_slice(xy);
    apfilter(a, x, xy, mem, update);
}

// ---- C ABI -----------------------------------------------------------------

/// The C library's `apfilter`.
///
/// # Safety
///
/// `a` must be valid for `m + 1` elements, `mem` for `m`, `x` and `y` for
/// `lg` (they may be the same), with `m <= 8` and `lg <= 160`.
#[unsafe(export_name = "apfilter")]
pub unsafe extern "C" fn c_apfilter(
    a: *const Float,
    m: c_int,
    x: *mut Float,
    y: *mut Float,
    lg: c_int,
    mem: *mut Float,
    update: i16,
) {
    unsafe {
        let a = slice(a, m + 1);
        let mem = slice_mut(mem, m);
        if overlap(x, y, lg) {
            // In place (x == y, as the codec calls it): each input is read
            // before its output is written
            let mut tmp = [0.0; MAXDIM];
            let tmp = &mut tmp[..lg as usize];
            tmp.copy_from_slice(slice(x, lg));
            apfilter(a, tmp, slice_mut(y, lg), mem, update != 0);
        } else {
            apfilter(a, slice(x, lg), slice_mut(y, lg), mem, update != 0);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const A: [Float; 3] = [1.0, -0.9, 0.2];

    fn signal() -> Vec<Float> {
        (0..40)
            .map(|n| ((n * 37 % 23) as Float - 11.0) * 0.5)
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
}
