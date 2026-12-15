//! Ported from the C library's src/floating/bv32/bv32lspdec.c: LSP decoding,
//! and the LSP predictor update of packet loss concealment.

use super::consts::{SVD1, SVD2};
use super::lspquan::{ma_predict, ma_update};
use super::tables::{LSPECB1, LSPECB21, LSPECB22, LSPMEAN};
use crate::common::consts::LPCO;
use crate::common::stblzlsp::stblz_lsp;

/// Decode the LSP vector `lspq` (LPCO) of the codebook indices `lspidx` (3)
/// with the MA predictor memory `lsppm` (LPCO * LSPPORDER), which is
/// updated. If the first SVD1 LSPs are out of order (a bit error), the last
/// frame's LSPs `lspq_last` are used instead.
pub fn lspdec(lspq: &mut [f64], lspidx: &[i16], lsppm: &mut [f64], lspq_last: &[f64]) {
    let elsp = ma_predict(lsppm);
    // The two VQ stages, the second one split in two
    let mut lspeq1 = [0.0; LPCO];
    vqdec(&mut lspeq1, lspidx[0], &LSPECB1, LPCO);
    let mut lspeq2 = [0.0; LPCO];
    vqdec(&mut lspeq2[..SVD1], lspidx[1], &LSPECB21, SVD1);
    vqdec(&mut lspeq2[SVD1..], lspidx[2], &LSPECB22, SVD2);
    let mut lspe = [0.0; LPCO];
    for i in 0..LPCO {
        lspe[i] = lspeq1[i] + lspeq2[i];
        lspq[i] = lspe[i] + elsp[i] + LSPMEAN[i];
    }
    // Detect bit errors from the ordering of the first LSPs
    let mut disordered = lspq[0] < 0.0;
    for i in 1..SVD1 {
        if lspq[i] - lspq[i - 1] < 0.0 {
            disordered = true;
        }
    }
    if disordered {
        // Use the last frame's LSPs
        for i in 0..LPCO {
            lspq[i] = lspq_last[i];
            lspe[i] = lspq[i] - elsp[i] - LSPMEAN[i];
        }
    }
    ma_update(lsppm, &lspe);
    // Order the LSPs with minimum spacing to guarantee stability
    stblz_lsp(&mut lspq[..LPCO]);
}

/// Codevector `idx` of `cb` (codevectors of `vdim`) into `xq`
fn vqdec(xq: &mut [f64], idx: i16, cb: &[f64], vdim: usize) {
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
            let mut idx = [0i16; 3];
            lspquan(&mut lspq_e, &mut idx, &lsp, &mut pm_e);

            lspdec(&mut lspq_d, &idx, &mut pm_d, &last);
            assert_eq!(lspq_d, lspq_e, "frame {f}");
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
