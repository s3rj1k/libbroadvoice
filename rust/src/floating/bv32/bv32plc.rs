extern "C" {
    fn sqrt(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn Fcopy(y: *mut Float, x: *mut Float, size: ::core::ffi::c_int);
    fn apfilter(
        a: *const Float,
        m: ::core::ffi::c_int,
        x: *mut Float,
        y: *mut Float,
        lg: ::core::ffi::c_int,
        mem: *mut Float,
        update: int16_t,
    );
    fn bv32_estlevel(
        lg: Float,
        level: *mut Float,
        lmax: *mut Float,
        lmin: *mut Float,
        lmean: *mut Float,
        x1: *mut Float,
    ) -> Float;
    fn bv32_gainplc(E: Float, lgeqm: *mut Float, lgqm: *mut Float);
    fn bv32_lspplc(lspq: *mut Float, lsppm: *mut Float);
}
pub type __int16_t = i16;
pub type __uint32_t = u32;
pub type int16_t = __int16_t;
pub type uint32_t = __uint32_t;
pub type Float = ::core::ffi::c_double;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct bv32_decode_state_s {
    pub stsym: [Float; 8],
    pub ltsym: [Float; 266],
    pub lsppm: [Float; 64],
    pub lgpm: [Float; 16],
    pub lsplast: [Float; 8],
    pub dezfm: [Float; 1],
    pub depfm: [Float; 1],
    pub cfecount: int16_t,
    pub idum: uint32_t,
    pub E: Float,
    pub scplcg: Float,
    pub per: Float,
    pub atplc: [Float; 9],
    pub pp_last: int16_t,
    pub prevlg: [Float; 2],
    pub lgq_last: Float,
    pub bq_last: [Float; 3],
    pub lmax: Float,
    pub lmin: Float,
    pub lmean: Float,
    pub x1: Float,
    pub level: Float,
    pub nclglim: int16_t,
    pub lctimer: int16_t,
}
pub type bv32_decode_state_t = bv32_decode_state_s;
pub const LPCO: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
#[no_mangle]
pub unsafe extern "C" fn bv32_fillin(
    mut ds: *mut bv32_decode_state_t,
    mut amp: *mut int16_t,
    mut len: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut n: ::core::ffi::c_int = 0;
    let mut i_sf: ::core::ffi::c_int = 0;
    let mut r: [Float; 40] = [0.; 40];
    let mut E: Float = 0.;
    let mut gain: Float = 0.;
    let mut tmp: Float = 0.;
    let mut xq: [Float; 40] = [0.; 40];
    let mut d: [Float; 346] = [0.; 346];
    Fcopy(
        &raw mut d as *mut Float,
        &raw mut (*ds).ltsym as *mut Float,
        LTMOFF,
    );
    if ((*ds).cfecount as ::core::ffi::c_int) < HoldPLCG + AttnPLCG - 1 as ::core::ffi::c_int {
        (*ds).cfecount += 1;
    }
    i_sf = 0 as ::core::ffi::c_int;
    while i_sf < FECNSF {
        E = 0.0f64 as Float;
        n = 0 as ::core::ffi::c_int;
        while n < SFRSZ {
            (*ds).idum = (1664525 as ::core::ffi::c_long * (*ds).idum as ::core::ffi::c_long
                + 1013904223 as ::core::ffi::c_long) as uint32_t;
            r[n as usize] = (((*ds).idum >> 16 as ::core::ffi::c_int) as ::core::ffi::c_double
                - 32767.0f64) as Float;
            E += r[n as usize] * r[n as usize];
            n += 1;
        }
        (*ds).scplcg = ScPLCG_a + ScPLCG_b * (*ds).per;
        if (*ds).scplcg > ScPLCGmax {
            (*ds).scplcg = ScPLCGmax as Float;
        } else if (*ds).scplcg < ScPLCGmin {
            (*ds).scplcg = ScPLCGmin as Float;
        }
        gain = ((*ds).scplcg as ::core::ffi::c_double
            * sqrt((*ds).E as ::core::ffi::c_double / E as ::core::ffi::c_double))
            as Float;
        n = 0 as ::core::ffi::c_int;
        while n < SFRSZ {
            d[(LTMOFF + i_sf * SFRSZ + n) as usize] = gain * r[n as usize];
            d[(LTMOFF + i_sf * SFRSZ + n) as usize] += (*ds).bq_last
                [0 as ::core::ffi::c_int as usize]
                * d[(LTMOFF + i_sf * SFRSZ + n - (*ds).pp_last as ::core::ffi::c_int
                    + 1 as ::core::ffi::c_int) as usize];
            d[(LTMOFF + i_sf * SFRSZ + n) as usize] += (*ds).bq_last
                [1 as ::core::ffi::c_int as usize]
                * d[(LTMOFF + i_sf * SFRSZ + n - (*ds).pp_last as ::core::ffi::c_int) as usize];
            d[(LTMOFF + i_sf * SFRSZ + n) as usize] += (*ds).bq_last
                [2 as ::core::ffi::c_int as usize]
                * d[(LTMOFF + i_sf * SFRSZ + n
                    - (*ds).pp_last as ::core::ffi::c_int
                    - 1 as ::core::ffi::c_int) as usize];
            n += 1;
        }
        apfilter(
            &raw mut (*ds).atplc as *mut Float,
            LPCO,
            (&raw mut d as *mut Float)
                .offset((i_sf * SFRSZ) as isize)
                .offset(LTMOFF as isize),
            &raw mut xq as *mut Float,
            SFRSZ,
            &raw mut (*ds).stsym as *mut Float,
            1 as int16_t,
        );
        n = 0 as ::core::ffi::c_int;
        while n < SFRSZ {
            tmp = xq[n as usize] + PEAPFC * (*ds).dezfm[0 as ::core::ffi::c_int as usize]
                - PEAZFC * (*ds).depfm[0 as ::core::ffi::c_int as usize];
            (*ds).dezfm[0 as ::core::ffi::c_int as usize] = xq[n as usize];
            (*ds).depfm[0 as ::core::ffi::c_int as usize] = tmp;
            if tmp >= 0 as ::core::ffi::c_int as Float {
                tmp += 0.5f64;
            } else {
                tmp -= 0.5f64;
            }
            if tmp > 32767.0f64 {
                tmp = 32767.0f64 as Float;
            } else if tmp < -32768.0f64 {
                tmp = -32768.0f64 as Float;
            }
            *amp.offset((i_sf * SFRSZ + n) as isize) = tmp as int16_t;
            n += 1;
        }
        bv32_gainplc(
            (*ds).E,
            &raw mut (*ds).lgpm as *mut Float,
            &raw mut (*ds).prevlg as *mut Float,
        );
        bv32_estlevel(
            (*ds).prevlg[0 as ::core::ffi::c_int as usize],
            &raw mut (*ds).level,
            &raw mut (*ds).lmax,
            &raw mut (*ds).lmin,
            &raw mut (*ds).lmean,
            &raw mut (*ds).x1,
        );
        i_sf += 1;
    }
    Fcopy(
        &raw mut (*ds).ltsym as *mut Float,
        (&raw mut d as *mut Float).offset(FRSZ as isize),
        LTMOFF,
    );
    bv32_lspplc(
        &raw mut (*ds).lsplast as *mut Float,
        &raw mut (*ds).lsppm as *mut Float,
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
    return FRSZ;
}
pub const FRSZ: ::core::ffi::c_int = 80 as ::core::ffi::c_int;
pub const MAXPP: ::core::ffi::c_int = 265 as ::core::ffi::c_int;
pub const SFRSZ: ::core::ffi::c_int = 40 as ::core::ffi::c_int;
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
pub const PEAPFC: ::core::ffi::c_double = 0.75f64;
pub const PEAZFC: ::core::ffi::c_double = 0.5f64;
pub const FECNSF: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const LTMOFF: ::core::ffi::c_int = MAXPP1;
