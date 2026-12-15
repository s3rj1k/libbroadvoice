//! Ported from the C library's src/floating/bv16/bv16lspquan.c: LSP
//! quantization, a two-stage VQ of the MA prediction error.

use super::bv16cnst::{LSPECBSZ1, LSPECBSZ2, LSPPORDER};
use super::bv16tables::{bv16_lspecb1, bv16_lspecb2, bv16_lspmean, bv16_lspp};
use crate::ffi::{printf, slice, slice_mut};
use crate::floating::common::bvcommon::{LPCO, STBLDIM};
use crate::floating::common::stblchck::stblchck;
use crate::floating::common::stblzlsp::stblz_lsp;
use crate::floating::common::typedef::Float;
use core::ffi::c_int;

/// The MA-predicted LSP vector (less the mean) from the predictor memory
/// `lsppm` (LPCO rows of LSPPORDER)
pub(crate) fn ma_predict(lsppm: &[Float]) -> [Float; LPCO] {
    let mut elsp = [0.0; LPCO];
    for (i, e) in elsp.iter_mut().enumerate() {
        let row = i * LSPPORDER..(i + 1) * LSPPORDER;
        let mut a0 = 0.0;
        for (&p, &m) in bv16_lspp[row.clone()].iter().zip(&lsppm[row]) {
            a0 += p * m;
        }
        *e = a0;
    }
    elsp
}

/// Push the quantized prediction error `lspe` into the predictor memory
/// `lsppm`: each row shifts by one, its newest value first
pub(crate) fn ma_update(lsppm: &mut [Float], lspe: &[Float; LPCO]) {
    for (row, &e) in lsppm[..LPCO * LSPPORDER]
        .chunks_exact_mut(LSPPORDER)
        .zip(lspe)
    {
        row.copy_within(0..LSPPORDER - 1, 1);
        row[0] = e;
    }
}

/// Quantize the LSP vector `lsp` (LPCO) into `lspq` and the codebook indices
/// `lspidx` (2), with the MA predictor memory `lsppm` (LPCO * LSPPORDER),
/// which is updated
pub fn lspquan(lspq: &mut [Float], lspidx: &mut [i16], lsp: &[Float], lsppm: &mut [Float]) {
    // The weights of the weighted mean-square error, from the LSP spacing
    let mut d = [0.0; LPCO];
    let mut w = [0.0; LPCO];
    for i in 0..LPCO - 1 {
        d[i] = lsp[i + 1] - lsp[i];
    }
    w[0] = 1.0 / d[0];
    for i in 1..LPCO - 1 {
        w[i] = if d[i] < d[i - 1] {
            1.0 / d[i]
        } else {
            1.0 / d[i - 1]
        };
    }
    w[LPCO - 1] = 1.0 / d[LPCO - 2];

    // The prediction error: the LSPs less their mean and the MA prediction
    let elsp = ma_predict(lsppm);
    let mut lspe = [0.0; LPCO];
    for i in 0..LPCO {
        lspe[i] = lsp[i] - bv16_lspmean[i] - elsp[i];
    }
    // First stage: MSE VQ
    let mut lspeq1 = [0.0; LPCO];
    vqmse(
        &mut lspeq1,
        &mut lspidx[0],
        &lspe,
        &bv16_lspecb1[..LPCO * LSPECBSZ1],
        LPCO,
    );
    // Second stage, on the first stage's error: signed WMSE VQ that keeps
    // the LSPs ordered
    for i in 0..LPCO {
        d[i] = lspe[i] - lspeq1[i];
    }
    let mut lspa = [0.0; LPCO];
    for i in 0..LPCO {
        lspa[i] = bv16_lspmean[i] + elsp[i] + lspeq1[i];
    }
    let mut lspeq2 = [0.0; LPCO];
    svqwmse(
        &mut lspeq2,
        &mut lspidx[1],
        &d,
        &lspa,
        &w,
        &bv16_lspecb2[..LPCO * LSPECBSZ2],
        LPCO,
    );

    // The quantized prediction error updates the predictor
    for i in 0..LPCO {
        lspe[i] = lspeq1[i] + lspeq2[i];
    }
    ma_update(lsppm, &lspe);
    // The quantized LSPs, ordered to guarantee a stable LPC filter
    for i in 0..LPCO {
        lspq[i] = lspa[i] + lspeq2[i];
    }
    stblz_lsp(&mut lspq[..LPCO]);
}

