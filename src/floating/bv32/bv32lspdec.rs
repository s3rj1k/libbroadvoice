//! Ported from the C library's src/floating/bv32/bv32lspdec.c: LSP decoding,
//! and the LSP predictor update of packet loss concealment.

use super::bv32cnst::{LSPPORDER, SVD1, SVD2};
use super::bv32lspquan::{ma_predict, ma_update};
use super::bv32tables::{bv32_lspecb1, bv32_lspecb21, bv32_lspecb22, bv32_lspmean};
use crate::ffi::{slice, slice_mut};
use crate::floating::common::bvcommon::LPCO;
use crate::floating::common::stblzlsp::stblz_lsp;
use crate::floating::common::typedef::Float;
use core::ffi::c_int;

/// Decode the LSP vector `lspq` (LPCO) of the codebook indices `lspidx` (3)
/// with the MA predictor memory `lsppm` (LPCO * LSPPORDER), which is
/// updated. If the first SVD1 LSPs are out of order (a bit error), the last
/// frame's LSPs `lspq_last` are used instead.
pub fn lspdec(lspq: &mut [Float], lspidx: &[i16], lsppm: &mut [Float], lspq_last: &[Float]) {
    let elsp = ma_predict(lsppm);
    // The two VQ stages, the second one split in two
    let mut lspeq1 = [0.0; LPCO];
    vqdec(&mut lspeq1, lspidx[0], &bv32_lspecb1, LPCO);
    let mut lspeq2 = [0.0; LPCO];
    vqdec(&mut lspeq2[..SVD1], lspidx[1], &bv32_lspecb21, SVD1);
    vqdec(&mut lspeq2[SVD1..], lspidx[2], &bv32_lspecb22, SVD2);
    let mut lspe = [0.0; LPCO];
    for i in 0..LPCO {
        lspe[i] = lspeq1[i] + lspeq2[i];
        lspq[i] = lspe[i] + elsp[i] + bv32_lspmean[i];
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
            lspe[i] = lspq[i] - elsp[i] - bv32_lspmean[i];
        }
    }
    ma_update(lsppm, &lspe);
    // Order the LSPs with minimum spacing to guarantee stability
    stblz_lsp(&mut lspq[..LPCO]);
}

/// Codevector `idx` of `cb` (codevectors of `vdim`) into `xq`
fn vqdec(xq: &mut [Float], idx: i16, cb: &[Float], vdim: usize) {
    let j = idx as usize * vdim;
    xq[..vdim].copy_from_slice(&cb[j..j + vdim]);
}

/// Update the MA predictor memory `lsppm` for a lost frame, whose LSPs are
/// `lspq`
pub fn lspplc(lspq: &[Float], lsppm: &mut [Float]) {
    let elsp = ma_predict(lsppm);
    let mut lspe = [0.0; LPCO];
    for i in 0..LPCO {
        lspe[i] = lspq[i] - bv32_lspmean[i] - elsp[i];
    }
    ma_update(lsppm, &lspe);
}

// ---- C ABI -----------------------------------------------------------------

/// The C library's `bv32_lspdec`.
///
/// # Safety
///
/// `lspq` and `lspq_last` must be valid for LPCO elements, `lspidx` for 3
/// and `lsppm` for LPCO * LSPPORDER.
#[unsafe(export_name = "bv32_lspdec")]
pub unsafe extern "C" fn c_lspdec(
    lspq: *mut Float,
    lspidx: *mut i16,
    lsppm: *mut Float,
    lspq_last: *mut Float,
) {
    unsafe {
        let n = LPCO as c_int;
        lspdec(
            slice_mut(lspq, n),
            slice(lspidx, 3),
            slice_mut(lsppm, n * LSPPORDER as c_int),
            slice(lspq_last, n),
        );
    }
}

/// The C library's `bv32_lspplc`.
///
/// # Safety
///
/// `lspq` must be valid for LPCO elements, `lsppm` for LPCO * LSPPORDER.
#[unsafe(export_name = "bv32_lspplc")]
pub unsafe extern "C" fn c_lspplc(lspq: *mut Float, lsppm: *mut Float) {
    unsafe {
        let n = LPCO as c_int;
        lspplc(slice(lspq, n), slice_mut(lsppm, n * LSPPORDER as c_int));
    }
}

#[cfg(test)]
mod tests {
    use super::super::bv32lspquan::lspquan;
    use super::*;

    #[test]
    fn decoder_follows_the_encoder() {
        let mut pm_e = [0.0; LPCO * LSPPORDER];
        let mut pm_d = [0.0; LPCO * LSPPORDER];
        let last = [0.5; LPCO];
        for f in 0..40 {
            // Ordered LSPs that move from frame to frame
            let lsp: Vec<Float> = (0..LPCO)
                .map(|i| {
                    (i as Float + 1.0 + 0.3 * ((f * 5 + i * 3) % 7) as Float / 7.0)
                        / (LPCO as Float + 2.0)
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
        let lspq: Vec<Float> = (0..LPCO).map(|i| (i + 1) as Float / 10.0).collect();
        lspplc(&lspq, &mut pm);
        for i in 0..LPCO {
            assert_eq!(pm[i * LSPPORDER], lspq[i] - bv32_lspmean[i]);
        }
    }
}
