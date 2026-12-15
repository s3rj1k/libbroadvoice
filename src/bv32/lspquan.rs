//! Ported from the C library's src/floating/bv32/bv32lspquan.c: LSP
//! quantization, a two-stage VQ of the MA prediction error with a split second
//! stage.

use super::consts::{LSPECBSZ1, LSPECBSZ21, LSPECBSZ22, LSPPORDER, SVD1, SVD2};
use super::tables::{LSPECB1, LSPECB21, LSPECB22, LSPMEAN, LSPP};
use crate::common::consts::LPCO;
use crate::common::stblzlsp::stblz_lsp;

/// The MA-predicted LSP vector (less the mean) from the predictor memory
/// `lsppm` (LPCO rows of LSPPORDER)
pub(crate) fn ma_predict(lsppm: &[f64]) -> [f64; LPCO] {
    let mut elsp = [0.0; LPCO];
    for (i, e) in elsp.iter_mut().enumerate() {
        let row = i * LSPPORDER..(i + 1) * LSPPORDER;
        let mut a0 = 0.0;
        for (&p, &m) in LSPP[row.clone()].iter().zip(&lsppm[row]) {
            a0 += p * m;
        }
        *e = a0;
    }
    elsp
}

/// Push the quantized prediction error `lspe` into the predictor memory
/// `lsppm`: each row shifts by one, its newest value first
pub(crate) fn ma_update(lsppm: &mut [f64], lspe: &[f64; LPCO]) {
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
pub fn lspquan(lspq: &mut [f64], lspidx: &mut [i16], lsp: &[f64], lsppm: &mut [f64]) {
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
        lspe[i] = lsp[i] - LSPMEAN[i] - elsp[i];
    }
    // First stage: MSE VQ
    let mut lspeq1 = [0.0; LPCO];
    lspidx[0] = vqmse(
        &mut lspeq1,
        lspidx[0],
        &lspe,
        &LSPECB1[..LPCO * LSPECBSZ1],
        LPCO,
    );
    // Second stage, on the first stage's error, split in two: WMSE VQ that
    // keeps the first LSPs ordered, then WMSE VQ
    for i in 0..LPCO {
        d[i] = lspe[i] - lspeq1[i];
    }
    let mut lspa = [0.0; SVD1];
    for i in 0..SVD1 {
        lspa[i] = LSPMEAN[i] + elsp[i] + lspeq1[i];
    }
    let mut lspeq2 = [0.0; LPCO];
    let (q21, q22) = lspeq2.split_at_mut(SVD1);
    lspidx[1] = vqwmse_stbl(q21, &d, &w, &lspa, &LSPECB21[..SVD1 * LSPECBSZ21], SVD1);
    lspidx[2] = vqwmse(
        q22,
        &d[SVD1..],
        &w[SVD1..],
        &LSPECB22[..SVD2 * LSPECBSZ22],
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
        lspq[i] = lspe[i] + elsp[i] + LSPMEAN[i];
    }
    stblz_lsp(&mut lspq[..LPCO]);
}

/// MSE VQ: the codevector of `cb` (codevectors of `vdim`) nearest to `x`
/// into `xq`; return its index, or `idx` if none is nearer than 1e30 (a NaN
/// input)
fn vqmse(xq: &mut [f64], mut idx: i16, x: &[f64], cb: &[f64], vdim: usize) -> i16 {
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
fn vqwmse_stbl(xq: &mut [f64], x: &[f64], w: &[f64], xa: &[f64], cb: &[f64], vdim: usize) -> i16 {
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
fn vqwmse(xq: &mut [f64], x: &[f64], w: &[f64], cb: &[f64], vdim: usize) -> i16 {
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

#[cfg(test)]
mod tests {
    // From the C library's tests/test_lspquan.c and tests/test_faults.c

    use super::*;
    use crate::common::consts::LPCO;

    const IDX_SENTINEL: i16 = -12345;

    /// One adjacent pair of LSPs (`Some(k)`: lsp[k] == lsp[k + 1]), or all of
    /// them (`None`), made coincident, which makes some of the weights infinite
    fn coincident_lsps(dup: Option<usize>) {
        // Codebook sizes from the bit allocation in bitpack.rs
        let sizes: &[i16] = SIZES32;
        // A normal, evenly spread LSP vector...
        let mut lsp: [f64; LPCO] = core::array::from_fn(|i| (i + 1) as f64 / (LPCO + 1) as f64);
        // ...with one adjacent pair (or everything) made coincident
        match dup {
            None => lsp = [0.5; LPCO],
            Some(k) => lsp[k + 1] = lsp[k],
        }
        let mut lsppm = [0.0; LPCO * LSPPORDER];
        let mut lspq = [0.0; LPCO];
        // A sentinel exposes an index that was never written
        let mut lspidx = [IDX_SENTINEL; 3];
        lspquan(&mut lspq, &mut lspidx, &lsp, &mut lsppm);
        for (i, &size) in sizes.iter().enumerate() {
            assert_ne!(
                lspidx[i], IDX_SENTINEL,
                "{dup:?}: stage {i} chose no codevector"
            );
            assert!(
                (0..size).contains(&lspidx[i]),
                "{dup:?}: stage {i} index {} outside [0, {size})",
                lspidx[i]
            );
        }
        for (i, q) in lspq.iter().enumerate() {
            assert!(q.is_finite(), "{dup:?}: quantized lsp[{i}] is not finite");
        }
    }

    #[test]
    fn coincident_lsps_give_valid_indices() {
        for dup in (0..LPCO - 1).map(Some).chain([None]) {
            coincident_lsps(dup);
        }
    }

    /// A corrupted predictor state leaves no stable codevector to choose: the
    /// quantizer must fall back to a fixed index instead of failing
    #[test]
    fn no_stable_codevector() {
        // Ordered LSPs (so the weights stay finite), with a wildly wrong
        // predictor memory: every candidate the quantizer can build is unstable
        let lsp: [f64; LPCO] = core::array::from_fn(|i| 0.05 + 0.1 * i as f64);
        let mut lsppm = [-100.0; LPCO * LSPPORDER];
        let mut lspq = [0.0; LPCO];
        let mut lspidx = [-1i16; 3];
        lspquan(&mut lspq, &mut lspidx, &lsp, &mut lsppm);
        for (i, &idx) in lspidx[..SIZES32.len()].iter().enumerate() {
            assert!(idx >= 0, "lspidx[{i}] = {idx}");
        }
        for (i, q) in lspq.iter().enumerate() {
            assert!(q.is_finite(), "lspq[{i}] not finite");
        }
    }

    /// The stages' index ranges
    const SIZES32: &[i16] = &[128, 32, 32];
}
