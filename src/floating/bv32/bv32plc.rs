//! Ported from the C library's src/floating/bv32/bv32plc.c: BV32 packet loss
//! concealment.

use super::bv32cnst::{
    ATTNFACPLCG, ATTNPLCG, FECNSF, FRSZ, HOLDPLCG, LTMOFF, PEAPFC, PEAZFC, SCPLCG_A, SCPLCG_B,
    SCPLCGMAX, SCPLCGMIN, SFRSZ,
};
use super::bv32decoder::Bv32DecodeState;
use super::bv32gaindec::gainplc;
use super::bv32levelest::estlevel;
use super::bv32lspdec::lspplc;
use crate::ffi::slice_mut;
use crate::floating::common::allpole::apfilter;
use crate::floating::common::typedef::Float;
use crate::math::sqrtf;
use core::ffi::c_int;

impl Bv32DecodeState {
    /// Conceal a lost frame into `amp` (FRSZ samples): random excitation
    /// scaled by the periodicity through the last frame's filters,
    /// attenuated over long losses; return FRSZ
    pub fn fillin(&mut self, amp: &mut [i16]) -> usize {
        let mut d = [0.0; LTMOFF + FRSZ];
        d[..LTMOFF].copy_from_slice(&self.ltsym);

        // Count the consecutive lost frames
        if self.cfecount < HOLDPLCG + ATTNPLCG - 1 {
            self.cfecount += 1;
        }

        let pp = self.pp_last as usize;
        for (i_sf, amp) in amp[..FRSZ].chunks_exact_mut(SFRSZ).enumerate().take(FECNSF) {
            // Unscaled random excitation
            let mut r = [0.0; SFRSZ];
            let mut e = 0.0;
            for r in &mut r {
                self.idum = self.idum.wrapping_mul(1664525).wrapping_add(1013904223);
                *r = Float::from(self.idum >> 16) - 32767.0;
                e += *r * *r;
            }
            // Its scaling
            self.scplcg = (SCPLCG_A + SCPLCG_B * self.per).clamp(SCPLCGMIN, SCPLCGMAX);
            let gain = self.scplcg * sqrtf(self.e / e);

            // Long-term synthesis
            let sf = LTMOFF + i_sf * SFRSZ;
            for (n, &r) in r.iter().enumerate() {
                let k = sf + n;
                d[k] = gain * r;
                d[k] += self.bq_last[0] * d[k + 1 - pp];
                d[k] += self.bq_last[1] * d[k - pp];
                d[k] += self.bq_last[2] * d[k - pp - 1];
            }
            // Short-term synthesis
            let mut xq = [0.0; SFRSZ];
            apfilter(
                &self.atplc,
                &d[sf..sf + SFRSZ],
                &mut xq,
                &mut self.stsym,
                true,
            );

            // De-emphasis, rounded and saturated to 16 bits
            for (a, &x) in amp.iter_mut().zip(&xq) {
                let mut tmp = x + PEAPFC * self.dezfm[0] - PEAZFC * self.depfm[0];
                self.dezfm[0] = x;
                self.depfm[0] = tmp;
                if tmp >= 0.0 {
                    tmp += 0.5;
                } else {
                    tmp -= 0.5;
                }
                *a = tmp.clamp(-32768.0, 32767.0) as i16;
            }

            // The gain predictor, and the level estimate
            gainplc(self.e, &mut self.lgpm, &mut self.prevlg);
            estlevel(self.prevlg[0], &mut self.lev);
        }

        // Update the state and the LSP predictor
        self.ltsym.copy_from_slice(&d[FRSZ..FRSZ + LTMOFF]);
        lspplc(&self.lsplast, &mut self.lsppm);

        // Attenuation during long losses
        if self.cfecount >= HOLDPLCG {
            let gain = 1.0 - ATTNFACPLCG * Float::from(self.cfecount - (HOLDPLCG - 1));
            for b in &mut self.bq_last {
                *b *= gain;
            }
            self.e *= gain * gain;
        }
        FRSZ
    }
}

// ---- C ABI -----------------------------------------------------------------

/// The C library's `bv32_fillin`: conceal a lost frame into `amp`; return
/// the number of samples written, always one frame (`len` is not used).
///
/// # Safety
///
/// `s` must point to an initialized state and `amp` be valid for FRSZ
/// samples.
#[unsafe(export_name = "bv32_fillin")]
pub unsafe extern "C" fn c_fillin(s: *mut Bv32DecodeState, amp: *mut i16, _len: c_int) -> c_int {
    unsafe { (*s).fillin(slice_mut(amp, FRSZ as c_int)) as c_int }
}
