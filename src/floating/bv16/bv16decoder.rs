//! Ported from the C library's src/floating/bv16/bv16decoder.c: the BV16
//! decoder.

use super::bv16cnst::{ESTL_ALPHA, FRSZ, LGPORDER, LSPPORDER, LTMOFF, LXQ, MINPP, NFDM, XQOFF};
use super::bv16excdec::excdec_w_lt_synth;
use super::bv16gaindec::gaindec;
use super::bv16levelest::{Level, estlevel};
use super::bv16lspdec::lspdec;
use super::bv16postfilter::{Postfilter, postfilter};
use super::bv16ptdec::pp3dec;
use super::bv16tables::bv16_cccb;
use crate::bitpack16::{FRAME_BYTES, bitunpack};
use crate::ffi::{malloc, slice, slice_mut};
use crate::floating::common::allpole::apfilter;
use crate::floating::common::bvcommon::LPCO;
use crate::floating::common::lsp2a::lsp2a;
use crate::floating::common::typedef::Float;
use crate::floating::common::utility::f2s;
use core::ffi::c_int;
use core::ptr;

/// The BV16 decoder state (the C library's `bv16_decode_state_t`, with its
/// layout)
#[repr(C)]
#[derive(Clone, Debug)]
pub struct Bv16DecodeState {
    /// Short-term synthesis filter memory
    pub stsym: [Float; LPCO],
    /// Long-term synthesis filter memory
    pub ltsym: [Float; LTMOFF],
    /// LSP predictor memory
    pub lsppm: [Float; LPCO * LSPPORDER],
    /// Log-gain predictor memory
    pub lgpm: [Float; LGPORDER],
    pub lsplast: [Float; LPCO],
    pub prevlg: [Float; 2],
    /// Level estimation
    pub lev: Level,
    pub pp_last: i16,
    /// Frames since the last frame erasure
    pub ngfae: i16,
    pub bq_last: [Float; 3],
    /// Frames since the gain change limit last applied
    pub nggalgc: i16,
    pub estl_alpha_min: Float,
    /// Consecutive lost frames
    pub cfecount: i16,
    /// Random number generator of concealment
    pub idum: u32,
    /// Excitation energy of the last frame
    pub e: Float,
    /// Periodicity
    pub per: Float,
    /// LPC coefficients for concealment
    pub atplc: [Float; LPCO + 1],
    /// Postfilter state
    pub ma_a: Float,
    pub b_prv: [Float; 2],
    /// Decoded signal memory
    pub xq: [Float; XQOFF],
    pub pp_prv: c_int,
}

impl Default for Bv16DecodeState {
    fn default() -> Self {
        Self::new()
    }
}

impl Bv16DecodeState {
    /// A new decoder state. C left `bq_last` and `atplc[0]` as they were;
    /// here they are zero.
    pub fn new() -> Self {
        let mut lsplast = [0.0; LPCO];
        for (i, l) in lsplast.iter_mut().enumerate() {
            *l = (i + 1) as Float / (LPCO + 1) as Float;
        }
        Bv16DecodeState {
            stsym: [0.0; LPCO],
            ltsym: [0.0; LTMOFF],
            lsppm: [0.0; LPCO * LSPPORDER],
            lgpm: [0.0; LGPORDER],
            lsplast,
            prevlg: [0.0; 2],
            lev: Level {
                lmax: -100.0,
                lmin: 100.0,
                lmean: 12.5,
                x1: 17.0,
                level: 17.0,
            },
            pp_last: 50,
            ngfae: LGPORDER as i16 + 1,
            bq_last: [0.0; 3],
            nggalgc: NFDM + 1,
            estl_alpha_min: ESTL_ALPHA,
            cfecount: 0,
            idum: 0,
            e: 0.0,
            per: 0.0,
            atplc: [0.0; LPCO + 1],
            ma_a: 0.0,
            b_prv: [1.0, 0.0],
            xq: [0.0; XQOFF],
            pp_prv: 100,
        }
    }

    /// Decode the whole frames (FRAME_BYTES) of `inp` into `amp` (FRSZ
    /// samples per frame); return the number of samples written
    pub fn decode(&mut self, amp: &mut [i16], inp: &[u8]) -> usize {
        let mut outlen = 0;
        for (inp, amp) in inp
            .chunks_exact(FRAME_BYTES)
            .zip(amp.chunks_exact_mut(FRSZ))
        {
            self.decode_frame(amp, inp);
            outlen += FRSZ;
        }
        outlen
    }

