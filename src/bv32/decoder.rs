//! Ported from the C library's src/floating/bv32/bv32decoder.c: the BV32
//! decoder.

use super::consts::Bv32;
use super::consts::{
    FRSZ, LEVEL_CONVERGENCE_TIME, LGPORDER, LSPPORDER, LTMOFF, MINE, MINPP, NCLGLIM_TRAPPED, NSF,
    PFO,
};
use super::excdec::excdec_w_lt_synth;
use super::gaindec::gaindec;
use super::levelest::{Level, estlevel};
use super::lspdec::lspdec;
use super::tables::{A_PRE, B_PRE};
use crate::bv32::bitpack::{FRAME_BYTES, bitunpack};
use crate::common::allpole::{apfilter, apfilter_in_place};
use crate::common::allzero::azfilter_in_place;
use crate::common::consts::LPCO;
use crate::common::lsp2a::lsp2a;
use crate::common::ptquan::pp3dec;
use crate::common::utility::f2s;
use crate::ffi::{malloc, slice, slice_mut};

use core::ffi::c_int;
use core::ptr;

/// The BV32 decoder state (the C library's `bv32_decode_state_t`, with its
/// layout)
#[repr(C)]
#[derive(Clone, Debug)]
pub struct Bv32DecodeState {
    /// Short-term synthesis filter memory
    pub stsym: [f64; LPCO],
    /// Long-term synthesis filter memory
    pub ltsym: [f64; LTMOFF],
    /// LSP predictor memory
    pub lsppm: [f64; LPCO * LSPPORDER],
    /// Log-gain predictor memory
    pub lgpm: [f64; LGPORDER],
    pub lsplast: [f64; LPCO],
    /// De-emphasis filter memory, zero and pole sections
    pub dezfm: [f64; PFO],
    pub depfm: [f64; PFO],
    /// Consecutive lost frames
    pub cfecount: i16,
    /// Random number generator of concealment
    pub idum: u32,
    /// Excitation energy of the last frame
    pub e: f64,
    /// Concealment excitation scale
    pub scplcg: f64,
    /// Periodicity
    pub per: f64,
    /// LPC coefficients for concealment
    pub atplc: [f64; LPCO + 1],
    pub pp_last: i16,
    pub prevlg: [f64; 2],
    pub lgq_last: f64,
    pub bq_last: [f64; 3],
    /// Level estimation
    pub lev: Level,
    /// Consecutive frames held by the gain change limit
    pub nclglim: i16,
    /// Frames left with the gain change limit released
    pub lctimer: i16,
}

impl Default for Bv32DecodeState {
    fn default() -> Self {
        Self::new()
    }
}

