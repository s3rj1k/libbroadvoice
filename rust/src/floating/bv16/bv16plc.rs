extern "C" {
    fn sqrt(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn apfilter(
        a: *const Float,
        m: ::core::ffi::c_int,
        x: *mut Float,
        y: *mut Float,
        lg: ::core::ffi::c_int,
        mem: *mut Float,
        update: int16_t,
    );
    fn estlevel(
        lg: Float,
        level: *mut Float,
        lmax: *mut Float,
        lmin: *mut Float,
        lmean: *mut Float,
        x1: *mut Float,
        ngfae: int16_t,
        nggalgc: int16_t,
        estl_alpha_min: *mut Float,
    ) -> Float;
    fn gainplc(E: Float, lgeqm: *mut Float, lgqm: *mut Float);
    fn lspplc(lspq: *mut Float, lsppm: *mut Float);
    fn Fcopy(y: *mut Float, x: *mut Float, size: ::core::ffi::c_int);
    fn F2s(s: *mut int16_t, f: *mut Float, size: ::core::ffi::c_int);
    fn postfilter(
        s: *mut Float,
        pp: ::core::ffi::c_int,
        ma_a: *mut Float,
        b_prv: *mut Float,
        pp_prv: *mut ::core::ffi::c_int,
        e: *mut Float,
    );
}
pub type __int16_t = i16;
pub type __uint32_t = u32;
pub type int16_t = __int16_t;
pub type uint32_t = __uint32_t;
pub type Float = ::core::ffi::c_double;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct bv16_decode_state_s {
    pub stsym: [Float; 8],
    pub ltsym: [Float; 138],
    pub lsppm: [Float; 64],
    pub lgpm: [Float; 8],
    pub lsplast: [Float; 8],
    pub prevlg: [Float; 2],
    pub lmax: Float,
    pub lmin: Float,
    pub lmean: Float,
    pub x1: Float,
    pub level: Float,
    pub pp_last: int16_t,
    pub ngfae: int16_t,
    pub bq_last: [Float; 3],
    pub nggalgc: int16_t,
    pub estl_alpha_min: Float,
    pub cfecount: int16_t,
    pub idum: uint32_t,
    pub E: Float,
    pub per: Float,
    pub atplc: [Float; 9],
    pub ma_a: Float,
    pub b_prv: [Float; 2],
    pub xq: [Float; 138],
    pub pp_prv: ::core::ffi::c_int,
}
pub type bv16_decode_state_t = bv16_decode_state_s;
pub const LPCO: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
#[no_mangle]
pub unsafe extern "C" fn bv16_fillin(
    mut ds: *mut bv16_decode_state_t,
    mut amp: *mut int16_t,
    mut len: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut n: ::core::ffi::c_int = 0;
    let mut r: [Float; 40] = [0.; 40];
    let mut E: Float = 0.;
    let mut gain: Float = 0.;
    let mut scplcg: Float = 0.;
    let mut xq: [Float; 178] = [0.; 178];
    let mut s: [Float; 40] = [0.; 40];
    let mut d: [Float; 178] = [0.; 178];
    let mut sq: *mut Float = ::core::ptr::null_mut::<Float>();
    Fcopy(
        &raw mut d as *mut Float,
        &raw mut (*ds).ltsym as *mut Float,
        LTMOFF,
    );
    Fcopy(
        &raw mut xq as *mut Float,
        &raw mut (*ds).xq as *mut Float,
        XQOFF,
    );
    sq = (&raw mut xq as *mut Float).offset(XQOFF as isize);
    if ((*ds).cfecount as ::core::ffi::c_int) < HoldPLCG + AttnPLCG - 1 as ::core::ffi::c_int {
        (*ds).cfecount += 1;
    }
    (*ds).ngfae = 0 as int16_t;
    E = 0.0f64 as Float;
    n = 0 as ::core::ffi::c_int;
    while n < FRSZ {
        (*ds).idum = (1664525 as ::core::ffi::c_long * (*ds).idum as ::core::ffi::c_long
            + 1013904223 as ::core::ffi::c_long) as uint32_t;
        r[n as usize] = (((*ds).idum >> 16 as ::core::ffi::c_int) as ::core::ffi::c_double
            - 32767.0f64) as Float;
        E += r[n as usize] * r[n as usize];
        n += 1;
    }
    scplcg = ScPLCG_a + ScPLCG_b * (*ds).per;
    if scplcg > ScPLCGmax {
        scplcg = ScPLCGmax as Float;
    } else if scplcg < ScPLCGmin {
        scplcg = ScPLCGmin as Float;
    }
    gain = (scplcg as ::core::ffi::c_double
        * sqrt((*ds).E as ::core::ffi::c_double / E as ::core::ffi::c_double)) as Float;
    n = 0 as ::core::ffi::c_int;
    while n < FRSZ {
        d[(LTMOFF + n) as usize] = gain * r[n as usize];
        d[(LTMOFF + n) as usize] += (*ds).bq_last[0 as ::core::ffi::c_int as usize]
            * d[(LTMOFF + n - (*ds).pp_last as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
                as usize];
        d[(LTMOFF + n) as usize] += (*ds).bq_last[1 as ::core::ffi::c_int as usize]
            * d[(LTMOFF + n - (*ds).pp_last as ::core::ffi::c_int) as usize];
        d[(LTMOFF + n) as usize] += (*ds).bq_last[2 as ::core::ffi::c_int as usize]
            * d[(LTMOFF + n - (*ds).pp_last as ::core::ffi::c_int - 1 as ::core::ffi::c_int)
                as usize];
        n += 1;
    }
    apfilter(
        &raw mut (*ds).atplc as *mut Float,
        LPCO,
        (&raw mut d as *mut Float).offset(LTMOFF as isize),
        sq,
        FRSZ,
        &raw mut (*ds).stsym as *mut Float,
        1 as int16_t,
    );
    Fcopy(
        &raw mut (*ds).ltsym as *mut Float,
        (&raw mut d as *mut Float).offset(FRSZ as isize),
        LTMOFF,
    );
    lspplc(
        &raw mut (*ds).lsplast as *mut Float,
        &raw mut (*ds).lsppm as *mut Float,
    );
    gainplc(
        (*ds).E,
        &raw mut (*ds).lgpm as *mut Float,
        &raw mut (*ds).prevlg as *mut Float,
    );
    estlevel(
        (*ds).prevlg[0 as ::core::ffi::c_int as usize],
        &raw mut (*ds).level,
        &raw mut (*ds).lmax,
        &raw mut (*ds).lmin,
        &raw mut (*ds).lmean,
        &raw mut (*ds).x1,
        (*ds).ngfae,
        (*ds).nggalgc,
        &raw mut (*ds).estl_alpha_min,
    );
    if (*ds).cfecount as ::core::ffi::c_int >= HoldPLCG {
        gain = 1.0f64
            - AttnFacPLCG
                * ((*ds).cfecount as ::core::ffi::c_int - (HoldPLCG - 1 as ::core::ffi::c_int))
                    as Float;
        (*ds).bq_last[0 as ::core::ffi::c_int as usize] =
            gain * (*ds).bq_last[0 as ::core::ffi::c_int as usize];
        (*ds).bq_last[1 as ::core::ffi::c_int as usize] =
            gain * (*ds).bq_last[1 as ::core::ffi::c_int as usize];
        (*ds).bq_last[2 as ::core::ffi::c_int as usize] =
            gain * (*ds).bq_last[2 as ::core::ffi::c_int as usize];
        (*ds).E = gain * gain * (*ds).E;
    }
    postfilter(
        &raw mut xq as *mut Float,
        (*ds).pp_last as ::core::ffi::c_int,
        &raw mut (*ds).ma_a,
        &raw mut (*ds).b_prv as *mut Float,
        &raw mut (*ds).pp_prv,
        &raw mut s as *mut Float,
    );
    F2s(amp, &raw mut s as *mut Float, FRSZ);
    Fcopy(
        &raw mut (*ds).xq as *mut Float,
        (&raw mut xq as *mut Float).offset(FRSZ as isize),
        XQOFF,
    );
    return FRSZ;
}
pub const FRSZ: ::core::ffi::c_int = 40 as ::core::ffi::c_int;
pub const MAXPP: ::core::ffi::c_int = 137 as ::core::ffi::c_int;
pub const MAXPP1: ::core::ffi::c_int = MAXPP + 1 as ::core::ffi::c_int;
pub const ScPLCGmin: ::core::ffi::c_double = 0.1f64;
pub const ScPLCGmax: ::core::ffi::c_double = 0.9f64;
pub const PePLCGmin: ::core::ffi::c_double = 0.5f64;
pub const PePLCGmax: ::core::ffi::c_double = 0.9f64;
pub const ScPLCG_b: ::core::ffi::c_double = (ScPLCGmin - ScPLCGmax) / (PePLCGmax - PePLCGmin);
pub const ScPLCG_a: ::core::ffi::c_double = ScPLCGmin - ScPLCG_b * PePLCGmax;
pub const HoldPLCG: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
pub const AttnPLCG: ::core::ffi::c_int = 50 as ::core::ffi::c_int;
pub const AttnFacPLCG: Float = 1.0f64 / AttnPLCG as Float;
pub const XQOFF: ::core::ffi::c_int = MAXPP + 1 as ::core::ffi::c_int;
pub const LTMOFF: ::core::ffi::c_int = MAXPP + 1 as ::core::ffi::c_int;
