//! Ported from the C library's src/floating/bv32/bv32lspquan.c: LSP
//! quantization, a two-stage VQ of the MA prediction error with a split second
//! stage.

use super::bv32cnst::{LSPECBSZ1, LSPECBSZ21, LSPECBSZ22, LSPPORDER, SVD1, SVD2};
use super::bv32tables::{bv32_lspecb1, bv32_lspecb21, bv32_lspecb22, bv32_lspmean, bv32_lspp};
use crate::ffi::{slice, slice_mut};
use crate::floating::common::bvcommon::LPCO;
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
        for (&p, &m) in bv32_lspp[row.clone()].iter().zip(&lsppm[row]) {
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
/// `lspidx` (3), with the MA predictor memory `lsppm` (LPCO * LSPPORDER),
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
        lspe[i] = lsp[i] - bv32_lspmean[i] - elsp[i];
    }
    // First stage: MSE VQ
    let mut lspeq1 = [0.0; LPCO];
    lspidx[0] = vqmse(
        &mut lspeq1,
        lspidx[0],
        &lspe,
        &bv32_lspecb1[..LPCO * LSPECBSZ1],
        LPCO,
    );
    // Second stage, on the first stage's error, split in two: WMSE VQ that
    // keeps the first LSPs ordered, then WMSE VQ
    for i in 0..LPCO {
        d[i] = lspe[i] - lspeq1[i];
    }
    let mut lspa = [0.0; SVD1];
    for i in 0..SVD1 {
        lspa[i] = bv32_lspmean[i] + elsp[i] + lspeq1[i];
    }
    let mut lspeq2 = [0.0; LPCO];
    let (q21, q22) = lspeq2.split_at_mut(SVD1);
    lspidx[1] = vqwmse_stbl(
        q21,
        &d,
        &w,
        &lspa,
        &bv32_lspecb21[..SVD1 * LSPECBSZ21],
        SVD1,
    );
    lspidx[2] = vqwmse(
        q22,
        &d[SVD1..],
        &w[SVD1..],
        &bv32_lspecb22[..SVD2 * LSPECBSZ22],
        SVD2,
    );

    // The quantized prediction error updates the predictor
    for i in 0..LPCO {
        lspe[i] = lspeq1[i] + lspeq2[i];
    }
    ma_update(lsppm, &lspe);
    // The quantized LSPs, ordered with minimum spacing to guarantee
    // stability
    for i in 0..LPCO {
        lspq[i] = lspe[i] + elsp[i] + bv32_lspmean[i];
    }
    stblz_lsp(&mut lspq[..LPCO]);
}

/// MSE VQ: the codevector of `cb` (codevectors of `vdim`) nearest to `x`
/// into `xq`; return its index, or `idx` if none is nearer than 1e30 (a NaN
/// input)
fn vqmse(xq: &mut [Float], mut idx: i16, x: &[Float], cb: &[Float], vdim: usize) -> i16 {
    let mut dmin = 1.0e30;
    for (j, cv) in cb.chunks_exact(vdim).enumerate() {
        let mut d = 0.0;
        for (&x, &c) in x.iter().zip(cv) {
            let e = x - c;
            d += e * e;
        }
        if d < dmin {
            dmin = d;
            idx = j as i16;
        }
    }
    let j = idx as usize * vdim;
    xq[..vdim].copy_from_slice(&cb[j..j + vdim]);
    idx
}

/// WMSE VQ keeping the ordering: the codevector of `cb` (codevectors of
/// `vdim`) nearest to `x` with the weights `w`, among those that keep the
/// LSP approximation `xa` plus it in order, into `xq`; return its index, 1
/// if none qualifies
fn vqwmse_stbl(
    xq: &mut [Float],
    x: &[Float],
    w: &[Float],
    xa: &[Float],
    cb: &[Float],
    vdim: usize,
) -> i16 {
    let mut dmin = 1.0e30;
    let mut idx = -1;
    for (j, cv) in cb.chunks_exact(vdim).enumerate() {
        // Stability
        let mut xqc = [0.0; LPCO];
        xqc[0] = xa[0] + cv[0];
        let mut stbl = xqc[0] >= 0.0;
        for k in 1..vdim {
            xqc[k] = xa[k] + cv[k];
            if xqc[k] - xqc[k - 1] < 0.0 {
                stbl = false;
            }
        }
        // Distortion
        let mut d = 0.0;
        for k in 0..vdim {
            let a0 = x[k] - cv[k];
            d += w[k] * a0 * a0;
        }
        if stbl && d < dmin {
            dmin = d;
            idx = j as i16;
        }
    }
    if idx == -1 {
        idx = 1;
    }
    let j = idx as usize * vdim;
    xq[..vdim].copy_from_slice(&cb[j..j + vdim]);
    idx
}

/// WMSE VQ: the codevector of `cb` (codevectors of `vdim`) nearest to `x`
/// with the weights `w` into `xq`; return its index, 0 if no distance is
/// below 1e30 (infinite or NaN weights from coincident LSPs)
fn vqwmse(xq: &mut [Float], x: &[Float], w: &[Float], cb: &[Float], vdim: usize) -> i16 {
    let mut dmin = 1.0e30;
    let mut idx = 0;
    for (j, cv) in cb.chunks_exact(vdim).enumerate() {
        let mut d = 0.0;
        for k in 0..vdim {
            let a0 = x[k] - cv[k];
            d += w[k] * a0 * a0;
        }
        if d < dmin {
            dmin = d;
            idx = j as i16;
        }
    }
    let j = idx as usize * vdim;
    xq[..vdim].copy_from_slice(&cb[j..j + vdim]);
    idx
}

// ---- C ABI -----------------------------------------------------------------

/// The C library's `bv32_lspquan`.
///
/// # Safety
///
/// `lspq` and `lsp` must be valid for LPCO elements, `lspidx` for 3 and
/// `lsppm` for LPCO * LSPPORDER.
#[unsafe(export_name = "bv32_lspquan")]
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
            slice_mut(lspidx, 3),
            slice(lsp, n),
            slice_mut(lsppm, n * LSPPORDER as c_int),
        );
    }
}