/// MSE VQ: the codevector of `cb` (codevectors of `vdim`) nearest to `x`
/// into `xq`, its index into `idx`. If none is nearer than 1e30 (a NaN
/// input), `idx` is left as it was.
pub fn vqmse(xq: &mut [Float], idx: &mut i16, x: &[Float], cb: &[Float], vdim: usize) {
    let mut dmin = 1.0e30;
    for (j, cv) in cb.chunks_exact(vdim).enumerate() {
        let mut d = 0.0;
        for (&x, &c) in x.iter().zip(cv) {
            let e = x - c;
            d += e * e;
        }
        if d < dmin {
            dmin = d;
            *idx = j as i16;
        }
    }
    let j = *idx as usize * vdim;
    xq[..vdim].copy_from_slice(&cb[j..j + vdim]);
}

/// Signed WMSE VQ: the codevector of `cb` (codevectors of `vdim`), or its
/// negation, nearest to `x` with the weights `w`, among those that keep the
/// first STBLDIM LSPs of `xa` plus it in order. The codevector goes into
/// `xq`; `idx` gets its index, or 2 * codebook size - 1 - index if negated.
/// If none qualifies, a warning is printed and codevector 0 is used.
pub fn svqwmse(
    xq: &mut [Float],
    idx: &mut i16,
    x: &[Float],
    xa: &[Float],
    w: &[Float],
    cb: &[Float],
    vdim: usize,
) {
    let cbsz = cb.len() / vdim;
    let mut dmin = 1e30;
    let mut sign: i16 = 1;
    *idx = -1;
    for (j, cv) in cb.chunks_exact(vdim).enumerate() {
        for s in [-1, 1] {
            let mut d = 0.0;
            for k in 0..vdim {
                let e = if s < 0 { x[k] + cv[k] } else { x[k] - cv[k] };
                d += w[k] * e * e;
            }
            if d < dmin {
                // Only a candidate that keeps the LSPs in order
                let mut xqc = [0.0; STBLDIM];
                for k in 0..STBLDIM {
                    xqc[k] = if s < 0 { xa[k] - cv[k] } else { xa[k] + cv[k] };
                }
                if stblchck(&xqc) {
                    dmin = d;
                    *idx = j as i16;
                    sign = s;
                }
            }
        }
    }
    if *idx == -1 {
        // SAFETY: a valid C format string without conversions
        unsafe {
            printf(
                c"\nWARNING: Encoder-decoder synchronization lost for clean channel!!!\n".as_ptr(),
            );
        }
        *idx = 0;
        sign = 1;
    }
    let j = *idx as usize * vdim;
    for (q, &c) in xq[..vdim].iter_mut().zip(&cb[j..j + vdim]) {
        *q = Float::from(sign) * c;
    }
    if sign < 0 {
        *idx = (2 * cbsz as i16 - 1) - *idx;
    }
}

// ---- C ABI -----------------------------------------------------------------

/// The C library's `lspquan`.
///
/// # Safety
///
/// `lspq` and `lsp` must be valid for LPCO elements, `lspidx` for 2 and
/// `lsppm` for LPCO * LSPPORDER.
#[unsafe(export_name = "lspquan")]
pub unsafe extern "C" fn c_lspquan(
    lspq: *mut Float,
    lspidx: *mut i16,
    lsp: *mut Float,
    lsppm: *mut Float,
) {
    unsafe {
        let n = LPCO as c_int;
        lspquan(
            slice_mut(lspq, n),
            slice_mut(lspidx, 2),
            slice(lsp, n),
            slice_mut(lsppm, n * LSPPORDER as c_int),
        );
    }
}

/// The C library's `vqmse`.
///
/// # Safety
///
/// `xq` and `x` must be valid for `vdim` elements, `cb` for `cbsz * vdim`,
/// `idx` for one; `vdim > 0`.
#[unsafe(export_name = "vqmse")]
pub unsafe extern "C" fn c_vqmse(
    xq: *mut Float,
    idx: *mut i16,
    x: *mut Float,
    cb: *const Float,
    vdim: c_int,
    cbsz: c_int,
) {
    unsafe {
        vqmse(
            slice_mut(xq, vdim),
            &mut *idx,
            slice(x, vdim),
            slice(cb, cbsz * vdim),
            vdim as usize,
        );
    }
}

/// The C library's `svqwmse`.
///
/// # Safety
///
/// `xq`, `x` and `w` must be valid for `vdim` elements, `xa` for STBLDIM,
/// `cb` for `cbsz * vdim`, `idx` for one; `vdim > 0`.
#[unsafe(export_name = "svqwmse")]
#[allow(clippy::too_many_arguments)]
pub unsafe extern "C" fn c_svqwmse(
    xq: *mut Float,
    idx: *mut i16,
    x: *mut Float,
    xa: *mut Float,
    w: *mut Float,
    cb: *const Float,
    vdim: c_int,
    cbsz: c_int,
) {
    unsafe {
        svqwmse(
            slice_mut(xq, vdim),
            &mut *idx,
            slice(x, vdim),
            slice(xa, STBLDIM as c_int),
            slice(w, vdim),
            slice(cb, cbsz * vdim),
            vdim as usize,
        );
    }
}
