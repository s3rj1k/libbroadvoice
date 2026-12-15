//! Ported from the C library's src/floating/bv32/bv32excdec.c: excitation
//! decoding with long-term synthesis.

use super::bv32cnst::{CBSZ, LTMOFF, NSF, NVPSF, SFRSZ, VDIM};
use super::bv32tables::bv32_cccb;
use crate::floating::common::typedef::Float;

/// Decode the excitation of a frame into `ltsymd[LTMOFF..LTMOFF + FRSZ]`
/// through the long-term synthesis filter: the 3-tap pitch predictor `b` at
/// pitch period `pp` (at most MAXPP) on the memory `ltsymd[..LTMOFF]`, plus
/// the vectors `idx` (NVPSF) of the excitation codebook, scaled by the gain
/// `gainq` of their subframe (NSF). Return the energy of the scaled vectors
/// of the last subframe.
pub fn excdec_w_lt_synth(
    ltsymd: &mut [Float],
    idx: &[i16],
    gainq: &[Float],
    b: &[Float],
    pp: usize,
) -> Float {
    let mut e = 0.0;
    let mut out = LTMOFF;
    for (i, idx) in idx[..NVPSF].chunks(SFRSZ / VDIM).enumerate().take(NSF) {
        e = 0.0;
        for &id in idx {
            // The codebook index of the vector, and its sign
            let mut id = id as usize;
            let gain = if id < CBSZ {
                gainq[i]
            } else {
                id -= CBSZ;
                -gainq[i]
            };
            let cv = &bv32_cccb[id * VDIM..(id + 1) * VDIM];
            for &c in cv {
                // Pitch prediction of the sample
                let p = out + 1 - pp;
                let mut a0 = b[0] * ltsymd[p];
                a0 += b[1] * ltsymd[p - 1];
                a0 += b[2] * ltsymd[p - 2];
                // Plus the scaled codevector
                let t = c * gain;
                e += t * t;
                ltsymd[out] = a0 + t;
                out += 1;
            }
        }
    }
    e
}
