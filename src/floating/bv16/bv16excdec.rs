//! Ported from the C library's src/floating/bv16/bv16excdec.c: excitation
//! decoding with long-term synthesis.

use super::bv16cnst::{CBSZ, FRSZ, LTMOFF, VDIM};
use crate::ffi::{slice, slice_mut};
use crate::floating::common::typedef::Float;

/// Decode the excitation of a frame into `ltsym[LTMOFF..LTMOFF + FRSZ]`
/// through the long-term synthesis filter: the 3-tap pitch predictor `b` at
/// pitch period `pp` (at most MAXPP) on the memory `ltsym[..LTMOFF]`, plus
/// the vectors `idx` (FRSZ / VDIM) of the codebook `cb` scaled by the gain
/// `gainq`. Return the energy of the scaled vectors.
pub fn excdec_w_lt_synth(
    ltsym: &mut [Float],
    idx: &[i16],
    gainq: Float,
    b: &[Float],
    pp: usize,
    cb: &[Float],
) -> Float {
    let mut e = 0.0;
    let mut out = LTMOFF;
    for &id in &idx[..FRSZ / VDIM] {
        // The codebook index of the vector, and its sign
        let mut id = id as usize;
        let gain = if id < CBSZ {
            gainq
        } else {
            id -= CBSZ;
            -gainq
        };
        let cv = &cb[id * VDIM..(id + 1) * VDIM];
        for &c in cv {
            // Pitch prediction of the sample
            let p = out + 1 - pp;
            let mut a0 = b[0] * ltsym[p];
            a0 += b[1] * ltsym[p - 1];
            a0 += b[2] * ltsym[p - 2];
            // Plus the scaled codevector
            let t = c * gain;
            e += t * t;
            ltsym[out] = a0 + t;
            out += 1;
        }
    }
    e
}

// ---- C ABI -----------------------------------------------------------------

/// The C library's `excdec_w_LT_synth`.
///
/// # Safety
///
/// `ltsym` must be valid for LTMOFF + FRSZ elements, `idx` for FRSZ / VDIM,
/// `b` for 3, `cb` for CBSZ * VDIM, and `ee` for one; `pp` at most MAXPP.
#[unsafe(export_name = "excdec_w_LT_synth")]
pub unsafe extern "C" fn c_excdec_w_lt_synth(
    ltsym: *mut Float,
    idx: *mut i16,
    gainq: Float,
    b: *mut Float,
    pp: i16,
    cb: *const Float,
    ee: *mut Float,
) {
    unsafe {
        *ee = excdec_w_lt_synth(
            slice_mut(ltsym, (LTMOFF + FRSZ) as i32),
            slice(idx, (FRSZ / VDIM) as i32),
            gainq,
            slice(b, 3),
            pp as usize,
            slice(cb, (CBSZ * VDIM) as i32),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::floating::bv16::bv16tables::bv16_cccb;

    #[test]
    fn scaled_codevectors_without_pitch_prediction() {
        let mut ltsym = [7.0; LTMOFF + FRSZ];
        let idx: Vec<i16> = (0..(FRSZ / VDIM) as i16).map(|i| i * 3 % 32).collect();
        let e = excdec_w_lt_synth(&mut ltsym, &idx, 2.0, &[0.0; 3], 40, &bv16_cccb);
        let mut want_e = 0.0;
        for (v, &id) in idx.iter().enumerate() {
            let (id, g) = if (id as usize) < CBSZ {
                (id as usize, 2.0)
            } else {
                (id as usize - CBSZ, -2.0)
            };
            for n in 0..VDIM {
                let t = bv16_cccb[id * VDIM + n] * g;
                want_e += t * t;
                assert_eq!(ltsym[LTMOFF + v * VDIM + n], 0.0 + t);
            }
        }
        assert_eq!(e, want_e);
        assert!(ltsym[..LTMOFF].iter().all(|&v| v == 7.0));
    }

    #[test]
    fn pitch_prediction_repeats_the_memory() {
        // With b = (0, 1, 0) and zero gain, each sample repeats the one pp
        // samples earlier
        let mut ltsym: Vec<Float> = (0..LTMOFF + FRSZ).map(|n| n as Float).collect();
        let idx = [0i16; FRSZ / VDIM];
        excdec_w_lt_synth(&mut ltsym, &idx, 0.0, &[0.0, 1.0, 0.0], 20, &bv16_cccb);
        for n in LTMOFF..LTMOFF + FRSZ {
            assert_eq!(ltsym[n], ltsym[n - 20]);
        }
    }
}
