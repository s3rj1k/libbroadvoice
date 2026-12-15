//! Ported from the C library's src/floating/bv32/bv32coarse_pitch.c: coarse
//! pitch search on the decimated weighted signal.

use super::bv32cnst::{
    CPP_SCALE, DECF, DEVTH, DFO, FRSZ, FRSZD, HDECF, HMAXPPD, INVDECF, LPTH1, LPTH2, LXD, M1, M2,
    MAX_NPEAKS, MAXPPD, MAXPPD1, MINPPD, MPR1, MPR2, MPTH4, SMDTH1, SMDTH2, TH1, TH2, XDOFF,
};
use super::bv32tables::{bv32_MPTH, bv32_adf, bv32_bdf, bv32_x, bv32_x2};
use crate::ffi::{slice, slice_mut};
use crate::floating::common::typedef::Float;
use core::ffi::c_int;

/// The coarse pitch period, in samples (the decimated lag in Q3), of the weighted
/// signal frame `xw` (FRSZ), from the decimated signal's memory `xwdm`
/// (XDOFF) and its decimation filter's memory `dfm` (DFO), both updated, and
/// the last coarse pitch period `cpplast`.
///
/// The normalized correlation peaks are interpolated; a peak at a shorter
/// lag is preferred when the signal also peaks at its multiples, and a peak
/// around the last pitch period when it is large enough.
pub fn coarsepitch(xw: &[Float], xwdm: &mut [Float], dfm: &mut [Float], cpplast: c_int) -> c_int {
    let xw = &xw[..FRSZ];
    // Lowpass filter xw to 800 Hz and decimate it into xwd, after its
    // memory
    let mut xwd = [0.0; LXD];
    xwd[..XDOFF].copy_from_slice(&xwdm[..XDOFF]);
    let mut tmp = [0.0; DFO + FRSZ];
    tmp[..DFO].copy_from_slice(&dfm[..DFO]);
    let mut p = DFO;
    for (i, xw) in xw.chunks_exact(DECF).enumerate() {
        // All-pole section
        for &x in xw {
            let mut t = x;
            for j in 0..DFO {
                t -= bv32_adf[j + 1] * tmp[p - 1 - j];
            }
            tmp[p] = t;
            p += 1;
        }
        // All-zero section, at the decimated rate
        let mut t = bv32_bdf[0] * tmp[p - 1];
        for j in 0..DFO {
            t += bv32_bdf[j + 1] * tmp[p - 2 - j];
        }
        xwd[XDOFF + i] = t;
    }
    dfm[..DFO].copy_from_slice(&tmp[FRSZ..FRSZ + DFO]);
    xwdm[..XDOFF].copy_from_slice(&xwd[FRSZD..FRSZD + XDOFF]);

    // The correlation and energy of the prediction basis vector at each lag
    // (index i is lag i + 1), from index -1: stored at i + O
    const O: usize = 1;
    let mut cor = [0.0; MAXPPD1 + O];
    let mut cor2 = [0.0; MAXPPD1 + O];
    let mut energy = [0.0; MAXPPD1 + O];
    let signed_square = |t: Float| if t > 0.0 { t * t } else { -t * t };
    let x0 = &xwd[MAXPPD1..];
    let mut s = 0.0;
    let mut t = 0.0;
    for (j, &x) in x0.iter().enumerate() {
        let d = xwd[MAXPPD1 - M1 + j];
        s += d * d;
        t += x * d;
    }
    // Flush a vanishing energy to zero
    if s < 1.0e-10 {
        s = 0.0;
        t = 0.0;
    }
    energy[M1 + O - 1] = s;
    cor[M1 + O - 1] = t;
    cor2[M1 + O - 1] = signed_square(t);
    for i in M1..M2 {
        let mut t = 0.0;
        for (j, &x) in x0.iter().enumerate() {
            t += x * xwd[MAXPPD1 - i - 1 + j];
        }
        // Slide the energy window one sample back
        let (leave, enter) = (xwd[LXD - 1 - i], xwd[MAXPPD1 - 1 - i]);
        s = s - leave * leave + enter * enter;
        if s < 1.0e-10 {
            s = 0.0;
            t = 0.0;
        }
        cor[i + O] = t;
        cor2[i + O] = signed_square(t);
        energy[i + O] = s;
    }

    // The positive peaks of cor * cor / energy
    let mut idx = [0usize; MAX_NPEAKS];
    let mut npeaks = 0;
    let mut n = MINPPD - 1;
    while npeaks < MAX_NPEAKS && n < MAXPPD {
        let n0 = n + O;
        if cor2[n0] * energy[n0 - 1] > cor2[n0 - 1] * energy[n0]
            && cor2[n0] * energy[n0 + 1] > cor2[n0 + 1] * energy[n0]
            && cor2[n0] > 0.0
        {
            idx[npeaks] = n;
            npeaks += 1;
        }
        n += 1;
    }
    // No peak: the minimum pitch period; one peak: its lag
    if npeaks == 0 {
        return MINPPD as c_int * CPP_SCALE;
    }
    if npeaks == 1 {
        return (idx[0] as c_int + 1) * CPP_SCALE;
    }

    // Two or more peaks: interpolate each, and find the global maximum
    let mut plag = [0 as c_int; MAX_NPEAKS];
    let mut cor2i = [0.0; MAX_NPEAKS];
    let mut energyi = [0.0; MAX_NPEAKS];
    let mut cor2max = -1e30;
    let mut energymax: Float = 1.0;
    let mut imax = 0;
    for i in 0..npeaks {
        // Quadratic interpolation of cor, y(x) = ax^2 + bx + c, and linear
        // interpolation of energy, on the side of the interpolated peak
        let n = idx[i] + O;
        let a = 0.5 * (cor[n + 1] + cor[n - 1]) - cor[n];
        let b = 0.5 * (cor[n + 1] - cor[n - 1]);
        let c = cor[n];
        let mut im: c_int = 0;
        let mut cor2m = cor2[n];
        let mut energym = energy[n];
        let mut eni = energy[n];
        if cor2[n + 1] * energy[n - 1] > cor2[n - 1] * energy[n + 1] {
            // Right side
            let deltae = (energy[n + 1] - eni) * INVDECF as Float;
            for k in 0..HDECF {
                let ci = a * bv32_x2[k] + b * bv32_x[k] + c;
                eni += deltae;
                if ci * ci * energym > cor2m * eni {
                    im = k as c_int + 1;
                    cor2m = ci * ci;
                    energym = eni;
                }
            }
        } else {
            // Left side
            let deltae = (energy[n - 1] - eni) * INVDECF as Float;
            for k in 0..HDECF {
                let ci = a * bv32_x2[k] - b * bv32_x[k] + c;
                eni += deltae;
                if ci * ci * energym > cor2m * eni {
                    im = -(k as c_int) - 1;
                    cor2m = ci * ci;
                    energym = eni;
                }
            }
        }
        plag[i] = (idx[i] as c_int + 1) * CPP_SCALE + im;
        cor2i[i] = cor2m;
        energyi[i] = energym;
        if cor2m * energymax > cor2max * energym {
            imax = i;
            cor2max = cor2m;
            energymax = energym;
        }
    }
    let cpp = plag[imax];
    // The last peak's lag
    let mplth = plag[npeaks - 1];

    // The largest peak around the last pitch period, if any
    let maxdev = (DEVTH * cpplast as Float) as c_int;
    let mut im: Option<usize> = None;
    let mut cor2m = -1e30;
    let mut energym: Float = 1.0;
    for i in 0..npeaks {
        if (plag[i] - cpplast).abs() <= maxdev && cor2i[i] * energym > cor2m * energyi[i] {
            im = Some(i);
            cor2m = cor2i[i];
            energym = energyi[i];
        }
    }

    // A peak in the first half of the pitch range qualifies if there are
    // large enough peaks at every multiple of its lag
    let mut i = 0;
    while (plag[i] as Float) < 0.5 * mplth as Float {
        // A lower threshold around the last pitch period
        let threshold = if im != Some(i) { TH1 } else { TH2 };
        if cor2i[i] * energymax > threshold * cor2max * energyi[i] {
            let mut qualified = true;
            let mut j = i + 1;
            let mut k = 0;
            // Twice the lag, computed in single precision as in C
            let mut s = (2.0f32 * plag[i] as f32) as Float;
            while s <= mplth as Float {
                // The range of the multiple
                let a = MPR1 * s;
                let b = MPR2 * s;
                let mut found = false;
                while j < npeaks {
                    if plag[j] as Float > b {
                        break;
                    }
                    if plag[j] as Float > a {
                        let c = if k < 4 { bv32_MPTH[k] } else { MPTH4 };
                        if cor2i[j] * energymax > c * cor2max * energyi[j] {
                            found = true;
                            break;
                        }
                    }
                    j += 1;
                }
                if !found {
                    qualified = false;
                    break;
                }
                k += 1;
                s += plag[i] as Float;
            }
            if qualified {
                return plag[i];
            }
        }
        i += 1;
        // Defensive bound check: the lags are positive, so the loop
        // condition fails at the last peak
        if i == npeaks {
            break;
        }
    }

    // None qualified: a large enough peak around the last pitch period,
    // else the global maximum
    if let Some(im) = im {
        if im == imax {
            return cpp;
        }
        if im < imax {
            if cor2m * energymax > LPTH2 * cor2max * energym {
                if plag[im] > HMAXPPD as c_int * CPP_SCALE {
                    return plag[im];
                }
                if is_submultiple(plag[im], plag[imax]) {
                    return plag[im];
                }
            }
        } else if cor2m * energymax > LPTH1 * cor2max * energym {
            return plag[im];
        }
    }
    cpp
}

