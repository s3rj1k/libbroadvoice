extern "C" {
    fn log(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn pow(__x: ::core::ffi::c_double, __y: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn fabs(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    static bv16_lgpecb: [Float; 16];
    static bv16_lgp: [Float; 8];
    static bv16_lgmean: Float;
    static bv16_lgclimit: [Float; 216];
    static bv16_lgpecb_nh: [Float; 15];
}
pub type __int16_t = i16;
pub type int16_t = __int16_t;
pub type Float = ::core::ffi::c_double;
#[no_mangle]
pub unsafe extern "C" fn gaindec(
    mut lgq: *mut Float,
    mut gidx: int16_t,
    mut lgpm: *mut Float,
    mut prevlg: *mut Float,
    mut level: Float,
    mut nggalgc: *mut int16_t,
    mut lg_el: *mut Float,
) -> Float {
    let mut gainq: Float = 0.;
    let mut elg: Float = 0.;
    let mut lgc: Float = 0.;
    let mut lgq_nh: Float = 0.;
    let mut i: ::core::ffi::c_int = 0;
    let mut n: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    elg = 0 as ::core::ffi::c_int as Float;
    i = 0 as ::core::ffi::c_int;
    while i < LGPORDER {
        elg += bv16_lgp[i as usize] * *lgpm.offset(i as isize);
        i += 1;
    }
    elg += bv16_lgmean;
    *lgq = bv16_lgpecb[gidx as usize] + elg;
    if (gidx as ::core::ffi::c_int) < LGPECBSZ - 1 as ::core::ffi::c_int {
        lgq_nh = bv16_lgpecb_nh[gidx as usize] + elg;
        if *lgq < 0.0f64 && fabs(lgq_nh as ::core::ffi::c_double) < fabs(*lgq) {
            *lgq = 0.0f64 as Float;
        }
    }
    i = ((*prevlg.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_double
        - level as ::core::ffi::c_double
        - LGLB as ::core::ffi::c_double)
        * 0.5f64) as ::core::ffi::c_int;
    if i >= NGB {
        i = NGB - 1 as ::core::ffi::c_int;
    } else if i < 0 as ::core::ffi::c_int {
        i = 0 as ::core::ffi::c_int;
    }
    n = ((*prevlg.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_double
        - *prevlg.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_double
        - LGCLB as ::core::ffi::c_double)
        * 0.5f64) as ::core::ffi::c_int;
    if n >= NGCB {
        n = NGCB - 1 as ::core::ffi::c_int;
    } else if n < 0 as ::core::ffi::c_int {
        n = 0 as ::core::ffi::c_int;
    }
    i = i * NGCB + n;
    k = LGPORDER - 1 as ::core::ffi::c_int;
    while k > 0 as ::core::ffi::c_int {
        *lgpm.offset(k as isize) = *lgpm.offset((k - 1 as ::core::ffi::c_int) as isize);
        k -= 1;
    }
    lgc = *lgq - *prevlg.offset(0 as ::core::ffi::c_int as isize);
    if lgc > bv16_lgclimit[i as usize] && gidx as ::core::ffi::c_int > 0 as ::core::ffi::c_int {
        *lgq = *prevlg.offset(0 as ::core::ffi::c_int as isize);
        *lgpm.offset(0 as ::core::ffi::c_int as isize) = *lgq - elg;
        *nggalgc = 0 as int16_t;
        *lg_el = bv16_lgclimit[i as usize] + *prevlg.offset(0 as ::core::ffi::c_int as isize);
    } else {
        *lgpm.offset(0 as ::core::ffi::c_int as isize) = bv16_lgpecb[gidx as usize];
        *nggalgc = (*nggalgc as ::core::ffi::c_int + 1 as ::core::ffi::c_int) as int16_t;
        if *nggalgc as ::core::ffi::c_int > Nfdm {
            *nggalgc = (Nfdm + 1 as ::core::ffi::c_int) as int16_t;
        }
        *lg_el = *lgq;
    }
    *prevlg.offset(1 as ::core::ffi::c_int as isize) =
        *prevlg.offset(0 as ::core::ffi::c_int as isize);
    *prevlg.offset(0 as ::core::ffi::c_int as isize) = *lgq;
    gainq = pow(2.0f64, 0.5f64 * *lgq) as Float;
    return gainq;
}
#[no_mangle]
pub unsafe extern "C" fn gaindec_fe(mut lgq_last: Float, mut lgpm: *mut Float) -> Float {
    let mut elg: Float = 0.;
    let mut i: ::core::ffi::c_int = 0;
    elg = 0.0f64;
    i = 0 as ::core::ffi::c_int;
    while i < LGPORDER {
        elg += bv16_lgp[i as usize] * *lgpm.offset(i as isize);
        i += 1;
    }
    i = LGPORDER - 1 as ::core::ffi::c_int;
    while i > 0 as ::core::ffi::c_int {
        *lgpm.offset(i as isize) = *lgpm.offset((i - 1 as ::core::ffi::c_int) as isize);
        i -= 1;
    }
    *lgpm.offset(0 as ::core::ffi::c_int as isize) = lgq_last - bv16_lgmean - elg;
    return lgq_last;
}
#[no_mangle]
pub unsafe extern "C" fn gainplc(mut E: Float, mut lgeqm: *mut Float, mut lgqm: *mut Float) {
    let mut k: ::core::ffi::c_int = 0;
    let mut pe: Float = 0.;
    let mut lg: Float = 0.;
    let mut mrlg: Float = 0.;
    let mut elg: Float = 0.;
    let mut lge: Float = 0.;
    pe = INVFRSZ * E;
    if pe as ::core::ffi::c_double - TMinlg > 0.0f64 {
        lg = (log(pe as ::core::ffi::c_double) / log(2.0f64)) as Float;
    } else {
        lg = Minlg as Float;
    }
    mrlg = lg - bv16_lgmean;
    elg = 0.0f64 as Float;
    k = 0 as ::core::ffi::c_int;
    while k < GPO {
        elg += bv16_lgp[k as usize] * *lgeqm.offset(k as isize);
        k += 1;
    }
    lge = mrlg - elg;
    k = GPO - 1 as ::core::ffi::c_int;
    while k > 0 as ::core::ffi::c_int {
        *lgeqm.offset(k as isize) = *lgeqm.offset((k - 1 as ::core::ffi::c_int) as isize);
        k -= 1;
    }
    *lgeqm.offset(0 as ::core::ffi::c_int as isize) = lge;
    *lgqm.offset(1 as ::core::ffi::c_int as isize) = *lgqm.offset(0 as ::core::ffi::c_int as isize);
    *lgqm.offset(0 as ::core::ffi::c_int as isize) = lg;
}
pub const FRSZ: ::core::ffi::c_int = 40 as ::core::ffi::c_int;
pub const LGPORDER: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
pub const LGPECBSZ: ::core::ffi::c_int = 16 as ::core::ffi::c_int;
pub const INVFRSZ: Float = 1.0f64 / FRSZ as Float;
pub const GPO: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
pub const Minlg: ::core::ffi::c_double = 0.0f64;
pub const TMinlg: ::core::ffi::c_double = 1.0f64;
pub const Nfdm: ::core::ffi::c_int = 100 as ::core::ffi::c_int;
pub const LGLB: ::core::ffi::c_int = -(24 as ::core::ffi::c_int);
pub const LGCLB: ::core::ffi::c_int = -(8 as ::core::ffi::c_int);
pub const NGB: ::core::ffi::c_int = 18 as ::core::ffi::c_int;
pub const NGCB: ::core::ffi::c_int = 12 as ::core::ffi::c_int;