    fn decode_frame(&mut self, amp: &mut [i16], inp: &[u8]) {
        let mut bs = bitunpack(inp);
        // Frame erasure flags
        if self.cfecount != 0 {
            self.ngfae = 1;
        } else {
            self.ngfae += 1;
            if self.ngfae > LGPORDER as i16 {
                self.ngfae = LGPORDER as i16 + 1;
            }
        }
        self.cfecount = 0;

        let pp = bs.ppidx + MINPP as i16;
        // Spectral information
        let mut lspq = [0.0; LPCO];
        lspdec(&mut lspq, &mut bs.lspidx, &mut self.lsppm, &self.lsplast);
        let mut a = [0.0; LPCO + 1];
        lsp2a(&lspq, &mut a);
        self.lsplast = lspq;
        // Pitch taps and gain
        let mut bq = [0.0; 3];
        pp3dec(bs.bqidx as usize, &mut bq);
        let g = gaindec(
            bs.gidx as usize,
            &mut self.lgpm,
            &mut self.prevlg,
            self.lev.level,
            &mut self.nggalgc,
        );

        // The excitation, with long-term synthesis and codevector scaling,
        // then LPC synthesis
        let mut ltsym = [0.0; LTMOFF + FRSZ];
        ltsym[..LTMOFF].copy_from_slice(&self.ltsym);
        let mut xq = [0.0; LXQ];
        xq[..XQOFF].copy_from_slice(&self.xq);
        self.e = excdec_w_lt_synth(&mut ltsym, &bs.qvidx, g.gain, &bq, pp as usize, &bv16_cccb);
        apfilter(
            &a,
            &ltsym[LTMOFF..],
            &mut xq[XQOFF..],
            &mut self.stsym,
            true,
        );

        // Update the state
        self.pp_last = pp;
        self.xq.copy_from_slice(&xq[FRSZ..FRSZ + XQOFF]);
        self.ltsym.copy_from_slice(&ltsym[FRSZ..FRSZ + LTMOFF]);
        self.bq_last = bq;
        estlevel(
            g.lg_el,
            &mut self.lev,
            self.ngfae,
            self.nggalgc,
            &mut self.estl_alpha_min,
        );

        // Adaptive postfiltering
        let mut xpf = [0.0; FRSZ];
        self.postfilter(&xq, c_int::from(pp), &mut xpf);
        f2s(amp, &xpf);
        self.atplc = a;
        let bss = (bq[0] + bq[1] + bq[2]).clamp(0.0, 1.0);
        self.per = 0.5 * self.per + 0.5 * bss;
    }

    /// The postfilter on the decoded signal `xq`, with the state's
    /// postfilter fields
    pub(crate) fn postfilter(&mut self, xq: &[Float], pp: c_int, e: &mut [Float]) {
        let mut pf = Postfilter {
            ma_a: self.ma_a,
            b_prv: self.b_prv,
            pp_prv: self.pp_prv,
        };
        postfilter(xq, pp, &mut pf, e);
        (self.ma_a, self.b_prv, self.pp_prv) = (pf.ma_a, pf.b_prv, pf.pp_prv);
    }
}

// ---- C ABI -----------------------------------------------------------------

/// The C library's `bv16_decode_init`: initialize the state `s`, allocated
/// with malloc if null; null if that fails.
///
/// # Safety
///
/// `s` must be null or point to writable memory for a state.
#[unsafe(export_name = "bv16_decode_init")]
pub unsafe extern "C" fn c_decode_init(s: *mut Bv16DecodeState) -> *mut Bv16DecodeState {
    unsafe {
        let s = if s.is_null() {
            malloc(size_of::<Bv16DecodeState>()).cast::<Bv16DecodeState>()
        } else {
            s
        };
        if !s.is_null() {
            s.write(Bv16DecodeState::new());
        }
        s
    }
}

/// The C library's `bv16_decode_new`: a new state allocated with malloc,
/// null if that fails.
///
/// # Safety
///
/// The state must be freed with `bv16_decode_free`.
#[unsafe(export_name = "bv16_decode_new")]
pub unsafe extern "C" fn c_decode_new() -> *mut Bv16DecodeState {
    unsafe { c_decode_init(ptr::null_mut()) }
}

