//! Ported from the C library's src/floating/bv16/bv16levelest.c: input level
//! estimation.

use super::consts::{
    ESTL_A, ESTL_A1, ESTL_ALPHA, ESTL_ALPHA1, ESTL_BETA, ESTL_BETA1, ESTL_TH, LGPORDER, NFDM,
};

/// The level estimator's state: consecutive fields of the encoder and
/// decoder states, in their order
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Level {
    /// Running maximum of the log-gain
    pub lmax: f64,
    /// Running minimum of the log-gain
    pub lmin: f64,
    /// Running mean of the log-gain
    pub lmean: f64,
    /// Running average of the log-gains above the threshold
    pub x1: f64,
    /// Estimated input level
    pub level: f64,
}

/// Update the level estimate `l` with the log-gain `lg`; return the
/// threshold of the log-gains that count towards the level.
///
/// `ngfae` and `nggalgc` count the frames since the gain predictor and the
/// gain change limiter were reset; `estl_alpha_min` is the forgetting factor
/// of the minimum, switched here between fast and regular decay.
pub fn estlevel(lg: f64, l: &mut Level, ngfae: i16, nggalgc: i16, estl_alpha_min: &mut f64) -> f64 {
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
