extern "C" {
    fn pow(__x: ::core::ffi::c_double, __y: ::core::ffi::c_double) -> ::core::ffi::c_double;
    static bv16_idxord: [::core::ffi::c_int; 16];
    static bv16_lgpecb: [Float; 16];
    static bv16_lgp: [Float; 8];
    static bv16_lgmean: Float;
    static bv16_lgclimit: [Float; 216];
}
pub type Float = ::core::ffi::c_double;
#[no_mangle]
pub unsafe extern "C" fn gainquan(
    mut gainq: *mut Float,
    mut lg: Float,
    mut lgpm: *mut Float,
    mut prevlg: *mut Float,
    mut level: Float,
) -> ::core::ffi::c_int {
    let mut elg: Float = 0.;
    let mut lgpe: Float = 0.;
    let mut limit: Float = 0.;
    let mut dmin: Float = 0.;
    let mut d: Float = 0.;
    let mut i: ::core::ffi::c_int = 0;
    let mut n: ::core::ffi::c_int = 0;
    let mut gidx: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut p_gidx: *const ::core::ffi::c_int = ::core::ptr::null::<::core::ffi::c_int>();
    elg = bv16_lgmean;
    i = 0 as ::core::ffi::c_int;
    while i < LGPORDER {
        elg += bv16_lgp[i as usize] * *lgpm.offset(i as isize);
        i += 1;
    }
    lgpe = lg - elg;
    dmin = 1e30f64 as Float;
    p_gidx = &raw const bv16_idxord as *const ::core::ffi::c_int;
    i = 0 as ::core::ffi::c_int;
    while i < LGPECBSZ {
        let fresh0 = p_gidx;
        p_gidx = p_gidx.offset(1);
        d = lgpe - bv16_lgpecb[*fresh0 as usize];
        if d < 0.0f64 {
            d = -d;
        }
        if d < dmin {
            dmin = d;
            gidx = i;
        }
        i += 1;
    }
    *gainq = bv16_lgpecb[bv16_idxord[gidx as usize] as usize] + elg;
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
    limit = *prevlg.offset(0 as ::core::ffi::c_int as isize) + bv16_lgclimit[i as usize];
    while *gainq > limit && gidx > 0 as ::core::ffi::c_int {
        gidx -= 1 as ::core::ffi::c_int;
        *gainq = bv16_lgpecb[bv16_idxord[gidx as usize] as usize] + elg;
    }
    gidx = bv16_idxord[gidx as usize];
    *prevlg.offset(1 as ::core::ffi::c_int as isize) =
        *prevlg.offset(0 as ::core::ffi::c_int as isize);
    *prevlg.offset(0 as ::core::ffi::c_int as isize) = *gainq;
    i = LGPORDER - 1 as ::core::ffi::c_int;
    while i > 0 as ::core::ffi::c_int {
        *lgpm.offset(i as isize) = *lgpm.offset((i - 1 as ::core::ffi::c_int) as isize);
        i -= 1;
    }
    *lgpm.offset(0 as ::core::ffi::c_int as isize) = bv16_lgpecb[gidx as usize];
    *gainq = pow(2.0f64, 0.5f64 * *gainq) as Float;
    return gidx;
}
pub const LGPORDER: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
pub const LGPECBSZ: ::core::ffi::c_int = 16 as ::core::ffi::c_int;
pub const LGLB: ::core::ffi::c_int = -(24 as ::core::ffi::c_int);
pub const LGCLB: ::core::ffi::c_int = -(8 as ::core::ffi::c_int);
pub const NGB: ::core::ffi::c_int = 18 as ::core::ffi::c_int;
pub const NGCB: ::core::ffi::c_int = 12 as ::core::ffi::c_int;