impl Bv32DecodeState {
    /// A new decoder state. C left `bq_last` and `atplc[0]` as they were;
    /// here they are zero.
    pub fn new() -> Self {
        let mut lsplast = [0.0; LPCO];
        for (i, l) in lsplast.iter_mut().enumerate() {
            *l = (i + 1) as f64 / (LPCO + 1) as f64;
        }
        Bv32DecodeState {
            stsym: [0.0; LPCO],
            ltsym: [0.0; LTMOFF],
            lsppm: [0.0; LPCO * LSPPORDER],
            lgpm: [0.0; LGPORDER],
            lsplast,
            dezfm: [0.0; PFO],
            depfm: [0.0; PFO],
            cfecount: 0,
            idum: 0,
            e: 0.0,
            scplcg: 1.0,
            per: 0.0,
            atplc: [0.0; LPCO + 1],
            pp_last: 100,
            prevlg: [MINE; 2],
            lgq_last: MINE,
            bq_last: [0.0; 3],
            lev: Level {
                lmax: -100.0,
                lmin: 100.0,
                lmean: 8.0,
                x1: 13.5,
                level: 13.5,
            },
            nclglim: 0,
            lctimer: 0,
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
        let bs = bitunpack(inp);
        self.cfecount = 0;
        // Spectral information
        let mut lspq = [0.0; LPCO];
        lspdec(&mut lspq, &bs.lspidx, &mut self.lsppm, &self.lsplast);
        let mut a = [0.0; LPCO + 1];
        lsp2a(&lspq, &mut a);
        // Pitch period and taps
        let pp = bs.ppidx + MINPP as i16;
        let mut bq = [0.0; 3];
        pp3dec::<Bv32>(bs.bqidx as usize, &mut bq);
        // The gain of each subframe, with the gain change limiter released
        // for a while after it held for too long
        let mut gainq = [0.0; NSF];
        let mut lgq = [0.0; NSF];
        for i in 0..NSF {
            (gainq[i], lgq[i]) = gaindec(
                bs.gidx[i] as usize,
                &mut self.lgpm,
                &mut self.prevlg,
                self.lev.level,
                &mut self.nclglim,
                self.lctimer,
            );
            if self.lctimer > 0 {
                self.lctimer -= 1;
            }
            if self.nclglim == NCLGLIM_TRAPPED {
                self.lctimer = LEVEL_CONVERGENCE_TIME;
            }
            estlevel(self.prevlg[0], &mut self.lev);
        }

        // The excitation, then LPC synthesis
        let mut ltsym = [0.0; LTMOFF + FRSZ];
        ltsym[..LTMOFF].copy_from_slice(&self.ltsym);
        self.e = excdec_w_lt_synth(&mut ltsym, &bs.qvidx, &gainq, &bq, pp as usize);
        let mut xq = [0.0; FRSZ];
        apfilter(&a, &ltsym[LTMOFF..], &mut xq, &mut self.stsym, true);

        // Update the state
        self.pp_last = pp;
        self.ltsym.copy_from_slice(&ltsym[FRSZ..FRSZ + LTMOFF]);
        self.bq_last = bq;
        self.lgq_last = 0.5 * (lgq[0] + lgq[1]);

        // De-emphasis
        azfilter_in_place(&A_PRE, &mut xq, &mut self.dezfm, true);
        apfilter_in_place(&B_PRE, &mut xq, &mut self.depfm, true);
        f2s(amp, &xq);
        self.lsplast = lspq;
        self.atplc = a;
        let bss = (bq[0] + bq[1] + bq[2]).clamp(0.0, 1.0);
        self.per = 0.5 * self.per + 0.5 * bss;
    }
}

// ---- C ABI -----------------------------------------------------------------

/// The C library's `bv32_decode_init`: initialize the state `s`, allocated
/// with malloc if null; null if that fails.
///
/// # Safety
///
/// `s` must be null or point to writable memory for a state.
#[unsafe(export_name = "bv32_decode_init")]
pub unsafe extern "C" fn c_decode_init(s: *mut Bv32DecodeState) -> *mut Bv32DecodeState {
    unsafe {
        let s = if s.is_null() {
            malloc(size_of::<Bv32DecodeState>()).cast::<Bv32DecodeState>()
        } else {
            s
        };
        if !s.is_null() {
            s.write(Bv32DecodeState::new());
        }
        s
    }
}

/// The C library's `bv32_decode_new`: a new state allocated with malloc,
/// null if that fails.
///
/// # Safety
///
/// The state must be freed with `bv32_decode_free`.
#[unsafe(export_name = "bv32_decode_new")]
pub unsafe extern "C" fn c_decode_new() -> *mut Bv32DecodeState {
    unsafe { c_decode_init(ptr::null_mut()) }
}

/// The C library's `bv32_decode`: decode the `len` bytes of `inp` into
/// `amp`; return the number of samples written. Only whole frames are
/// decoded (C read beyond `inp` for a partial one).
///
/// # Safety
///
/// `s` must point to an initialized state, `inp` be valid for `len` bytes
/// and `amp` for `len * 4` samples.
#[unsafe(export_name = "bv32_decode")]
pub unsafe extern "C" fn c_decode(
    s: *mut Bv32DecodeState,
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

/// The C library's `bv32_decode_release`: nothing to release.
///
/// # Safety
///
/// None: `s` is not used.
#[unsafe(export_name = "bv32_decode_release")]
pub unsafe extern "C" fn c_decode_release(_s: *mut Bv32DecodeState) -> c_int {
    0
}

/// The C library's `bv32_decode_free`.
///
/// # Safety
///
/// `s` must be null or a state from malloc (`bv32_decode_new`, or
/// `bv32_decode_init` with null), not used afterwards.
#[unsafe(export_name = "bv32_decode_free")]
pub unsafe extern "C" fn c_decode_free(s: *mut Bv32DecodeState) -> c_int {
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
        assert_eq!(size_of::<Bv32DecodeState>(), 3120);
        for (name, offset, c_offset) in [
            ("stsym", offset_of!(Bv32DecodeState, stsym), 0),
            ("ltsym", offset_of!(Bv32DecodeState, ltsym), 64),
            ("lsppm", offset_of!(Bv32DecodeState, lsppm), 2192),
            ("lgpm", offset_of!(Bv32DecodeState, lgpm), 2704),
            ("lsplast", offset_of!(Bv32DecodeState, lsplast), 2832),
            ("dezfm", offset_of!(Bv32DecodeState, dezfm), 2896),
            ("depfm", offset_of!(Bv32DecodeState, depfm), 2904),
            ("cfecount", offset_of!(Bv32DecodeState, cfecount), 2912),
            ("idum", offset_of!(Bv32DecodeState, idum), 2916),
            ("E", offset_of!(Bv32DecodeState, e), 2920),
            ("scplcg", offset_of!(Bv32DecodeState, scplcg), 2928),
            ("per", offset_of!(Bv32DecodeState, per), 2936),
            ("atplc", offset_of!(Bv32DecodeState, atplc), 2944),
            ("pp_last", offset_of!(Bv32DecodeState, pp_last), 3016),
            ("prevlg", offset_of!(Bv32DecodeState, prevlg), 3024),
            ("lgq_last", offset_of!(Bv32DecodeState, lgq_last), 3040),
            ("bq_last", offset_of!(Bv32DecodeState, bq_last), 3048),
            (
                "lmax",
                offset_of!(Bv32DecodeState, lev) + offset_of!(Level, lmax),
                3072,
            ),
            (
                "lmin",
                offset_of!(Bv32DecodeState, lev) + offset_of!(Level, lmin),
                3080,
            ),
            (
                "lmean",
                offset_of!(Bv32DecodeState, lev) + offset_of!(Level, lmean),
                3088,
            ),
            (
                "x1",
                offset_of!(Bv32DecodeState, lev) + offset_of!(Level, x1),
                3096,
            ),
            (
                "level",
                offset_of!(Bv32DecodeState, lev) + offset_of!(Level, level),
                3104,
            ),
            ("nclglim", offset_of!(Bv32DecodeState, nclglim), 3112),
            ("lctimer", offset_of!(Bv32DecodeState, lctimer), 3114),
        ] {
            assert_eq!(offset, c_offset, "offset of {name}");
        }
    }

    // From the C library's tests/test_faults.c

    /// A stream that keeps demanding a gain jump the decoder refuses gets the
    /// gain limiter "trapped": the decoder must detect that and suspend the
    /// limiter for a while, so the level can converge
    #[test]
    fn gain_limiter_trapped() {
        use crate::bv32::bitpack::{Bv32BitStream, bitpack};
        let mut ds = Bv32DecodeState::new();
        let mut bs = Bv32BitStream::default();
        let mut frame = [0u8; 20];
        let mut amp = [0i16; 80];
        let mut trapped = false;
        for i in 0..200 {
            // A few quiet frames, then the maximum gain from then on
            let g = if i < 10 { 0 } else { 31 };
            bs.gidx = [g, g];
            assert_eq!(bitpack(&mut frame, &bs), 20);
            assert_eq!(ds.decode(&mut amp, &frame), 80);
            trapped |= ds.lctimer > 0;
        }
        assert!(trapped, "the gain limiter never reported a trapped state");
    }
}
