//! Ported from the C library's src/floating/bv16/bv16lspdec.c: LSP decoding,
//! and the LSP predictor update of packet loss concealment.

use super::bv16cnst::{LSPECBSZ1, LSPECBSZ2, LSPPORDER};
use super::bv16lspquan::{ma_predict, ma_update};
use super::bv16tables::{bv16_lspecb1, bv16_lspecb2, bv16_lspmean};
use crate::ffi::{slice, slice_mut};
use crate::floating::common::bvcommon::{LPCO, STBLDIM};
use crate::floating::common::stblchck::stblchck;
use crate::floating::common::stblzlsp::stblz_lsp;
use crate::floating::common::typedef::Float;
use core::ffi::c_int;

/// Decode the LSP vector `lspq` (LPCO) of the codebook indices `lspidx` (2)
/// with the MA predictor memory `lsppm` (LPCO * LSPPORDER), which is
/// updated. If the first LSPs are out of order (a bit error), the last
/// frame's LSPs `lspq_last` are used instead.
///
/// A second stage index for a negated codevector is turned into the
/// codevector's index in `lspidx[1]`, as in C.
pub fn lspdec(lspq: &mut [Float], lspidx: &mut [i16], lsppm: &mut [Float], lspq_last: &[Float]) {
    let elsp = ma_predict(lsppm);
    // The two VQ stages; the second one is signed
    let mut lspeq1 = [0.0; LPCO];
    vqdec(
        &mut lspeq1,
        lspidx[0],
        &bv16_lspecb1[..LPCO * LSPECBSZ1],
        LPCO,
    );
    let sign: c_int = if lspidx[1] >= LSPECBSZ2 as i16 {
        lspidx[1] = (2 * LSPECBSZ2 as i16 - 1) - lspidx[1];
        -1
    } else {
        1
    };
    let mut lspeq2 = [0.0; LPCO];
    vqdec(
        &mut lspeq2,
        lspidx[1],
        &bv16_lspecb2[..LPCO * LSPECBSZ2],
        LPCO,
    );
    let mut lspe = [0.0; LPCO];
    for i in 0..LPCO {
        lspe[i] = lspeq1[i] + Float::from(sign) * lspeq2[i];
    }
    // Detect bit errors from the ordering of the first LSPs
    for i in 0..STBLDIM {
        lspq[i] = lspe[i] + elsp[i] + bv16_lspmean[i];
    }
    if !stblchck(&lspq[..STBLDIM]) {
        // Use the last frame's LSPs
        for i in 0..LPCO {
            lspq[i] = lspq_last[i];
            lspe[i] = lspq[i] - elsp[i] - bv16_lspmean[i];
        }
    } else {
        for i in STBLDIM..LPCO {
            lspq[i] = lspe[i] + elsp[i] + bv16_lspmean[i];
        }
    }
    ma_update(lsppm, &lspe);
    // Order the LSPs to guarantee a stable LPC filter
    stblz_lsp(&mut lspq[..LPCO]);
}

/// Codevector `idx` of `cb` (codevectors of `vdim`) into `xq`
pub fn vqdec(xq: &mut [Float], idx: i16, cb: &[Float], vdim: usize) {
    let j = idx as usize * vdim;
    xq[..vdim].copy_from_slice(&cb[j..j + vdim]);
}

/// Update the MA predictor memory `lsppm` for a lost frame, whose LSPs are
/// `lspq`
pub fn lspplc(lspq: &[Float], lsppm: &mut [Float]) {
    let elsp = ma_predict(lsppm);
    let mut lspe = [0.0; LPCO];
    for i in 0..LPCO {
        lspe[i] = lspq[i] - bv16_lspmean[i] - elsp[i];
    }
    ma_update(lsppm, &lspe);
}

// ---- C ABI -----------------------------------------------------------------

/// The C library's `lspdec`.
///
/// # Safety
///
/// `lspq` and `lspq_last` must be valid for LPCO elements, `lspidx` for 2
/// and `lsppm` for LPCO * LSPPORDER.
#[unsafe(export_name = "lspdec")]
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
            slice_mut(lspidx, 2),
            slice_mut(lsppm, n * LSPPORDER as c_int),
            slice(lspq_last, n),
        );
    }
}

/// The C library's `vqdec`.
///
/// # Safety
///
/// `xq` must be valid for `vdim` elements and `cb` for `(idx + 1) * vdim`
/// (`cbsz` is not used, as in C).
#[unsafe(export_name = "vqdec")]
pub unsafe extern "C" fn c_vqdec(
    xq: *mut Float,
    idx: i16,
    cb: *const Float,
    vdim: c_int,
    _cbsz: c_int,
) {
    unsafe {
        vqdec(
            slice_mut(xq, vdim),
            idx,
            slice(cb, (c_int::from(idx) + 1) * vdim),
            vdim as usize,
        );
    }
}

/// The C library's `lspplc`.
///
/// # Safety
///
/// `lspq` must be valid for LPCO elements, `lsppm` for LPCO * LSPPORDER.
#[unsafe(export_name = "lspplc")]
pub unsafe extern "C" fn c_lspplc(lspq: *mut Float, lsppm: *mut Float) {
    unsafe {
        let n = LPCO as c_int;
        lspplc(slice(lspq, n), slice_mut(lsppm, n * LSPPORDER as c_int));
    }
}

#[cfg(test)]
mod tests {
    use super::super::bv16lspquan::lspquan;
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
        let lspq: Vec<Float> = (0..LPCO).map(|i| (i + 1) as Float / 10.0).collect();
        lspplc(&lspq, &mut pm);
        for i in 0..LPCO {
            assert_eq!(pm[i * LSPPORDER], lspq[i] - bv16_lspmean[i]);
        }
    }
}