/// The C library's `bv16_decode`: decode the `len` bytes of `inp` into
/// `amp`; return the number of samples written. Only whole frames are
/// decoded (C read beyond `inp` for a partial one).
///
/// # Safety
///
/// `s` must point to an initialized state, `inp` be valid for `len` bytes
/// and `amp` for `len * 4` samples.
#[unsafe(export_name = "bv16_decode")]
pub unsafe extern "C" fn c_decode(
    s: *mut Bv16DecodeState,
    amp: *mut i16,
    inp: *const u8,
    len: c_int,
) -> c_int {
    unsafe {
        let frames = len.max(0) / FRAME_BYTES as c_int;
        let inp = slice(inp, frames * FRAME_BYTES as c_int);
        let amp = slice_mut(amp, frames * FRSZ as c_int);
        (*s).decode(amp, inp) as c_int
    }
}

/// The C library's `bv16_decode_release`: nothing to release.
///
/// # Safety
///
/// None: `s` is not used.
#[unsafe(export_name = "bv16_decode_release")]
pub unsafe extern "C" fn c_decode_release(_s: *mut Bv16DecodeState) -> c_int {
    0
}

/// The C library's `bv16_decode_free`.
///
/// # Safety
///
/// `s` must be null or a state from malloc (`bv16_decode_new`, or
/// `bv16_decode_init` with null), not used afterwards.
#[unsafe(export_name = "bv16_decode_free")]
pub unsafe extern "C" fn c_decode_free(s: *mut Bv16DecodeState) -> c_int {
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
        assert_eq!(size_of::<Bv16DecodeState>(), 3144);
        for (name, offset, c_offset) in [
            ("stsym", offset_of!(Bv16DecodeState, stsym), 0),
            ("ltsym", offset_of!(Bv16DecodeState, ltsym), 64),
            ("lsppm", offset_of!(Bv16DecodeState, lsppm), 1168),
            ("lgpm", offset_of!(Bv16DecodeState, lgpm), 1680),
            ("lsplast", offset_of!(Bv16DecodeState, lsplast), 1744),
            ("prevlg", offset_of!(Bv16DecodeState, prevlg), 1808),
            (
                "lmax",
                offset_of!(Bv16DecodeState, lev) + offset_of!(Level, lmax),
                1824,
            ),
            (
                "lmin",
                offset_of!(Bv16DecodeState, lev) + offset_of!(Level, lmin),
                1832,
            ),
            (
                "lmean",
                offset_of!(Bv16DecodeState, lev) + offset_of!(Level, lmean),
                1840,
            ),
            (
                "x1",
                offset_of!(Bv16DecodeState, lev) + offset_of!(Level, x1),
                1848,
            ),
            (
                "level",
                offset_of!(Bv16DecodeState, lev) + offset_of!(Level, level),
                1856,
            ),
            ("pp_last", offset_of!(Bv16DecodeState, pp_last), 1864),
            ("ngfae", offset_of!(Bv16DecodeState, ngfae), 1866),
            ("bq_last", offset_of!(Bv16DecodeState, bq_last), 1872),
            ("nggalgc", offset_of!(Bv16DecodeState, nggalgc), 1896),
            (
                "estl_alpha_min",
                offset_of!(Bv16DecodeState, estl_alpha_min),
                1904,
            ),
            ("cfecount", offset_of!(Bv16DecodeState, cfecount), 1912),
            ("idum", offset_of!(Bv16DecodeState, idum), 1916),
            ("E", offset_of!(Bv16DecodeState, e), 1920),
            ("per", offset_of!(Bv16DecodeState, per), 1928),
            ("atplc", offset_of!(Bv16DecodeState, atplc), 1936),
            ("ma_a", offset_of!(Bv16DecodeState, ma_a), 2008),
            ("b_prv", offset_of!(Bv16DecodeState, b_prv), 2016),
            ("xq", offset_of!(Bv16DecodeState, xq), 2032),
            ("pp_prv", offset_of!(Bv16DecodeState, pp_prv), 3136),
        ] {
            assert_eq!(offset, c_offset, "offset of {name}");
        }
    }
}
