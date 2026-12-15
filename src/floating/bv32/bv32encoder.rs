//! Ported from the C library's src/floating/bv32/bv32encoder.c: the BV32
//! encoder.

use super::bv32cnst::{
    CBSZ, DFO, FRSZ, HPO, LGPORDER, LSPPORDER, LTWFL, LX, MAXPP1, MINE, MINPP, NSF, NVPSSF, SFRSZ,
    TMINE, VDIM, WINSZ, XDOFF, XOFF,
};
use super::bv32coarse_pitch::coarsepitch;
use super::bv32excquan::{Filters, Memory, excquan};
use super::bv32fine_pitch::refinepitch;
use super::bv32gainquan::gainquan;
use super::bv32levelest::{Level, estlevel};
use super::bv32lspquan::lspquan;
use super::bv32ptquan::pitchtapquan;
use super::bv32tables::{bv32_cccb, bv32_hpfa, bv32_hpfb, bv32_sstwin, bv32_winl};
use crate::bitpack32::{Bv32BitStream, FRAME_BYTES, bitpack};
use crate::ffi::{malloc, slice, slice_mut};
use crate::floating::common::a2lsp::a2lsp;
use crate::floating::common::allpole::{apfilter, apfilter_in_place};
use crate::floating::common::allzero::{azfilter, azfilter_in_place};
use crate::floating::common::autocor::autocor;
use crate::floating::common::bvcommon::LPCO;
use crate::floating::common::cmtables::{STWAL, bwel};
use crate::floating::common::levdur::levinson;
use crate::floating::common::lsp2a::lsp2a;
use crate::floating::common::typedef::Float;
use crate::math::ln;
use core::ffi::c_int;
use core::ptr;

/// The BV32 encoder state (the C library's `bv32_encode_state_t`, with its
/// layout)
#[repr(C)]
#[derive(Clone, Debug)]
pub struct Bv32EncodeState {
    /// 8 kHz signal memory
    pub x: [Float; XOFF],
    /// Memory of the decimated weighted signal
    pub xwd: [Float; XDOFF],
    /// Quantized short-term prediction error
    pub dq: [Float; XOFF],
    /// Decimation filter memory
    pub dfm: [Float; DFO],
    /// Short-term prediction error filter memory
    pub stpem: [Float; LPCO],
    /// Short-term weighting all-pole filter memory
    pub stwpm: [Float; LPCO],
    /// Short-term noise feedback filter memory
    pub stnfm: [Float; LPCO],
    /// Short-term synthesis filter memory
    pub stsym: [Float; LPCO],
    /// Long-term synthesis filter memory
    pub ltsym: [Float; MAXPP1 + FRSZ],
    /// Long-term noise feedback filter memory
    pub ltnfm: [Float; MAXPP1 + FRSZ],
    pub lsplast: [Float; LPCO],
    /// LSP predictor memory
    pub lsppm: [Float; LPCO * LSPPORDER],
    /// Log-gain predictor memory
    pub lgpm: [Float; LGPORDER],
    /// High-pass filter memory, zero and pole sections
    pub hpfzm: [Float; HPO],
    pub hpfpm: [Float; HPO],
    pub prevlg: [Float; 2],
    /// Level estimation
    pub lev: Level,
    /// The previous frame's coarse pitch period
    pub cpplast: c_int,
    /// The previous frame's LPC coefficients
    pub allast: [Float; LPCO + 1],
}

impl Default for Bv32EncodeState {
    fn default() -> Self {
        Self::new()
    }
}

impl Bv32EncodeState {
    /// A new encoder state
    pub fn new() -> Self {
        let mut lsplast = [0.0; LPCO];
        for (k, l) in lsplast.iter_mut().enumerate() {
            *l = (k + 1) as Float / (LPCO + 1) as Float;
        }
        let mut allast = [0.0; LPCO + 1];
        allast[0] = 1.0;
        Bv32EncodeState {
            x: [0.0; XOFF],
            xwd: [0.0; XDOFF],
            dq: [0.0; XOFF],
            dfm: [0.0; DFO],
            stpem: [0.0; LPCO],
            stwpm: [0.0; LPCO],
            stnfm: [0.0; LPCO],
            stsym: [0.0; LPCO],
            ltsym: [0.0; MAXPP1 + FRSZ],
            ltnfm: [0.0; MAXPP1 + FRSZ],
            lsplast,
            lsppm: [0.0; LPCO * LSPPORDER],
            lgpm: [0.0; LGPORDER],
            hpfzm: [0.0; HPO],
            hpfpm: [0.0; HPO],
            prevlg: [MINE; 2],
            lev: Level {
                lmax: -100.0,
                lmin: 100.0,
                lmean: 8.0,
                x1: 13.5,
                level: 13.5,
            },
            cpplast: 12 * super::bv32cnst::CPP_SCALE,
            allast,
        }
    }

    /// Encode the whole frames (FRSZ samples) of `amp` into `out`
    /// (FRAME_BYTES per frame); return the number of bytes written
    pub fn encode(&mut self, out: &mut [u8], amp: &[i16]) -> usize {
        let mut outlen = 0;
        for (amp, out) in amp
            .chunks_exact(FRSZ)
            .zip(out.chunks_exact_mut(FRAME_BYTES))
        {
            outlen += self.encode_frame(out, amp);
        }
        outlen
    }

