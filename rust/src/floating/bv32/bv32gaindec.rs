extern "C" {
    fn log(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn pow(__x: ::core::ffi::c_double, __y: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn fabs(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    static bv32_lgpecb: [Float; 32];
    static bv32_lgp: [Float; 16];
    static bv32_lgmean: Float;
    static bv32_lgclimit: [Float; 198];
    static bv32_lgpecb_nh: [Float; 31];
}
pub type __int16_t = i16;
pub type int16_t = __int16_t;
pub type Float = ::core::ffi::c_double;
#[no_mangle]
pub unsafe extern "C" fn bv32_gaindec(
    mut lgq: *mut Float,
    mut gidx: int16_t,
    mut lgpm: *mut Float,
    mut prevlg: *mut Float,
    mut level: Float,
    mut nclglim: *mut int16_t,
    mut lctimer: int16_t,
) -> Float {
    let mut gainq: Float = 0.;
    let mut elg: Float = 0.;
    let mut lgc: Float = 0.;
    let mut lgq_nh: Float = 0.;
    let mut i: ::core::ffi::c_int = 0;
    let mut n: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    elg = bv32_lgmean;
    i = 0 as ::core::ffi::c_int;
    while i < LGPORDER {
        elg += bv32_lgp[i as usize] * *lgpm.offset(i as isize);
        i += 1;
    }
    *lgq = bv32_lgpecb[gidx as usize] + elg;
    if (gidx as ::core::ffi::c_int) < LGPECBSZ - 1 as ::core::ffi::c_int {
        lgq_nh = bv32_lgpecb_nh[gidx as usize] + elg;
        if *lgq < MinE && fabs(lgq_nh as ::core::ffi::c_double - MinE) < fabs(*lgq - MinE) {
            *lgq = MinE as Float;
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
        - GCLB as ::core::ffi::c_double)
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
    if lgc > bv32_lgclimit[i as usize]
        && gidx as ::core::ffi::c_int > 0 as ::core::ffi::c_int
        && lctimer as ::core::ffi::c_int == 0 as ::core::ffi::c_int
    {
        *lgq = *prevlg.offset(0 as ::core::ffi::c_int as isize);
        *lgpm.offset(0 as ::core::ffi::c_int as isize) = *lgq - elg;
        *nclglim = (*nclglim as ::core::ffi::c_int + 1 as ::core::ffi::c_int) as int16_t;
        if *nclglim as ::core::ffi::c_int > NCLGLIM_TRAPPED {
            *nclglim = NCLGLIM_TRAPPED as int16_t;
        }
    } else {
        *lgpm.offset(0 as ::core::ffi::c_int as isize) = bv32_lgpecb[gidx as usize];
        *nclglim = 0 as int16_t;
    }
    *prevlg.offset(1 as ::core::ffi::c_int as isize) =
        *prevlg.offset(0 as ::core::ffi::c_int as isize);
    *prevlg.offset(0 as ::core::ffi::c_int as isize) = *lgq;
    gainq = pow(2.0f64, 0.5f64 * *lgq) as Float;
    return gainq;
}
#[no_mangle]
pub unsafe extern "C" fn bv32_gainplc(mut E: Float, mut lgeqm: *mut Float, mut lgqm: *mut Float) {
    let mut k: ::core::ffi::c_int = 0;
    let mut pe: Float = 0.;
    let mut lg: Float = 0.;
    let mut mrlg: Float = 0.;
    let mut elg: Float = 0.;
    let mut lge: Float = 0.;
    pe = INVSFRSZ * E;
    if pe as ::core::ffi::c_double - TMinlg > 0.0f64 {
        lg = (log(pe as ::core::ffi::c_double) / log(2.0f64)) as Float;
    } else {
        lg = Minlg as Float;
    }
    mrlg = lg - bv32_lgmean;
    elg = 0.0f64 as Float;
    k = 0 as ::core::ffi::c_int;
    while k < GPO {
        elg += bv32_lgp[k as usize] * *lgeqm.offset(k as isize);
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
pub const SFRSZ: ::core::ffi::c_int = 40 as ::core::ffi::c_int;
pub const LGPORDER: ::core::ffi::c_int = 16 as ::core::ffi::c_int;
pub const LGPECBSZ: ::core::ffi::c_int = 32 as ::core::ffi::c_int;
pub const INVSFRSZ: Float = 1.0f64 / SFRSZ as Float;
pub const Minlg: ::core::ffi::c_double = -2.0f64;
pub const TMinlg: ::core::ffi::c_double = 0.25f64;
pub const GPO: ::core::ffi::c_int = 16 as ::core::ffi::c_int;
pub const LGLB: ::core::ffi::c_int = -(24 as ::core::ffi::c_int);
pub const GCLB: ::core::ffi::c_int = -(8 as ::core::ffi::c_int);
pub const NGB: ::core::ffi::c_int = 18 as ::core::ffi::c_int;
pub const NGCB: ::core::ffi::c_int = 11 as ::core::ffi::c_int;
pub const MinE: ::core::ffi::c_double = -2.0f64;
pub const NCLGLIM_TRAPPED: ::core::ffi::c_int = 50 as ::core::ffi::c_int;
