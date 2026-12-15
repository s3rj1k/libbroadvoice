//! Ported from the C library's src/floating/common/allzero.c: all-zero (FIR)
//! filter.

use super::allpole::{MAXDIM, MAXORDER};
use super::typedef::Float;
use crate::ffi::{overlap, slice, slice_mut};
use core::ffi::c_int;

/// All-zero filter of order m = `mem.len()`:
/// y[n] = a[0] x[n] + a[1] x[n-1] + ... + a[m] x[n-m], for n < `x.len()`.
///
/// `mem` holds the last m inputs of the previous call, most recent first.
/// With `update`, `mem` is set to the last m inputs of this call.
pub fn azfilter(a: &[Float], x: &[Float], y: &mut [Float], mem: &mut [Float], update: bool) {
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
pub fn azfilter_in_place(a: &[Float], xy: &mut [Float], mem: &mut [Float], update: bool) {
    let mut x = [0.0; MAXDIM];
    let x = &mut x[..xy.len()];
    x.copy_from_slice(xy);
    azfilter(a, x, xy, mem, update);
}

// ---- C ABI -----------------------------------------------------------------

/// The C library's `azfilter`.
///
/// # Safety
///
/// `a` must be valid for `m + 1` elements, `mem` for `m`, `x` and `y` for
/// `lg` (they may be the same), with `m <= 8` and `lg <= 160`.
#[unsafe(export_name = "azfilter")]
pub unsafe extern "C" fn c_azfilter(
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
            azfilter(a, tmp, slice_mut(y, lg), mem, update != 0);
        } else {
            azfilter(a, slice(x, lg), slice_mut(y, lg), mem, update != 0);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const A: [Float; 3] = [0.5, -0.9, 0.2];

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
        let x: Vec<Float> = (0..30).map(|n| (n % 7) as Float - 3.0).collect();
        let (mut y, mut mem1) = (vec![0.0; x.len()], [1.0, -1.0]);
        azfilter(&A, &x, &mut y, &mut mem1, true);
        let (mut xy, mut mem2) = (x.clone(), [1.0, -1.0]);
        azfilter_in_place(&A, &mut xy, &mut mem2, true);
        assert_eq!((y, mem1), (xy, mem2));
    }
}