    fn encode_frame(&mut self, out: &mut [u8], amp: &[i16]) -> usize {
        let mut bs = Bv32BitStream::default();
        // The signal after its memory, high-pass filtered
        let mut x = [0.0; LX];
        x[..XOFF].copy_from_slice(&self.x);
        for (x, &a) in x[XOFF..].iter_mut().zip(amp) {
            *x = Float::from(a);
        }
        azfilter_in_place(&bv32_hpfb, &mut x[XOFF..], &mut self.hpfzm, true);
        apfilter_in_place(&bv32_hpfa, &mut x[XOFF..], &mut self.hpfpm, true);
        self.x.copy_from_slice(&x[FRSZ..FRSZ + XOFF]);

        // LPC analysis with an asymmetrical window, bandwidth expanded
        let mut r = [0.0; LPCO + 1];
        autocor(&mut r, &x[LX - WINSZ..], &bv32_winl);
        for (r, &w) in r.iter_mut().zip(&bv32_sstwin) {
            *r *= w; // spectral smoothing
        }
        let mut a = [0.0; LPCO + 1];
        levinson(&r, &mut a, &mut self.allast);
        for (a, &b) in a.iter_mut().zip(&bwel) {
            *a *= b;
        }
        // Spectral quantization, through LSPs
        let mut lsp = [0.0; LPCO];
        a2lsp(&a, &mut lsp, &mut self.lsplast);
        let mut lspq = [0.0; LPCO];
        lspquan(&mut lspq, &mut bs.lspidx, &lsp, &mut self.lsppm);
        lsp2a(&lspq, &mut a);

        // The LPC prediction residual; the weighted LPC filter is the noise
        // feedback filter and gives the perceptually weighted signal
        let mut dq = [0.0; LX];
        dq[..XOFF].copy_from_slice(&self.dq);
        azfilter(&a, &x[XOFF..], &mut dq[XOFF..], &mut self.stpem, true);
        let mut aw = [0.0; LPCO + 1];
        for i in 0..=LPCO {
            aw[i] = STWAL[i] * a[i];
        }
        let mut xw = [0.0; FRSZ];
        apfilter(&aw, &dq[XOFF..], &mut xw, &mut self.stwpm, true);

        // The pitch period: coarse on the decimated signal, then refined,
        // with the single-tap predictor gain
        let cpp = coarsepitch(&xw, &mut self.xwd, &mut self.dfm, self.cpplast);
        self.cpplast = cpp;
        let (pp, ppt) = refinepitch(&dq, cpp);
        bs.ppidx = (pp - MINPP) as i16;
        // The 3 pitch taps with the least residual energy
        let mut bq = [0.0; 3];
        bs.bqidx = pitchtapquan(&dq, pp, &mut bq) as i16;
        // The long-term noise feedback filter
        let beta = if ppt > 1.0 {
            LTWFL
        } else if ppt < 0.0 {
            0.0
        } else {
            LTWFL * ppt
        };

        // The excitation of each subframe
        for issf in 0..NSF {
            let sf = XOFF + issf * SFRSZ;
            // The pitch prediction residual's energy
            let mut ee = 0.0;
            for i in 0..SFRSZ {
                let d = sf + i + 1 - pp;
                let e = dq[sf + i] - bq[0] * dq[d] - bq[1] * dq[d - 1] - bq[2] * dq[d - 2];
                ee += e * e;
            }
            // Log-gain quantization and level estimation
            let lg = if ee < TMINE {
                MINE
            } else {
                ln(ee / SFRSZ as Float) / ln(2.0)
            };
            let (gidx, gainq) = gainquan(lg, &mut self.lgpm, &mut self.prevlg, self.lev.level);
            bs.gidx[issf] = gidx as i16;
            estlevel(self.prevlg[0], &mut self.lev);
            // Noise feedback coding with the scaled codebook
            let mut cbs = [0.0; VDIM * CBSZ];
            for (c, &cb) in cbs.iter_mut().zip(&bv32_cccb) {
                *c = gainq * cb;
            }
            let f = Filters {
                h: &aw,
                b: &bq,
                beta,
            };
            let mut mem = Memory {
                ltsym: &mut self.ltsym,
                ltnfm: &mut self.ltnfm,
                stnfm: &mut self.stnfm,
            };
            let mut qv = [0.0; SFRSZ];
            excquan(
                &mut qv,
                &mut bs.qvidx[issf * NVPSSF..(issf + 1) * NVPSSF],
                &dq[sf..sf + SFRSZ],
                &f,
                &mut mem,
                &cbs,
                pp,
            );
            // The quantized short-term prediction residual
            dq[sf..sf + SFRSZ].copy_from_slice(&qv);
        }

        // Update the state
        self.dq.copy_from_slice(&dq[FRSZ..FRSZ + XOFF]);
        self.lsplast = lspq;
        bitpack(out, &bs)
    }
}

// ---- C ABI -----------------------------------------------------------------

