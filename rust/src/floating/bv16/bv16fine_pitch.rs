pub type Float = ::core::ffi::c_double;
pub const FRSZ: ::core::ffi::c_int = 40 as ::core::ffi::c_int;
pub const MAXPP: ::core::ffi::c_int = 137 as ::core::ffi::c_int;
pub const MINPP: ::core::ffi::c_int = 10 as ::core::ffi::c_int;
pub const MAXPP1: ::core::ffi::c_int = MAXPP + 1 as ::core::ffi::c_int;
pub const XOFF: ::core::ffi::c_int = MAXPP1;
pub const DECF: ::core::ffi::c_int = 4 as ::core::ffi::c_int;
pub const FS: ::core::ffi::c_int = XOFF + 1 as ::core::ffi::c_int;
pub const FE: ::core::ffi::c_int = XOFF + FRSZ;
pub const DEV: ::core::ffi::c_int = DECF - 1 as ::core::ffi::c_int;
#[no_mangle]
pub unsafe extern "C" fn refinepitch(
    mut x: *mut Float,
    mut cpp: ::core::ffi::c_int,
    mut ppt: *mut Float,
) -> ::core::ffi::c_int {
    let mut cor: Float = 0.;
    let mut cor2: Float = 0.;
    let mut energy: Float = 0.;
    let mut cormax: Float = 0.;
    let mut cor2max: Float = 0.;
    let mut energymax: Float = 0.;
    let mut fp0: *mut Float = ::core::ptr::null_mut::<Float>();
    let mut fp1: *mut Float = ::core::ptr::null_mut::<Float>();
    let mut fp2: *mut Float = ::core::ptr::null_mut::<Float>();
    let mut fp3: *mut Float = ::core::ptr::null_mut::<Float>();
    let mut lb: ::core::ffi::c_int = 0;
    let mut ub: ::core::ffi::c_int = 0;
    let mut pp: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    if cpp >= MAXPP {
        cpp = MAXPP - 1 as ::core::ffi::c_int;
    }
    if cpp < MINPP {
        cpp = MINPP;
    }
    lb = cpp - DEV;
    if lb < MINPP {
        lb = MINPP;
    }
    ub = cpp + DEV;
    if ub >= MAXPP {
        ub = MAXPP - 1 as ::core::ffi::c_int;
    }
    i = lb;
    fp0 = x
        .offset(FS as isize)
        .offset(-(1 as ::core::ffi::c_int as isize));
    fp1 = x
        .offset(FS as isize)
        .offset(-(1 as ::core::ffi::c_int as isize))
        .offset(-(i as isize));
    energy = 0.0f64 as Float;
    cor = energy;
    j = 0 as ::core::ffi::c_int;
    while j < FE - FS + 1 as ::core::ffi::c_int {
        energy += *fp1 * *fp1;
        let fresh0 = fp0;
        fp0 = fp0.offset(1);
        let fresh1 = fp1;
        fp1 = fp1.offset(1);
        cor += *fresh0 * *fresh1;
        j += 1;
    }
    pp = i;
    cormax = cor;
    cor2max = cor * cor;
    energymax = energy;
    fp0 = x
        .offset(FE as isize)
        .offset(-(lb as isize))
        .offset(-(1 as ::core::ffi::c_int as isize));
    fp1 = x
        .offset(FS as isize)
        .offset(-(lb as isize))
        .offset(-(2 as ::core::ffi::c_int as isize));
    i = lb + 1 as ::core::ffi::c_int;
    while i <= ub {
        fp2 = x
            .offset(FS as isize)
            .offset(-(1 as ::core::ffi::c_int as isize));
        fp3 = x
            .offset(FS as isize)
            .offset(-(i as isize))
            .offset(-(1 as ::core::ffi::c_int as isize));
        cor = 0.0f64 as Float;
        j = 0 as ::core::ffi::c_int;
        while j < FE - FS + 1 as ::core::ffi::c_int {
            let fresh2 = fp2;
            fp2 = fp2.offset(1);
            let fresh3 = fp3;
            fp3 = fp3.offset(1);
            cor += *fresh2 * *fresh3;
            j += 1;
        }
        cor2 = cor * cor;
        energy += *fp1 * *fp1 - *fp0 * *fp0;
        fp0 = fp0.offset(-1);
        fp1 = fp1.offset(-1);
        if cor2 * energymax > cor2max * energy {
            pp = i;
            cormax = cor;
            cor2max = cor2;
            energymax = energy;
        }
        i += 1;
    }
    *ppt = (if energymax != 0 as ::core::ffi::c_int as Float {
        cormax as ::core::ffi::c_double / energymax as ::core::ffi::c_double
    } else {
        0.0f64
    }) as Float;
    return pp;
}
