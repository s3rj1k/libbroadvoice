//! Ported from the C library's src/floating/bv16/bv16levelest.c: input level
//! estimation.

use super::bv16cnst::{
    ESTL_A, ESTL_A1, ESTL_ALPHA, ESTL_ALPHA1, ESTL_BETA, ESTL_BETA1, ESTL_TH, LGPORDER, NFDM,
};
use crate::floating::common::typedef::Float;

/// The level estimator's state: consecutive fields of the encoder and
/// decoder states, in their order
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Level {
    /// Running maximum of the log-gain
    pub lmax: Float,
    /// Running minimum of the log-gain
    pub lmin: Float,
    /// Running mean of the log-gain
    pub lmean: Float,
    /// Running average of the log-gains above the threshold
    pub x1: Float,
    /// Estimated input level
    pub level: Float,
}

/// Update the level estimate `l` with the log-gain `lg`; return the
/// threshold of the log-gains that count towards the level.
///
/// `ngfae` and `nggalgc` count the frames since the gain predictor and the
/// gain change limiter were reset; `estl_alpha_min` is the forgetting factor
/// of the minimum, switched here between fast and regular decay.
pub fn estlevel(
    lg: Float,
    l: &mut Level,
    ngfae: i16,
    nggalgc: i16,
    estl_alpha_min: &mut Float,
) -> Float {
    // Fast decay of lmin, so that it does not stay at an incorrect low level
    // that could have caused incorrect bit-error declarations; back to
    // regular decay after Nfdm frames of it
    if nggalgc == 0 {
        *estl_alpha_min = ESTL_ALPHA1;
    } else if nggalgc == NFDM + 1 {
        *estl_alpha_min = ESTL_ALPHA;
    }
    // Update the maximum, minimum and mean of the log-gain
    if lg > l.lmax {
        l.lmax = lg;
    } else {
        l.lmax = l.lmean + ESTL_ALPHA * (l.lmax - l.lmean);
    }
    let lgporder = LGPORDER as i16;
    if lg < l.lmin && ngfae == lgporder + 1 && nggalgc > lgporder {
        l.lmin = lg;
        // A new minimum: back to regular decay
        *estl_alpha_min = ESTL_ALPHA;
    } else {
        l.lmin = l.lmean + *estl_alpha_min * (l.lmin - l.lmean);
    }
    l.lmean = ESTL_BETA * l.lmean + ESTL_BETA1 * (0.5 * (l.lmax + l.lmin));
    // The estimated input level: a running average (exponential window) of
    // the log-gains above the threshold
    let lth = l.lmean + ESTL_TH * (l.lmax - l.lmean);
    if lg > lth {
        l.x1 = ESTL_A * l.x1 + ESTL_A1 * lg;
        l.level = ESTL_A * l.level + ESTL_A1 * l.x1;
    }
    lth
}

// ---- C ABI -----------------------------------------------------------------

/// The C library's `estlevel`.
///
/// # Safety
///
/// All the pointers must be valid.
#[unsafe(export_name = "estlevel")]
#[allow(clippy::too_many_arguments)]
pub unsafe extern "C" fn c_estlevel(
    lg: Float,
    level: *mut Float,
    lmax: *mut Float,
    lmin: *mut Float,
    lmean: *mut Float,
    x1: *mut Float,
    ngfae: i16,
    nggalgc: i16,
    estl_alpha_min: *mut Float,
) -> Float {
    unsafe {
        let mut l = Level {
            level: *level,
            lmax: *lmax,
            lmin: *lmin,
            lmean: *lmean,
            x1: *x1,
        };
        let lth = estlevel(lg, &mut l, ngfae, nggalgc, &mut *estl_alpha_min);
        (*level, *lmax, *lmin, *lmean, *x1) = (l.level, l.lmax, l.lmin, l.lmean, l.x1);
        lth
    }
}
