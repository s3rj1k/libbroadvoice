extern "C" {
    fn sqrt(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
}
pub type Float = ::core::ffi::c_double;
#[no_mangle]
pub unsafe extern "C" fn postfilter(
    mut s: *mut Float,
    mut pp: ::core::ffi::c_int,
    mut ma_a: *mut Float,
    mut b_prv: *mut Float,
    mut pp_prv: *mut ::core::ffi::c_int,
    mut e: *mut Float,
) {
    let mut n: ::core::ffi::c_int = 0;
    let mut gain: Float = 0.;
    let mut w1: Float = 0.;
    let mut w2: Float = 0.;
    let mut ppt: ::core::ffi::c_int = 0;
    let mut pptmin: ::core::ffi::c_int = 0;
    let mut pptmax: ::core::ffi::c_int = 0;
    let mut ppnew: ::core::ffi::c_int = 0;
    let mut Rx0x1Sq: Float = 0.;
    let mut Rx0Rx1: Float = 0.;
    let mut Rx0x1Sqmax: Float = 0.;
    let mut Rx0Rx1max: Float = 0.;
    let mut Rx0x1max: Float = 0.;
    let mut bi0: Float = 0.;
    let mut bi1c: Float = 0.;
    let mut bi1p: Float = 0.;
    let mut Rx0x1: Float = 0.;
    let mut Rx0: Float = 0.;
    let mut Rx1: Float = 0.;
    let mut Rxf: Float = 0.;
    let mut a: Float = 0.;
    let mut b: [Float; 2] = [0.; 2];
    pptmin = pp - DPPQNS;
    pptmax = pp + DPPQNS;
    if pptmin < MINPP {
        pptmin = MINPP;
        pptmax = pptmin + 2 as ::core::ffi::c_int * DPPQNS;
    } else if pptmax > MAXPP {
        pptmax = MAXPP;
        pptmin = pptmax - 2 as ::core::ffi::c_int * DPPQNS;
    }
    Rx0 = 0.0f64 as Float;
    Rx1 = 0.0f64 as Float;
    Rx0x1 = 0.0f64 as Float;
    n = 0 as ::core::ffi::c_int;
    while n < FRSZ {
        Rx0 += *s.offset((XQOFF + n) as isize) * *s.offset((XQOFF + n) as isize);
        Rx1 += *s.offset((XQOFF + n - pptmin) as isize) * *s.offset((XQOFF + n - pptmin) as isize);
        Rx0x1 += *s.offset((XQOFF + n) as isize) * *s.offset((XQOFF + n - pptmin) as isize);
        n += 1;
    }
    ppnew = pptmin;
    Rx0Rx1max = Rx0 * Rx1;
    Rx0x1max = Rx0x1;
    Rx0x1Sqmax = Rx0x1 * Rx0x1;
    ppt = pptmin + 1 as ::core::ffi::c_int;
    while ppt <= pptmax {
        Rx1 -= *s.offset((XQOFF + FRSZ - ppt) as isize) * *s.offset((XQOFF + FRSZ - ppt) as isize);
        Rx1 += *s.offset((XQOFF - ppt) as isize) * *s.offset((XQOFF - ppt) as isize);
        Rx0Rx1 = Rx0 * Rx1;
        Rx0x1 = 0.0f64 as Float;
        n = 0 as ::core::ffi::c_int;
        while n < FRSZ {
            Rx0x1 += *s.offset((XQOFF + n) as isize) * *s.offset((XQOFF + n - ppt) as isize);
            n += 1;
        }
        Rx0x1Sq = Rx0x1 * Rx0x1;
        if Rx0x1Sq * Rx0Rx1max > Rx0x1Sqmax * Rx0Rx1 {
            ppnew = ppt;
            Rx0x1Sqmax = Rx0x1Sq;
            Rx0x1max = Rx0x1;
            Rx0Rx1max = Rx0Rx1;
        }
        ppt += 1;
    }
    if Rx0Rx1max == 0.0f64 || Rx0x1max <= 0.0f64 {
        a = 0.0f64 as Float;
    } else {
        a = (Rx0x1max as ::core::ffi::c_double / sqrt(Rx0Rx1max as ::core::ffi::c_double)) as Float;
    }
    *ma_a = 0.75f64 * *ma_a + 0.25f64 * a;
    if *ma_a < ATHLD1 && a < ATHLD2 {
        a = 0.0f64 as Float;
    }
    b[1 as ::core::ffi::c_int as usize] = ScLTPF * a;
    Rxf = 0.0f64 as Float;
    n = 0 as ::core::ffi::c_int;
    while n < FRSZ {
        *e.offset(n as isize) = *s.offset((XQOFF + n) as isize)
            + b[1 as ::core::ffi::c_int as usize] * *s.offset((XQOFF + n - ppnew) as isize);
        Rxf += *e.offset(n as isize) * *e.offset(n as isize);
        n += 1;
    }
    if Rx0 == 0.0f64 || Rxf == 0.0f64 {
        gain = 1.0f64 as Float;
    } else {
        gain = sqrt(Rx0 as ::core::ffi::c_double / Rxf as ::core::ffi::c_double) as Float;
    }
    b[0 as ::core::ffi::c_int as usize] = gain;
    b[1 as ::core::ffi::c_int as usize] = gain * b[1 as ::core::ffi::c_int as usize];
    n = 0 as ::core::ffi::c_int;
    while n < NINT {
        w1 = (n + 1 as ::core::ffi::c_int) as Float / (NINT + 1 as ::core::ffi::c_int) as Float;
        w2 = 1.0f64 - w1;
        bi0 = w1 * b[0 as ::core::ffi::c_int as usize]
            + w2 * *b_prv.offset(0 as ::core::ffi::c_int as isize);
        bi1c = w1 * b[1 as ::core::ffi::c_int as usize];
        bi1p = w2 * *b_prv.offset(1 as ::core::ffi::c_int as isize);
        *e.offset(n as isize) = bi1c * *s.offset((XQOFF + n - ppnew) as isize)
            + bi1p * *s.offset((XQOFF + n - *pp_prv) as isize)
            + bi0 * *s.offset((XQOFF + n) as isize);
        n += 1;
    }
    n = NINT;
    while n < FRSZ {
        *e.offset(n as isize) = gain * *e.offset(n as isize);
        n += 1;
    }
    *b_prv.offset(0 as ::core::ffi::c_int as isize) = b[0 as ::core::ffi::c_int as usize];
    *b_prv.offset(1 as ::core::ffi::c_int as isize) = b[1 as ::core::ffi::c_int as usize];
    *pp_prv = ppnew;
}
pub const FRSZ: ::core::ffi::c_int = 40 as ::core::ffi::c_int;
pub const MAXPP: ::core::ffi::c_int = 137 as ::core::ffi::c_int;
pub const MINPP: ::core::ffi::c_int = 10 as ::core::ffi::c_int;
pub const MAXPP1: ::core::ffi::c_int = MAXPP + 1 as ::core::ffi::c_int;
pub const XQOFF: ::core::ffi::c_int = MAXPP + 1 as ::core::ffi::c_int;
pub const DPPQNS: ::core::ffi::c_int = 4 as ::core::ffi::c_int;
pub const NINT: ::core::ffi::c_int = 20 as ::core::ffi::c_int;
pub const ATHLD1: ::core::ffi::c_double = 0.55f64;
pub const ATHLD2: ::core::ffi::c_double = 0.80f64;
pub const ScLTPF: ::core::ffi::c_double = 0.3f64;