/// The C library's `bv32_encode_init`: initialize the state `s`, allocated
/// with malloc if null; null if that fails.
///
/// # Safety
///
/// `s` must be null or point to writable memory for a state.
#[unsafe(export_name = "bv32_encode_init")]
pub unsafe extern "C" fn c_encode_init(s: *mut Bv32EncodeState) -> *mut Bv32EncodeState {
    unsafe {
        let s = if s.is_null() {
            malloc(size_of::<Bv32EncodeState>()).cast::<Bv32EncodeState>()
        } else {
            s
        };
        if !s.is_null() {
            s.write(Bv32EncodeState::new());
        }
        s
    }
}

/// The C library's `bv32_encode_new`: a new state allocated with malloc,
/// null if that fails.
///
/// # Safety
///
/// The state must be freed with `bv32_encode_free`.
#[unsafe(export_name = "bv32_encode_new")]
pub unsafe extern "C" fn c_encode_new() -> *mut Bv32EncodeState {
    unsafe { c_encode_init(ptr::null_mut()) }
}

/// The C library's `bv32_encode`: encode the `len` samples of `amp` into
/// `out`; return the number of bytes written. Only whole frames are
/// encoded (C read beyond `amp` for a partial one).
///
/// # Safety
///
/// `s` must point to an initialized state, `amp` be valid for `len` samples
/// and `out` for `len / 4` bytes.
#[unsafe(export_name = "bv32_encode")]
pub unsafe extern "C" fn c_encode(
    s: *mut Bv32EncodeState,
    out: *mut u8,
    amp: *const i16,
    len: c_int,
) -> c_int {
    unsafe {
        let frames = len.max(0) / FRSZ as c_int;
        let amp = slice(amp, frames * FRSZ as c_int);
        let out = slice_mut(out, frames * FRAME_BYTES as c_int);
        (*s).encode(out, amp) as c_int
    }
}

/// The C library's `bv32_encode_release`: nothing to release.
///
/// # Safety
///
/// None: `s` is not used.
#[unsafe(export_name = "bv32_encode_release")]
pub unsafe extern "C" fn c_encode_release(_s: *mut Bv32EncodeState) -> c_int {
    0
}

/// The C library's `bv32_encode_free`.
///
/// # Safety
///
/// `s` must be null or a state from malloc (`bv32_encode_new`, or
/// `bv32_encode_init` with null), not used afterwards.
#[unsafe(export_name = "bv32_encode_free")]
pub unsafe extern "C" fn c_encode_free(s: *mut Bv32EncodeState) -> c_int {
    unsafe {
        crate::ffi::free(s.cast());
        0
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use core::mem::offset_of;

    /// The layout of the C struct, from offsetof() on the C header: C
    /// programs can use the fields
    #[test]
    fn layout_matches_c() {
        assert_eq!(size_of::<Bv32EncodeState>(), 11384);
        for (name, offset, c_offset) in [
            ("x", offset_of!(Bv32EncodeState, x), 0),
            ("xwd", offset_of!(Bv32EncodeState, xwd), 2128),
            ("dq", offset_of!(Bv32EncodeState, dq), 2560),
            ("dfm", offset_of!(Bv32EncodeState, dfm), 4688),
            ("stpem", offset_of!(Bv32EncodeState, stpem), 4720),
            ("stwpm", offset_of!(Bv32EncodeState, stwpm), 4784),
            ("stnfm", offset_of!(Bv32EncodeState, stnfm), 4848),
            ("stsym", offset_of!(Bv32EncodeState, stsym), 4912),
            ("ltsym", offset_of!(Bv32EncodeState, ltsym), 4976),
            ("ltnfm", offset_of!(Bv32EncodeState, ltnfm), 7744),
            ("lsplast", offset_of!(Bv32EncodeState, lsplast), 10512),
            ("lsppm", offset_of!(Bv32EncodeState, lsppm), 10576),
            ("lgpm", offset_of!(Bv32EncodeState, lgpm), 11088),
            ("hpfzm", offset_of!(Bv32EncodeState, hpfzm), 11216),
            ("hpfpm", offset_of!(Bv32EncodeState, hpfpm), 11232),
            ("prevlg", offset_of!(Bv32EncodeState, prevlg), 11248),
            (
                "lmax",
                offset_of!(Bv32EncodeState, lev) + offset_of!(Level, lmax),
                11264,
            ),
            (
                "lmin",
                offset_of!(Bv32EncodeState, lev) + offset_of!(Level, lmin),
                11272,
            ),
            (
                "lmean",
                offset_of!(Bv32EncodeState, lev) + offset_of!(Level, lmean),
                11280,
            ),
            (
                "x1",
                offset_of!(Bv32EncodeState, lev) + offset_of!(Level, x1),
                11288,
            ),
            (
                "level",
                offset_of!(Bv32EncodeState, lev) + offset_of!(Level, level),
                11296,
            ),
            ("cpplast", offset_of!(Bv32EncodeState, cpplast), 11304),
            ("allast", offset_of!(Bv32EncodeState, allast), 11312),
        ] {
            assert_eq!(offset, c_offset, "offset of {name}");
        }
    }
}