/// Whether `lag` is within SMDTH of `of` / k, for k from 2 to 5. The
/// division is in single precision as in C: it decides, for example, that
/// 365 is a third of 1000.
fn is_submultiple(lag: c_int, of: c_int) -> bool {
    (2..=5).any(|k| {
        let s = (of as f32 / k as f32) as Float;
        let a = SMDTH1 * s;
        let b = SMDTH2 * s;
        lag as Float > a && (lag as Float) < b
    })
}

// ---- C ABI -----------------------------------------------------------------

/// The C library's `bv32_coarsepitch`.
///
/// # Safety
///
/// `xw` must be valid for FRSZ elements, `xwdm` for XDOFF and `dfm` for
/// DFO.
#[unsafe(export_name = "bv32_coarsepitch")]
pub unsafe extern "C" fn c_coarsepitch(
    xw: *mut Float,
    xwdm: *mut Float,
    dfm: *mut Float,
    cpplast: c_int,
) -> c_int {
    unsafe {
        coarsepitch(
            slice(xw, FRSZ as c_int),
            slice_mut(xwdm, XDOFF as c_int),
            slice_mut(dfm, DFO as c_int),
            cpplast,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::floating::bv32::bv32cnst::{MAXPP, MINPP};

    #[test]
    fn submultiple_in_single_precision() {
        // In double precision 365 is just outside the range around 1000 / 3
        assert!(is_submultiple(365, 1000));
        assert!(is_submultiple(730, 2000));
        assert!(is_submultiple(500, 1000));
        assert!(!is_submultiple(700, 1000));
    }

    #[test]
    fn finds_the_period_of_a_pulse_train() {
        // A smoothed pulse train of period 120, over enough frames to fill
        // the decimated memory
        let period = 120;
        let x: Vec<Float> = (0..FRSZ * 20)
            .map(|n| match n % period {
                0 => 1000.0,
                1 | 119 => 600.0,
                2 | 118 => 200.0,
                _ => 0.0,
            })
            .collect();
        let (mut xwdm, mut dfm) = ([0.0; XDOFF], [0.0; DFO]);
        let mut cpp = 0;
        for xw in x.chunks_exact(FRSZ) {
            cpp = coarsepitch(xw, &mut xwdm, &mut dfm, cpp);
        }
        assert!((MINPP as c_int..=MAXPP as c_int).contains(&cpp), "{cpp}");
        let lag = cpp as Float;
        assert!((lag - period as Float).abs() <= 4.0, "lag {lag}");
    }
}
