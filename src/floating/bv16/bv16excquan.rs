//! Ported from the C library's src/floating/bv16/bv16excquan.c: excitation
//! quantization by noise feedback coding.

use super::bv16cnst::{CBSZ, FRSZ, MAXPP1, NSTORDER, VDIM};
use crate::ffi::{slice, slice_mut};
use crate::floating::common::bvcommon::LPCO;
use crate::floating::common::typedef::Float;
use core::ffi::c_int;

/// The filters of the noise feedback coder
#[derive(Clone, Copy, Debug)]
pub struct Filters<'a> {
    /// Short-term predictor coefficients (LPCO + 1)
    pub aq: &'a [Float],
    /// Short-term noise feedback filter, numerator and denominator
    /// (NSTORDER + 1 each)
    pub fsz: &'a [Float],
    pub fsp: &'a [Float],
    /// 3-tap pitch predictor
    pub b: &'a [Float],
    /// 1-tap long-term noise feedback filter
    pub beta: Float,
}

/// The filter memories of the noise feedback coder (fields of the encoder
/// state)
#[derive(Debug)]
pub struct Memory<'a> {
    /// Short-term synthesis filter (LPCO)
    pub stsym: &'a mut [Float],
    /// Long-term synthesis filter (MAXPP1 + FRSZ)
    pub ltsym: &'a mut [Float],
    /// Long-term noise feedback filter (MAXPP1 + FRSZ)
    pub ltnfm: &'a mut [Float],
    /// Short-term noise feedback filter, zero and pole sections (NSTORDER
    /// each)
    pub stnfz: &'a mut [Float],
    pub stnfp: &'a mut [Float],
}

/// Quantize the excitation of the frame `s` (FRSZ) by noise feedback coding
/// with the filters `f` and pitch period `pp`: for each vector the signed
/// codevector of `cb` (CBSZ * VDIM) giving the least noise feedback error,
/// whose indices go into `idx` (FRSZ / VDIM; CBSZ added for a negative
/// sign). The filter memories `mem` are updated.
pub fn excquan(
    idx: &mut [i16],
    s: &[Float],
    f: &Filters,
    mem: &mut Memory,
    cb: &[Float],
    pp: usize,
) {
    let (aq, fsz, fsp, b, beta) = (f.aq, f.fsz, f.fsp, f.b, f.beta);
    let ltsym = &mut mem.ltsym[..MAXPP1 + FRSZ];
    let ltnfm = &mut mem.ltnfm[..MAXPP1 + FRSZ];
    // The filter memories, oldest first, then the signal: avoids shifting
    let mut buf1 = [0.0; LPCO + FRSZ];
    for i in 0..LPCO {
        buf1[i] = mem.stsym[LPCO - 1 - i];
    }
    let mut buf2 = [0.0; NSTORDER + FRSZ];
    let mut buf3 = [0.0; NSTORDER + FRSZ];
    for i in 0..NSTORDER {
        buf2[i] = mem.stnfz[NSTORDER - 1 - i];
        buf3[i] = mem.stnfp[NSTORDER - 1 - i];
    }

    // The negated zero-state response of each codevector
    let mut qzsr = [0.0; VDIM * CBSZ];
    let mut buf4 = [0.0; VDIM];
    let mut buf5 = [0.0; VDIM];
    let mut buf6 = [0.0; VDIM];
    for (cv, zsr) in cb[..CBSZ * VDIM]
        .chunks_exact(VDIM)
        .zip(qzsr.chunks_exact_mut(VDIM))
    {
        for i in 0..VDIM {
            // Short-term prediction
            let mut a0 = 0.0;
            for n in (1..=i).rev() {
                a0 -= buf4[i - n] * aq[n];
            }
            buf4[i] = a0 + cv[i];
            // Noise feedback filter
            let mut a1 = 0.0;
            for n in (1..=i).rev() {
                a1 += (buf5[i - n] * fsz[n]) - (buf6[i - n] * fsp[n]);
            }
            buf6[i] = a1;
            zsr[i] = cv[i] + a0 + a1;
            buf5[i] = -zsr[i];
        }
    }

    let mut ppv = [0.0; VDIM];
    let mut ltfv = [0.0; VDIM];
    let mut qzir = [0.0; VDIM];
    for (iv, m) in (0..FRSZ).step_by(VDIM).enumerate() {
        // The pitch-predicted vector (independent of the codevector tried,
        // as VDIM is below the minimum pitch period), with and without the
        // long-term noise feedback
        for k in 0..VDIM {
            let p = MAXPP1 + m + k + 1 - pp;
            let mut a1 = b[0] * ltsym[p];
            a1 += b[1] * ltsym[p - 1];
            a1 += b[2] * ltsym[p - 2];
            ppv[k] = a1;
            ltfv[k] = a1 + beta * ltnfm[p - 1];
        }
        // The zero-input response
        for k in 0..VDIM {
            let n = m + k;
            let mut a0 = 0.0;
            for i in (1..=LPCO).rev() {
                a0 -= buf1[n + LPCO - i] * aq[i];
            }
            let mut a1 = 0.0;
            for i in (1..=NSTORDER).rev() {
                a1 += (buf2[n + NSTORDER - i] * fsz[i]) - (buf3[n + NSTORDER - i] * fsp[i]);
            }
            buf3[n + NSTORDER] = a1;
            // v[n], less the two long-term filters
            let mut a2 = s[n] - (a0 + a1);
            qzir[k] = a2 - ltfv[k];
            a0 += ppv[k];
            buf1[n + LPCO] = a0;
            a2 -= ppv[k];
            buf2[n + NSTORDER] = a2;
        }

        // The signed codevector minimizing the energy of the error
        let mut emin = 1e30;
        let mut sign: Float = 0.0;
        let mut jmin = 0;
        for (j, zsr) in qzsr.chunks_exact(VDIM).enumerate() {
            for s in [1.0, -1.0] {
                let mut e2 = 0.0;
                for n in 0..VDIM {
                    // The ZSR is negated
                    let e = if s > 0.0 {
                        qzir[n] - zsr[n]
                    } else {
                        qzir[n] + zsr[n]
                    };
                    e2 += e * e;
                }
                if e2 < emin {
                    jmin = j;
                    emin = e2;
                    sign = s;
                }
            }
        }
        // The sign is the index's top bit
        idx[iv] = (if sign == 1.0 { jmin } else { jmin + CBSZ }) as i16;
        let mut uq = [0.0; VDIM];
        for n in 0..VDIM {
            uq[n] = sign * cb[jmin * VDIM + n];
        }

        // Update the filter memories
        for k in 0..VDIM {
            let n = m + k;
            // Long-term synthesis
            let q = ppv[k] + uq[k];
            ltsym[MAXPP1 + n] = q;
            // Short-term synthesis
            let mut a0 = 0.0;
            for i in (1..=LPCO).rev() {
                a0 -= buf1[n + LPCO - i] * aq[i];
            }
            buf1[n + LPCO] = a0 + q;
            // Short-term pole-zero noise feedback
            let mut a1 = 0.0;
            for i in (1..=NSTORDER).rev() {
                a1 += (buf2[n + NSTORDER - i] * fsz[i]) - (buf3[n + NSTORDER - i] * fsp[i]);
            }
            buf3[n + NSTORDER] = a1;
            let v = s[n] - a0 - a1;
            buf2[n + NSTORDER] = v - q;
            // Long-term noise feedback
            ltnfm[MAXPP1 + n] = v - ltfv[k] - uq[k];
        }
    }

    // The filter memories after the frame, most recent first
    for i in 0..LPCO {
        mem.stsym[i] = buf1[FRSZ + LPCO - 1 - i];
    }
    for i in 0..NSTORDER {
        mem.stnfz[i] = buf2[FRSZ + NSTORDER - 1 - i];
        mem.stnfp[i] = buf3[FRSZ + NSTORDER - 1 - i];
    }
    ltnfm.copy_within(FRSZ..FRSZ + MAXPP1, 0);
    ltsym.copy_within(FRSZ..FRSZ + MAXPP1, 0);
}

