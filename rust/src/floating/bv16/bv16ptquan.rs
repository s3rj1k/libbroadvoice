extern "C" {
    static bv16_pp9cb: [Float; 288];
}
pub type Float = ::core::ffi::c_double;
pub const FRSZ: ::core::ffi::c_int = 40 as ::core::ffi::c_int;
pub const MAXPP: ::core::ffi::c_int = 137 as ::core::ffi::c_int;
pub const MAXPP1: ::core::ffi::c_int = MAXPP + 1 as ::core::ffi::c_int;
pub const PPCBSZ: ::core::ffi::c_int = 32 as ::core::ffi::c_int;
pub const XOFF: ::core::ffi::c_int = MAXPP1;
#[no_mangle]
pub unsafe extern "C" fn pitchtapquan(
    mut x: *mut Float,
    mut pp: ::core::ffi::c_int,
    mut b: *mut Float,
    mut re: *mut Float,
) -> ::core::ffi::c_int {
    let mut p: [Float; 9] = [0.; 9];
    let mut t: Float = 0.;
    let mut s0: Float = 0.;
    let mut s1: Float = 0.;
    let mut s2: Float = 0.;
    let mut cormax: Float = 0.;
    let mut cor: Float = 0.;
    let mut t0: Float = 0.;
    let mut t1: Float = 0.;
    let mut t2: Float = 0.;
    let mut xt: *mut Float = ::core::ptr::null_mut::<Float>();
    let mut fp0: *mut Float = ::core::ptr::null_mut::<Float>();
    let mut fp1: *mut Float = ::core::ptr::null_mut::<Float>();
    let mut fp2: *const Float = ::core::ptr::null::<Float>();
    let mut ppm2: ::core::ffi::c_int = 0;
    let mut qidx: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    ppm2 = pp - 2 as ::core::ffi::c_int;
    xt = x.offset(XOFF as isize);
    i = 0 as ::core::ffi::c_int;
    while i < 3 as ::core::ffi::c_int {
        fp0 = xt;
        fp1 = x
            .offset(XOFF as isize)
            .offset(-(ppm2 as isize))
            .offset(-(i as isize))
            .offset(-(1 as ::core::ffi::c_int as isize));
        t = 0 as ::core::ffi::c_int as Float;
        j = 0 as ::core::ffi::c_int;
        while j < FRSZ {
            let fresh0 = fp0;
            fp0 = fp0.offset(1);
            let fresh1 = fp1;
            fp1 = fp1.offset(1);
            t += *fresh0 * *fresh1;
            j += 1;
        }
        p[i as usize] = t;
        i += 1;
    }
    fp0 = x
        .offset(XOFF as isize)
        .offset(-(ppm2 as isize))
        .offset(-(3 as ::core::ffi::c_int as isize));
    let fresh2 = fp0;
    fp0 = fp0.offset(1);
    s0 = *fresh2;
    let fresh3 = fp0;
    fp0 = fp0.offset(1);
    s1 = *fresh3;
    let fresh4 = fp0;
    fp0 = fp0.offset(-1);
    s2 = *fresh4;
    p[8 as ::core::ffi::c_int as usize] = s0 * s0;
    t0 = p[8 as ::core::ffi::c_int as usize];
    p[4 as ::core::ffi::c_int as usize] = s0 * s1;
    t1 = p[4 as ::core::ffi::c_int as usize];
    p[5 as ::core::ffi::c_int as usize] = s0 * s2;
    let fresh5 = fp0;
    fp0 = fp0.offset(1);
    s0 = *fresh5;
    let fresh6 = fp0;
    fp0 = fp0.offset(1);
    s1 = *fresh6;
    let fresh7 = fp0;
    fp0 = fp0.offset(-1);
    s2 = *fresh7;
    t2 = s0 * s0;
    p[8 as ::core::ffi::c_int as usize] += t2;
    p[4 as ::core::ffi::c_int as usize] += s0 * s1;
    p[5 as ::core::ffi::c_int as usize] += s0 * s2;
    i = 0 as ::core::ffi::c_int;
    while i < FRSZ - 2 as ::core::ffi::c_int {
        let fresh8 = fp0;
        fp0 = fp0.offset(1);
        s0 = *fresh8;
        let fresh9 = fp0;
        fp0 = fp0.offset(1);
        s1 = *fresh9;
        let fresh10 = fp0;
        fp0 = fp0.offset(-1);
        s2 = *fresh10;
        p[8 as ::core::ffi::c_int as usize] += s0 * s0;
        p[4 as ::core::ffi::c_int as usize] += s0 * s1;
        p[5 as ::core::ffi::c_int as usize] += s0 * s2;
        i += 1;
    }
    let fresh11 = fp0;
    fp0 = fp0.offset(1);
    s0 = *fresh11;
    let fresh12 = fp0;
    fp0 = fp0.offset(1);
    s1 = *fresh12;
    p[7 as ::core::ffi::c_int as usize] = p[8 as ::core::ffi::c_int as usize] + s0 * s0 - t0;
    p[3 as ::core::ffi::c_int as usize] = p[4 as ::core::ffi::c_int as usize] + s0 * s1 - t1;
    p[6 as ::core::ffi::c_int as usize] = p[7 as ::core::ffi::c_int as usize] + s1 * s1 - t2;
    cormax = -1.0e30f64 as Float;
    fp2 = &raw const bv16_pp9cb as *const Float;
    i = 0 as ::core::ffi::c_int;
    while i < PPCBSZ {
        cor = 0.0f64 as Float;
        fp1 = &raw mut p as *mut Float;
        j = 0 as ::core::ffi::c_int;
        while j < 9 as ::core::ffi::c_int {
            let fresh13 = fp2;
            fp2 = fp2.offset(1);
            let fresh14 = fp1;
            fp1 = fp1.offset(1);
            cor += *fresh13 * *fresh14;
            j += 1;
        }
        if cor > cormax {
            cormax = cor;
            qidx = i;
        }
        i += 1;
    }
    fp2 = (&raw const bv16_pp9cb as *const Float).offset((qidx * 9 as ::core::ffi::c_int) as isize);
    i = 0 as ::core::ffi::c_int;
    while i < 3 as ::core::ffi::c_int {
        *b.offset(i as isize) =
            (*fp2.offset(i as isize) as ::core::ffi::c_double * 0.5f64) as Float;
        i += 1;
    }
    fp0 = x.offset(XOFF as isize);
    fp1 = x
        .offset(XOFF as isize)
        .offset(-(ppm2 as isize))
        .offset(-(1 as ::core::ffi::c_int as isize));
    t = 0 as ::core::ffi::c_int as Float;
    i = 0 as ::core::ffi::c_int;
    while i < FRSZ {
        let fresh15 = fp0;
        fp0 = fp0.offset(1);
        t0 = *fresh15
            - *b.offset(0 as ::core::ffi::c_int as isize)
                * *fp1.offset(0 as ::core::ffi::c_int as isize)
            - *b.offset(1 as ::core::ffi::c_int as isize)
                * *fp1.offset(-(1 as ::core::ffi::c_int) as isize)
            - *b.offset(2 as ::core::ffi::c_int as isize)
                * *fp1.offset(-(2 as ::core::ffi::c_int) as isize);
        fp1 = fp1.offset(1);
        t += t0 * t0;
        i += 1;
    }
    *re = t;
    return qidx;
}
