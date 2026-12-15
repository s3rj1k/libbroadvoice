//! Ported from the C library's src/floating/bv16/bv16lspdec.c: LSP decoding,
//! and the LSP predictor update of packet loss concealment.

use super::consts::{LSPECBSZ1, LSPECBSZ2};
use super::lspquan::{ma_predict, ma_update};
use super::tables::{LSPECB1, LSPECB2, LSPMEAN};
use crate::common::consts::{LPCO, STBLDIM};
use crate::common::stblchck::stblchck;
use crate::common::stblzlsp::stblz_lsp;

/// Decode the LSP vector `lspq` (LPCO) of the codebook indices `lspidx` (2)
/// with the MA predictor memory `lsppm` (LPCO * LSPPORDER), which is
/// updated. If the first LSPs are out of order (a bit error), the last
/// frame's LSPs `lspq_last` are used instead.
///
/// A second stage index for a negated codevector is turned into the
/// codevector's index in `lspidx[1]`, as in C.
pub fn lspdec(lspq: &mut [f64], lspidx: &mut [i16], lsppm: &mut [f64], lspq_last: &[f64]) {
    let elsp = ma_predict(lsppm);
    // The two VQ stages; the second one is signed
    let mut lspeq1 = [0.0; LPCO];
    vqdec(&mut lspeq1, lspidx[0], &LSPECB1[..LPCO * LSPECBSZ1], LPCO);
    let sign: i32 = if lspidx[1] >= LSPECBSZ2 as i16 {
        lspidx[1] = (2 * LSPECBSZ2 as i16 - 1) - lspidx[1];
        -1
    } else {
        1
    };
    let mut lspeq2 = [0.0; LPCO];
    vqdec(&mut lspeq2, lspidx[1], &LSPECB2[..LPCO * LSPECBSZ2], LPCO);
    let mut lspe = [0.0; LPCO];
    for i in 0..LPCO {
        lspe[i] = lspeq1[i] + f64::from(sign) * lspeq2[i];
    }
    // Detect bit errors from the ordering of the first LSPs
    for i in 0..STBLDIM {
        lspq[i] = lspe[i] + elsp[i] + LSPMEAN[i];
    }
    if !stblchck(&lspq[..STBLDIM]) {
        // Use the last frame's LSPs
        for i in 0..LPCO {
            lspq[i] = lspq_last[i];
            lspe[i] = lspq[i] - elsp[i] - LSPMEAN[i];
        }
    } else {
        for i in STBLDIM..LPCO {
            lspq[i] = lspe[i] + elsp[i] + LSPMEAN[i];
        }
    }
    ma_update(lsppm, &lspe);
    // Order the LSPs to guarantee a stable LPC filter
    stblz_lsp(&mut lspq[..LPCO]);
}

/// Codevector `idx` of `cb` (codevectors of `vdim`) into `xq`
pub fn vqdec(xq: &mut [f64], idx: i16, cb: &[f64], vdim: usize) {
    let j = idx as usize * vdim;
    xq[..vdim].copy_from_slice(&cb[j..j + vdim]);
}

/// Update the MA predictor memory `lsppm` for a lost frame, whose LSPs are
/// `lspq`
pub fn lspplc(lspq: &[f64], lsppm: &mut [f64]) {
    let elsp = ma_predict(lsppm);
    let mut lspe = [0.0; LPCO];
    for i in 0..LPCO {
        lspe[i] = lspq[i] - LSPMEAN[i] - elsp[i];
    }
    ma_update(lsppm, &lspe);
}

// ---- C ABI -----------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::super::consts::LSPPORDER;
    use super::super::lspquan::lspquan;
    use super::*;

    #[test]
    fn decoder_follows_the_encoder() {
        let mut pm_e = [0.0; LPCO * LSPPORDER];
        let mut pm_d = [0.0; LPCO * LSPPORDER];
        let last = [0.5; LPCO];
        for f in 0..40 {
            // Ordered LSPs that move from frame to frame
            let lsp: Vec<f64> = (0..LPCO)
                .map(|i| {
                    (i as f64 + 1.0 + 0.3 * ((f * 5 + i * 3) % 7) as f64 / 7.0)
                        / (LPCO as f64 + 2.0)
                })
                .collect();
            let (mut lspq_e, mut lspq_d) = ([0.0; LPCO], [0.0; LPCO]);
            let mut idx = [0i16; 2];
            lspquan(&mut lspq_e, &mut idx, &lsp, &mut pm_e);
            let mut idx_d = idx;
            lspdec(&mut lspq_d, &mut idx_d, &mut pm_d, &last);
            // The encoder sums the LSPs as mean + elsp + stage 1 + stage 2, the
            // decoder as stage 1 + stage 2 + elsp + mean (as in C)
            for i in 0..LPCO {
                assert!(
                    (lspq_d[i] - lspq_e[i]).abs() < 1e-12,
                    "frame {f}: {lspq_d:?} vs {lspq_e:?}"
                );
            }
            assert_eq!(pm_d, pm_e, "frame {f}");
            // Close to the input
            for i in 0..LPCO {
                assert!(
                    (lspq_e[i] - lsp[i]).abs() < 0.05,
                    "frame {f}: {lspq_e:?} vs {lsp:?}"
                );
            }
        }
    }

    #[test]
    fn plc_feeds_the_lsps_back_into_the_predictor() {
        let mut pm = [0.0; LPCO * LSPPORDER];
        let lspq: Vec<f64> = (0..LPCO).map(|i| (i + 1) as f64 / 10.0).collect();
        lspplc(&lspq, &mut pm);
        for i in 0..LPCO {
            assert_eq!(pm[i * LSPPORDER], lspq[i] - LSPMEAN[i]);
        }
    }
}