// ---- C ABI -----------------------------------------------------------------

/// The C library's `excquan`.
///
/// # Safety
///
/// `idx` must be valid for FRSZ / VDIM elements, `s` for FRSZ, `aq` for
/// LPCO + 1, `fsz` and `fsp` for NSTORDER + 1, `b` for 3, `stsym` for LPCO,
/// `ltsym` and `ltnfm` for MAXPP1 + FRSZ, `stnfz` and `stnfp` for NSTORDER,
/// `cb` for CBSZ * VDIM; `pp` from MINPP to MAXPP - 1.
#[unsafe(export_name = "excquan")]
#[allow(clippy::too_many_arguments)]
pub unsafe extern "C" fn c_excquan(
    idx: *mut i16,
    s: *mut Float,
    aq: *mut Float,
    fsz: *mut Float,
    fsp: *mut Float,
    b: *mut Float,
    beta: Float,
    stsym: *mut Float,
    ltsym: *mut Float,
    ltnfm: *mut Float,
    stnfz: *mut Float,
    stnfp: *mut Float,
    cb: *mut Float,
    pp: c_int,
) {
    unsafe {
        let (lpco, nst, lt) = (LPCO as c_int, NSTORDER as c_int, (MAXPP1 + FRSZ) as c_int);
        let f = Filters {
            aq: slice(aq, lpco + 1),
            fsz: slice(fsz, nst + 1),
            fsp: slice(fsp, nst + 1),
            b: slice(b, 3),
            beta,
        };
        let mut mem = Memory {
            stsym: slice_mut(stsym, lpco),
            ltsym: slice_mut(ltsym, lt),
            ltnfm: slice_mut(ltnfm, lt),
            stnfz: slice_mut(stnfz, nst),
            stnfp: slice_mut(stnfp, nst),
        };
        excquan(
            slice_mut(idx, (FRSZ / VDIM) as c_int),
            slice(s, FRSZ as c_int),
            &f,
            &mut mem,
            slice(cb, (CBSZ * VDIM) as c_int),
            pp as usize,
        );
    }
}
