//! Ported from the C library's src/floating/bv32/bv32excquan.c: excitation
//! quantization by noise feedback coding.

use super::bv32cnst::{CBSZ, FRSZ, MAXPP1, NVPSSF, SFRSZ, VDIM};
use crate::ffi::{slice, slice_mut};
use crate::floating::common::bvcommon::LPCO;
use crate::floating::common::typedef::Float;
use core::ffi::c_int;

/// The filters of the noise feedback coder
#[derive(Clone, Copy, Debug)]
pub struct Filters<'a> {
    /// Short-term noise feedback filter (LPCO + 1)
    pub h: &'a [Float],
    /// 3-tap pitch predictor
    pub b: &'a [Float],
    /// 1-tap long-term noise feedback filter
    pub beta: Float,
}

/// The filter memories of the noise feedback coder (fields of the encoder
/// state)
#[derive(Debug)]
pub struct Memory<'a> {
    /// Long-term synthesis filter (MAXPP1 + FRSZ)
    pub ltsym: &'a mut [Float],
    /// Long-term noise feedback filter (MAXPP1 + FRSZ)
    pub ltnfm: &'a mut [Float],
    /// Short-term noise feedback filter (LPCO)
    pub stnfm: &'a mut [Float],
}

/// Quantize the excitation of the subframe of prediction residual `d`
/// (SFRSZ) by noise feedback coding with the filters `f` and pitch period
/// `pp` into `qv` (SFRSZ): for each vector the signed codevector of `cb`
/// (CBSZ * VDIM) giving the least noise feedback error, whose indices go
/// into `idx` (NVPSSF; CBSZ added for a negative sign). The filter memories
/// `mem` are updated.
pub fn excquan(
    qv: &mut [Float],
    idx: &mut [i16],
    d: &[Float],
    f: &Filters,
    mem: &mut Memory,
    cb: &[Float],
    pp: usize,
) {
    let (h, b, beta) = (f.h, f.b, f.beta);
    let ltsym = &mut mem.ltsym[..MAXPP1 + FRSZ];
    let ltnfm = &mut mem.ltnfm[..MAXPP1 + FRSZ];
    // The filter memory, oldest first, then the signal: avoids shifting
    let mut buf = [0.0; LPCO + SFRSZ];
    for i in 0..LPCO {
        buf[i] = mem.stnfm[LPCO - 1 - i];
    }

    // The zero-state response of each codevector
    let mut qzsr = [0.0; VDIM * CBSZ];
    for (cv, zsr) in cb[..CBSZ * VDIM]
        .chunks_exact(VDIM)
        .zip(qzsr.chunks_exact_mut(VDIM))
    {
        zsr[0] = cv[0];
        for n in 1..VDIM {
            let mut a0 = cv[n];
            for i in 0..n {
                a0 -= zsr[i] * h[n - i];
            }
            zsr[n] = a0;
        }
    }

    let mut ppv = [0.0; VDIM];
    let mut ltfv = [0.0; VDIM];
    let mut qzir = [0.0; VDIM];
    // Set once: a vector without any candidate keeps the previous sign
    let mut sign: Float = 1.0;
    for (iv, m) in (0..SFRSZ).step_by(VDIM).enumerate() {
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
            let mut a0 = d[n];
            for i in (1..=LPCO).rev() {
                a0 -= buf[n + LPCO - i] * h[i];
            }
            // v[n], less the two long-term filters
            qzir[k] = a0 - ltfv[k];
            a0 -= ppv[k];
            buf[n + LPCO] = a0;
        }

        // The signed codevector minimizing the energy of the error
        let mut emin = 1.0e30;
        let mut jmin = 0;
        for (j, zsr) in qzsr.chunks_exact(VDIM).enumerate() {
            for s in [1.0, -1.0] {
                let mut e2 = 0.0;
                for n in 0..VDIM {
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
        let mut zbuf = [0.0; VDIM];
        for n in 0..VDIM {
            zbuf[n] = sign * cb[jmin * VDIM + n];
        }

        // Update the filter memories
        for k in 0..VDIM {
            let n = m + k;
            let mut a0 = d[n];
            for i in (1..=LPCO).rev() {
                a0 -= buf[n + LPCO - i] * h[i];
            }
            // u[n], then the quantization error q[n]
            let mut a1 = a0 - ltfv[k];
            a1 -= zbuf[k];
            ltnfm[MAXPP1 + n] = a1;
            // The quantized excitation
            qv[n] = zbuf[k] + ppv[k];
            ltsym[MAXPP1 + n] = qv[n];
            // qs[n] = u[n] - qv[n]
            a0 -= qv[n];
            buf[n + LPCO] = a0;
        }
    }

    // The filter memories after the subframe, most recent first
    for i in 0..LPCO {
        mem.stnfm[i] = buf[SFRSZ + LPCO - 1 - i];
    }
    ltnfm.copy_within(SFRSZ..SFRSZ + MAXPP1, 0);
    ltsym.copy_within(SFRSZ..SFRSZ + MAXPP1, 0);
}

// ---- C ABI -----------------------------------------------------------------

/// The C library's `bv32_excquan`.
///
/// # Safety
///
/// `qv` and `d` must be valid for SFRSZ elements, `idx` for NVPSSF, `h` for
/// LPCO + 1, `b` for 3, `ltsym` and `ltnfm` for MAXPP1 + FRSZ, `stnfm` for
/// LPCO, `cb` for CBSZ * VDIM; `pp` from MINPP to MAXPP - 1.
#[unsafe(export_name = "bv32_excquan")]
#[allow(clippy::too_many_arguments)]
pub unsafe extern "C" fn c_excquan(
    qv: *mut Float,
    idx: *mut i16,
    d: *mut Float,
    h: *mut Float,
    b: *mut Float,
    beta: Float,
    ltsym: *mut Float,
    ltnfm: *mut Float,
    stnfm: *mut Float,
    cb: *mut Float,
    pp: c_int,
) {
    unsafe {
        let (lpco, lt) = (LPCO as c_int, (MAXPP1 + FRSZ) as c_int);
        let f = Filters {
            h: slice(h, lpco + 1),
            b: slice(b, 3),
            beta,
        };
        let mut mem = Memory {
            ltsym: slice_mut(ltsym, lt),
            ltnfm: slice_mut(ltnfm, lt),
            stnfm: slice_mut(stnfm, lpco),
        };
        excquan(
            slice_mut(qv, SFRSZ as c_int),
            slice_mut(idx, NVPSSF as c_int),
            slice(d, SFRSZ as c_int),
            &f,
            &mut mem,
            slice(cb, (CBSZ * VDIM) as c_int),
            pp as usize,
        );
    }
}
