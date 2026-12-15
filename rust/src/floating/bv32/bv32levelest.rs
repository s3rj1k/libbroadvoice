pub type Float = ::core::ffi::c_double;
pub const estl_alpha: ::core::ffi::c_double = 8191.0f64 / 8192.0f64;
pub const estl_beta: ::core::ffi::c_double = 1023.0f64 / 1024.0f64;
pub const estl_beta1: ::core::ffi::c_double = 1.0f64 - estl_beta;
pub const estl_a: ::core::ffi::c_double = 511.0f64 / 512.0f64;
pub const estl_a1: ::core::ffi::c_double =
    1 as ::core::ffi::c_int as ::core::ffi::c_double - estl_a;
pub const estl_TH: ::core::ffi::c_double = 0.2f64;
#[no_mangle]
pub unsafe extern "C" fn bv32_estlevel(
    mut lg: Float,
    mut level: *mut Float,
    mut lmax: *mut Float,
    mut lmin: *mut Float,
    mut lmean: *mut Float,
    mut x1: *mut Float,
) -> Float {
    let mut lth: Float = 0.;
    if lg > *lmax {
        *lmax = lg;
    } else {
        *lmax = *lmean + estl_alpha * (*lmax - *lmean);
    }
    if lg < *lmin {
        *lmin = lg;
    } else {
        *lmin = *lmean + estl_alpha * (*lmin - *lmean);
    }
    *lmean = estl_beta * *lmean + estl_beta1 * (0.5f64 * (*lmax + *lmin));
    lth = *lmean + estl_TH * (*lmax - *lmean);
    if lg > lth {
        *x1 = estl_a * *x1 + estl_a1 * lg;
        *level = estl_a * *level + estl_a1 * *x1;
    }
    return lth;
}
