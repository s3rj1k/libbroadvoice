//! Ported from the C library's src/floating/bv16/bv16encoder.c: the BV16
//! encoder.

use super::bv16cnst::{
    CBSZ, DFO, ESTL_ALPHA, FRSZ, HPO, LGPORDER, LSPPORDER, LTWFL, LX, MAXPP1, MINPP, NFDM,
    NSTORDER, VDIM, WINSZ, XDOFF, XOFF,
};
use super::bv16coarse_pitch::coarsepitch;
use super::bv16excquan::{Filters, Memory, excquan};
use super::bv16fine_pitch::refinepitch;
use super::bv16gainquan::gainquan;
use super::bv16levelest::{Level, estlevel};
use super::bv16lspquan::lspquan;
use super::bv16ptquan::pitchtapquan;
use super::bv16tables::{
    bv16_cccb, bv16_gfsp, bv16_gfsz, bv16_hpfa, bv16_hpfb, bv16_sstwin, bv16_winl,
};
use crate::bitpack16::{Bv16BitStream, FRAME_BYTES, bitpack};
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

/// The BV16 encoder state (the C library's `bv16_encode_state_t`, with its
/// layout)
#[repr(C)]
#[derive(Clone, Debug)]
pub struct Bv16EncodeState {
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
    pub old_a: [Float; LPCO + 1],
    /// Short-term noise feedback filter memory, zero and pole sections
    pub stnfz: [Float; NSTORDER],
    pub stnfp: [Float; NSTORDER],
}

impl Default for Bv16EncodeState {
    fn default() -> Self {
        Self::new()
    }
}

