//! Ported from the C library's src/floating/bv16/bv16lspquan.c: LSP
//! quantization, a two-stage VQ of the MA prediction error.

use super::consts::{LSPECBSZ1, LSPECBSZ2, LSPPORDER};
use super::tables::{LSPECB1, LSPECB2, LSPMEAN, LSPP};
use crate::common::consts::{LPCO, STBLDIM};
use crate::common::stblchck::stblchck;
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
/// `lspidx` (2), with the MA predictor memory `lsppm` (LPCO * LSPPORDER),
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
    vqmse(
        &mut lspeq1,
        &mut lspidx[0],
        &lspe,
        &LSPECB1[..LPCO * LSPECBSZ1],
        LPCO,
    );
    // Second stage, on the first stage's error: signed WMSE VQ that keeps
    // the LSPs ordered
    for i in 0..LPCO {
        d[i] = lspe[i] - lspeq1[i];
    }
    let mut lspa = [0.0; LPCO];
    for i in 0..LPCO {
        lspa[i] = LSPMEAN[i] + elsp[i] + lspeq1[i];
    }
    let mut lspeq2 = [0.0; LPCO];
    svqwmse(
        &mut lspeq2,
        &mut lspidx[1],
        &d,
        &lspa,
        &w,
        &LSPECB2[..LPCO * LSPECBSZ2],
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
pub fn vqmse(xq: &mut [f64], idx: &mut i16, x: &[f64], cb: &[f64], vdim: usize) {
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
    xq: &mut [f64],
    idx: &mut i16,
    x: &[f64],
    xa: &[f64],
    w: &[f64],
    cb: &[f64],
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
        // No codevector kept the LSPs stable (the C library printed a
        // warning): the first one
        *idx = 0;
        sign = 1;
    }
    let j = *idx as usize * vdim;
    for (q, &c) in xq[..vdim].iter_mut().zip(&cb[j..j + vdim]) {
        *q = f64::from(sign) * c;
    }
    if sign < 0 {
        *idx = (2 * cbsz as i16 - 1) - *idx;
    }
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
        let sizes: &[i16] = SIZES16;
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
        for (i, &idx) in lspidx[..SIZES16.len()].iter().enumerate() {
            assert!(idx >= 0, "lspidx[{i}] = {idx}");
        }
        for (i, q) in lspq.iter().enumerate() {
            assert!(q.is_finite(), "lspq[{i}] not finite");
        }
    }

    /// The stages' index ranges (stage 2 has a sign bit: half its codebook)
    const SIZES16: &[i16] = &[128, 128];
}
