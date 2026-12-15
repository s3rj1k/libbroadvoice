//! Ported from the C library's src/floating/bv32/bv32levelest.c: input level
//! estimation.

use super::consts::{ESTL_A, ESTL_A1, ESTL_ALPHA, ESTL_BETA, ESTL_BETA1, ESTL_TH};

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
pub fn estlevel(lg: f64, l: &mut Level) -> f64 {
    // Update the maximum, minimum and mean of the log-gain
    if lg > l.lmax {
        l.lmax = lg;
    } else {
        l.lmax = l.lmean + ESTL_ALPHA * (l.lmax - l.lmean);
    }
    if lg < l.lmin {
        l.lmin = lg;
    } else {
        l.lmin = l.lmean + ESTL_ALPHA * (l.lmin - l.lmean);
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
