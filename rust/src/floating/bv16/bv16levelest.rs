pub type __int16_t = i16;
pub type int16_t = __int16_t;
pub type Float = ::core::ffi::c_double;
pub const LGPORDER: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
pub const estl_alpha: ::core::ffi::c_double = 4095.0f64 / 4096.0f64;
pub const estl_alpha1: ::core::ffi::c_double = 255.0f64 / 256.0f64;
pub const estl_beta: ::core::ffi::c_double = 511.0f64 / 512.0f64;
pub const estl_beta1: ::core::ffi::c_double = 1.0f64 - estl_beta;
pub const estl_a: ::core::ffi::c_double =
    255.0f64 / 256 as ::core::ffi::c_int as ::core::ffi::c_double;
pub const estl_a1: ::core::ffi::c_double =
    1 as ::core::ffi::c_int as ::core::ffi::c_double - estl_a;
pub const estl_TH: ::core::ffi::c_double = 0.2f64;
pub const Nfdm: ::core::ffi::c_int = 100 as ::core::ffi::c_int;
#[no_mangle]
pub unsafe extern "C" fn estlevel(
    mut lg: Float,
    mut level: *mut Float,
    mut lmax: *mut Float,
    mut lmin: *mut Float,
    mut lmean: *mut Float,
    mut x1: *mut Float,
    mut ngfae: int16_t,
    mut nggalgc: int16_t,
    mut estl_alpha_min: *mut Float,
) -> Float {
    let mut lth: Float = 0.;
    if nggalgc as ::core::ffi::c_int == 0 as ::core::ffi::c_int {
        *estl_alpha_min = estl_alpha1 as Float;
    } else if nggalgc as ::core::ffi::c_int == Nfdm + 1 as ::core::ffi::c_int {
        *estl_alpha_min = estl_alpha as Float;
    }
    if lg > *lmax {
        *lmax = lg;
    } else {
        *lmax = *lmean + estl_alpha * (*lmax - *lmean);
    }
    if lg < *lmin
        && ngfae as ::core::ffi::c_int == LGPORDER + 1 as ::core::ffi::c_int
        && nggalgc as ::core::ffi::c_int > LGPORDER
    {
        *lmin = lg;
        *estl_alpha_min = estl_alpha as Float;
    } else {
        *lmin = *lmean + *estl_alpha_min * (*lmin - *lmean);
    }
    *lmean = estl_beta * *lmean + estl_beta1 * (0.5f64 * (*lmax + *lmin));
    lth = *lmean + estl_TH * (*lmax - *lmean);
    if lg > lth {
        *x1 = estl_a * *x1 + estl_a1 * lg;
        *level = estl_a * *level + estl_a1 * *x1;
    }
    return lth;
}
