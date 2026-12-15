//! Ported from the C library's src/floating/bv16/bv16plc.c: BV16 packet loss
//! concealment.

use super::bv16cnst::{
    ATTNFACPLCG, ATTNPLCG, FRSZ, HOLDPLCG, LTMOFF, LXQ, SCPLCG_A, SCPLCG_B, SCPLCGMAX, SCPLCGMIN,
    XQOFF,
};
use super::bv16decoder::Bv16DecodeState;
use super::bv16gaindec::gainplc;
use super::bv16levelest::estlevel;
use super::bv16lspdec::lspplc;
use crate::ffi::slice_mut;
use crate::floating::common::allpole::apfilter;
use crate::floating::common::typedef::Float;
use crate::floating::common::utility::f2s;
use crate::math::sqrtf;
use core::ffi::c_int;

impl Bv16DecodeState {
    /// Conceal a lost frame into `amp` (FRSZ samples): random excitation
    /// scaled by the periodicity through the last frame's filters,
    /// attenuated over long losses; return FRSZ
    pub fn fillin(&mut self, amp: &mut [i16]) -> usize {
        let mut d = [0.0; LTMOFF + FRSZ];
        d[..LTMOFF].copy_from_slice(&self.ltsym);
        let mut xq = [0.0; LXQ];
        xq[..XQOFF].copy_from_slice(&self.xq);

        // Count the consecutive lost frames
        if self.cfecount < HOLDPLCG + ATTNPLCG - 1 {
            self.cfecount += 1;
        }
        self.ngfae = 0;

        // Unscaled random excitation
        let mut r = [0.0; FRSZ];
        let mut e = 0.0;
        for r in &mut r {
            self.idum = self.idum.wrapping_mul(1664525).wrapping_add(1013904223);
            *r = Float::from(self.idum >> 16) - 32767.0;
            e += *r * *r;
        }
        // Its scaling
        let scplcg = (SCPLCG_A + SCPLCG_B * self.per).clamp(SCPLCGMIN, SCPLCGMAX);
        let gain = scplcg * sqrtf(self.e / e);

        // Long-term synthesis
        let pp = self.pp_last as usize;
        for (n, &r) in r.iter().enumerate() {
            let k = LTMOFF + n;
            d[k] = gain * r;
            d[k] += self.bq_last[0] * d[k + 1 - pp];
            d[k] += self.bq_last[1] * d[k - pp];
            d[k] += self.bq_last[2] * d[k - pp - 1];
        }
        // Short-term synthesis
        apfilter(
            &self.atplc,
            &d[LTMOFF..],
            &mut xq[XQOFF..],
            &mut self.stsym,
            true,
        );
        self.ltsym.copy_from_slice(&d[FRSZ..FRSZ + LTMOFF]);

        // The LSP and gain predictors, and the level estimate
        lspplc(&self.lsplast, &mut self.lsppm);
        gainplc(self.e, &mut self.lgpm, &mut self.prevlg);
        estlevel(
            self.prevlg[0],
            &mut self.lev,
            self.ngfae,
            self.nggalgc,
            &mut self.estl_alpha_min,
        );

        // Attenuation during long losses
        if self.cfecount >= HOLDPLCG {
            let gain = 1.0 - ATTNFACPLCG * Float::from(self.cfecount - (HOLDPLCG - 1));
            for b in &mut self.bq_last {
                *b *= gain;
            }
            self.e *= gain * gain;
        }

        // Adaptive postfiltering
        let mut s = [0.0; FRSZ];
        self.postfilter(&xq, c_int::from(self.pp_last), &mut s);
        f2s(amp, &s);
        self.xq.copy_from_slice(&xq[FRSZ..FRSZ + XQOFF]);
        FRSZ
    }
}

// ---- C ABI -----------------------------------------------------------------

/// The C library's `bv16_fillin`: conceal a lost frame into `amp`; return
/// the number of samples written, always one frame (`len` is not used).
///
/// # Safety
///
/// `s` must point to an initialized state and `amp` be valid for FRSZ
/// samples.
#[unsafe(export_name = "bv16_fillin")]
pub unsafe extern "C" fn c_fillin(s: *mut Bv16DecodeState, amp: *mut i16, _len: c_int) -> c_int {
    unsafe { (*s).fillin(slice_mut(amp, FRSZ as c_int)) as c_int }
}