impl Bv16EncodeState {
    /// A new encoder state
    pub fn new() -> Self {
        let mut lsplast = [0.0; LPCO];
        for (k, l) in lsplast.iter_mut().enumerate() {
            *l = (k + 1) as Float / (LPCO + 1) as Float;
        }
        let mut old_a = [0.0; LPCO + 1];
        old_a[0] = 1.0;
        Bv16EncodeState {
            x: [0.0; XOFF],
            xwd: [0.0; XDOFF],
            dq: [0.0; XOFF],
            dfm: [0.0; DFO],
            stpem: [0.0; LPCO],
            stwpm: [0.0; LPCO],
            stsym: [0.0; LPCO],
            ltsym: [0.0; MAXPP1 + FRSZ],
            ltnfm: [0.0; MAXPP1 + FRSZ],
            lsplast,
            lsppm: [0.0; LPCO * LSPPORDER],
            lgpm: [0.0; LGPORDER],
            hpfzm: [0.0; HPO],
            hpfpm: [0.0; HPO],
            prevlg: [0.0; 2],
            lev: Level {
                lmax: -100.0,
                lmin: 100.0,
                lmean: 12.5,
                x1: 17.0,
                level: 17.0,
            },
            cpplast: 12 * super::bv16cnst::CPP_SCALE,
            old_a,
            stnfz: [0.0; NSTORDER],
            stnfp: [0.0; NSTORDER],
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
        let mut bs = Bv16BitStream::default();
        // The signal after its memory, 150 Hz high-pass filtered
        let mut x = [0.0; LX];
        x[..XOFF].copy_from_slice(&self.x);
        for (x, &a) in x[XOFF..].iter_mut().zip(amp) {
            *x = Float::from(a);
        }
        azfilter_in_place(&bv16_hpfb, &mut x[XOFF..], &mut self.hpfzm, true);
        apfilter_in_place(&bv16_hpfa, &mut x[XOFF..], &mut self.hpfpm, true);
        self.x.copy_from_slice(&x[FRSZ..FRSZ + XOFF]);

        // LPC analysis with an asymmetrical window
        let mut r = [0.0; NSTORDER + 1];
        autocor(&mut r, &x[LX - WINSZ..], &bv16_winl);
        for (r, &w) in r.iter_mut().zip(&bv16_sstwin) {
            *r *= w; // spectral smoothing
        }
        let mut a = [0.0; LPCO + 1];
        levinson(&r, &mut a, &mut self.old_a);
        // Pole-zero noise feedback filter
        let mut fsz = [0.0; NSTORDER + 1];
        let mut fsp = [0.0; NSTORDER + 1];
        for i in 0..=NSTORDER {
            fsz[i] = a[i] * bv16_gfsz[i];
            fsp[i] = a[i] * bv16_gfsp[i];
        }
        // Bandwidth expansion
        for (a, &b) in a.iter_mut().zip(&bwel) {
            *a *= b;
        }
        // Spectral quantization, through LSPs
        let mut lsp = [0.0; LPCO];
        a2lsp(&a, &mut lsp, &mut self.lsplast);
        let mut lspq = [0.0; LPCO];
        lspquan(&mut lspq, &mut bs.lspidx, &lsp, &mut self.lsppm);
        lsp2a(&lspq, &mut a);

        // The LPC prediction residual, and the perceptually weighted signal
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
        let (bqidx, lg) = pitchtapquan(&dq, pp, &mut bq);
        bs.bqidx = bqidx as i16;
        // The long-term noise feedback filter
        let beta = if ppt > 1.0 {
            LTWFL
        } else if ppt < 0.0 {
            0.0
        } else {
            LTWFL * ppt
        };

        // Gain quantization and level estimation
        let lg = if lg < FRSZ as Float {
            0.0
        } else {
            ln(lg / FRSZ as Float) / ln(2.0)
        };
        let (gidx, gainq) = gainquan(lg, &mut self.lgpm, &mut self.prevlg, self.lev.level);
        bs.gidx = gidx as i16;
        let mut dummy = ESTL_ALPHA;
        estlevel(
            self.prevlg[0],
            &mut self.lev,
            LGPORDER as i16 + 1,
            NFDM + 1,
            &mut dummy,
        );

        // Noise feedback coding of the excitation, with the scaled codebook
        let mut cbs = [0.0; VDIM * CBSZ];
        for (c, &cb) in cbs.iter_mut().zip(&bv16_cccb) {
            *c = gainq * cb;
        }
        let f = Filters {
            aq: &a,
            fsz: &fsz,
            fsp: &fsp,
            b: &bq,
            beta,
        };
        let mut mem = Memory {
            stsym: &mut self.stsym,
            ltsym: &mut self.ltsym,
            ltnfm: &mut self.ltnfm,
            stnfz: &mut self.stnfz,
            stnfp: &mut self.stnfp,
        };
        excquan(&mut bs.qvidx, &x[XOFF..], &f, &mut mem, &cbs, pp);

        // Update the state
        dq[XOFF..].copy_from_slice(&self.ltsym[MAXPP1..MAXPP1 + FRSZ]);
        self.dq.copy_from_slice(&dq[FRSZ..FRSZ + XOFF]);
        bitpack(out, &bs)
    }
}

// ---- C ABI -----------------------------------------------------------------

/// The C library's `bv16_encode_init`: initialize the state `s`, allocated
/// with malloc if null; null if that fails.
///
/// # Safety
///
/// `s` must be null or point to writable memory for a state.
#[unsafe(export_name = "bv16_encode_init")]
pub unsafe extern "C" fn c_encode_init(s: *mut Bv16EncodeState) -> *mut Bv16EncodeState {
    unsafe {
        let s = if s.is_null() {
            malloc(size_of::<Bv16EncodeState>()).cast::<Bv16EncodeState>()
        } else {
            s
        };
        if !s.is_null() {
            s.write(Bv16EncodeState::new());
        }
        s
    }
}

/// The C library's `bv16_encode_new`: a new state allocated with malloc,
/// null if that fails.
///
/// # Safety
///
/// The state must be freed with `bv16_encode_free`.
#[unsafe(export_name = "bv16_encode_new")]
pub unsafe extern "C" fn c_encode_new() -> *mut Bv16EncodeState {
    unsafe { c_encode_init(ptr::null_mut()) }
}

/// The C library's `bv16_encode`: encode the `len` samples of `amp` into
/// `out`; return the number of bytes written. Only whole frames are
/// encoded (C read beyond `amp` for a partial one).
///
/// # Safety
///
/// `s` must point to an initialized state, `amp` be valid for `len` samples
/// and `out` for `len / 4` bytes.
#[unsafe(export_name = "bv16_encode")]
pub unsafe extern "C" fn c_encode(
    s: *mut Bv16EncodeState,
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

/// The C library's `bv16_encode_release`: nothing to release.
///
/// # Safety
///
/// None: `s` is not used.
#[unsafe(export_name = "bv16_encode_release")]
pub unsafe extern "C" fn c_encode_release(_s: *mut Bv16EncodeState) -> c_int {
    0
}

/// The C library's `bv16_encode_free`.
///
/// # Safety
///
/// `s` must be null or a state from malloc (`bv16_encode_new`, or
/// `bv16_encode_init` with null), not used afterwards.
#[unsafe(export_name = "bv16_encode_free")]
pub unsafe extern "C" fn c_encode_free(s: *mut Bv16EncodeState) -> c_int {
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
        assert_eq!(size_of::<Bv16EncodeState>(), 6656);
        for (name, offset, c_offset) in [
            ("x", offset_of!(Bv16EncodeState, x), 0),
            ("xwd", offset_of!(Bv16EncodeState, xwd), 1104),
            ("dq", offset_of!(Bv16EncodeState, dq), 1544),
            ("dfm", offset_of!(Bv16EncodeState, dfm), 2648),
            ("stpem", offset_of!(Bv16EncodeState, stpem), 2680),
            ("stwpm", offset_of!(Bv16EncodeState, stwpm), 2744),
            ("stsym", offset_of!(Bv16EncodeState, stsym), 2808),
            ("ltsym", offset_of!(Bv16EncodeState, ltsym), 2872),
            ("ltnfm", offset_of!(Bv16EncodeState, ltnfm), 4296),
            ("lsplast", offset_of!(Bv16EncodeState, lsplast), 5720),
            ("lsppm", offset_of!(Bv16EncodeState, lsppm), 5784),
            ("lgpm", offset_of!(Bv16EncodeState, lgpm), 6296),
            ("hpfzm", offset_of!(Bv16EncodeState, hpfzm), 6360),
            ("hpfpm", offset_of!(Bv16EncodeState, hpfpm), 6376),
            ("prevlg", offset_of!(Bv16EncodeState, prevlg), 6392),
            (
                "lmax",
                offset_of!(Bv16EncodeState, lev) + offset_of!(Level, lmax),
                6408,
            ),
            (
                "lmin",
                offset_of!(Bv16EncodeState, lev) + offset_of!(Level, lmin),
                6416,
            ),
            (
                "lmean",
                offset_of!(Bv16EncodeState, lev) + offset_of!(Level, lmean),
                6424,
            ),
            (
                "x1",
                offset_of!(Bv16EncodeState, lev) + offset_of!(Level, x1),
                6432,
            ),
            (
                "level",
                offset_of!(Bv16EncodeState, lev) + offset_of!(Level, level),
                6440,
            ),
            ("cpplast", offset_of!(Bv16EncodeState, cpplast), 6448),
            ("old_A", offset_of!(Bv16EncodeState, old_a), 6456),
            ("stnfz", offset_of!(Bv16EncodeState, stnfz), 6528),
            ("stnfp", offset_of!(Bv16EncodeState, stnfp), 6592),
        ] {
            assert_eq!(offset, c_offset, "offset of {name}");
        }
    }
}
