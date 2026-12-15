extern "C" {
    fn malloc(__size: size_t) -> *mut ::core::ffi::c_void;
    fn free(__ptr: *mut ::core::ffi::c_void);
    fn Fcopy(y: *mut Float, x: *mut Float, size: ::core::ffi::c_int);
    fn Fzero(x: *mut Float, size: ::core::ffi::c_int);
    fn F2s(s: *mut int16_t, f: *mut Float, size: ::core::ffi::c_int);
    fn apfilter(
        a: *const Float,
        m: ::core::ffi::c_int,
        x: *mut Float,
        y: *mut Float,
        lg: ::core::ffi::c_int,
        mem: *mut Float,
        update: int16_t,
    );
    fn azfilter(
        a: *const Float,
        m: ::core::ffi::c_int,
        x: *mut Float,
        y: *mut Float,
        lg: ::core::ffi::c_int,
        mem: *mut Float,
        update: int16_t,
    );
    fn lsp2a(lsp: *mut Float, a: *mut Float);
    static bv32_a_pre: [Float; 2];
    static bv32_b_pre: [Float; 2];
    fn bv32_estlevel(
        lg: Float,
        level: *mut Float,
        lmax: *mut Float,
        lmin: *mut Float,
        lmean: *mut Float,
        x1: *mut Float,
    ) -> Float;
    fn bv32_excdec_w_LT_synth(
        ltsymd: *mut Float,
        idx: *mut int16_t,
        gainq: *mut Float,
        b: *mut Float,
        pp: int16_t,
        EE: *mut Float,
    );
    fn bv32_gaindec(
        lgq: *mut Float,
        gidx: int16_t,
        lgpm: *mut Float,
        prevlg: *mut Float,
        level: Float,
        nclglim: *mut int16_t,
        lctimer: int16_t,
    ) -> Float;
    fn bv32_lspdec(
        lspq: *mut Float,
        lspidx: *mut int16_t,
        lsppm: *mut Float,
        lspq_last: *mut Float,
    );
    fn bv32_pp3dec(idx: int16_t, b: *mut Float);
    fn bv32_bitunpack(PackedStream: *const uint8_t, BitStruct: *mut BV32_Bit_Stream);
}
pub type __uint8_t = u8;
pub type __int16_t = i16;
pub type __uint32_t = u32;
pub type int16_t = __int16_t;
pub type uint8_t = __uint8_t;
pub type uint32_t = __uint32_t;
pub type size_t = usize;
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct BV32_Bit_Stream {
    pub lspidx: [int16_t; 3],
    pub ppidx: int16_t,
    pub bqidx: int16_t,
    pub gidx: [int16_t; 2],
    pub qvidx: [int16_t; 20],
}
pub type bv32_decode_state_t = bv32_decode_state_s;
pub const LPCO: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
#[no_mangle]
pub unsafe extern "C" fn bv32_decode_init(
    mut s: *mut bv32_decode_state_t,
) -> *mut bv32_decode_state_t {
    let mut i: ::core::ffi::c_int = 0;
    if s.is_null() {
        s = malloc(::core::mem::size_of::<bv32_decode_state_t>() as size_t)
            as *mut bv32_decode_state_t;
        if s.is_null() {
            return ::core::ptr::null_mut::<bv32_decode_state_t>();
        }
    }
    i = 0 as ::core::ffi::c_int;
    while i < LPCO {
        (*s).lsplast[i as usize] =
            (i + 1 as ::core::ffi::c_int) as Float / (LPCO + 1 as ::core::ffi::c_int) as Float;
        i += 1;
    }
    Fzero(&raw mut (*s).stsym as *mut Float, LPCO);
    Fzero(&raw mut (*s).ltsym as *mut Float, LTMOFF);
    Fzero(&raw mut (*s).lgpm as *mut Float, LGPORDER);
    Fzero(&raw mut (*s).lsppm as *mut Float, LPCO * LSPPORDER);
    Fzero(&raw mut (*s).dezfm as *mut Float, PFO);
    Fzero(&raw mut (*s).depfm as *mut Float, PFO);
    (*s).cfecount = 0 as int16_t;
    (*s).idum = 0 as uint32_t;
    (*s).scplcg = 1.0f64 as Float;
    (*s).per = 0 as ::core::ffi::c_int as Float;
    (*s).E = 0.0f64 as Float;
    i = 0 as ::core::ffi::c_int;
    while i < LPCO {
        (*s).atplc[(i + 1 as ::core::ffi::c_int) as usize] = 0.0f64 as Float;
        i += 1;
    }
    (*s).pp_last = 100 as int16_t;
    (*s).prevlg[0 as ::core::ffi::c_int as usize] = MinE as Float;
    (*s).prevlg[1 as ::core::ffi::c_int as usize] = MinE as Float;
    (*s).lgq_last = MinE as Float;
    (*s).lmax = -100.0f64 as Float;
    (*s).lmin = 100.0f64 as Float;
    (*s).lmean = 8.0f64 as Float;
    (*s).x1 = 13.5f64 as Float;
    (*s).level = 13.5f64 as Float;
    (*s).nclglim = 0 as int16_t;
    (*s).lctimer = 0 as int16_t;
    return s;
}
#[no_mangle]
pub unsafe extern "C" fn bv32_decode(
    mut ds: *mut bv32_decode_state_t,
    mut amp: *mut int16_t,
    mut in_0: *const uint8_t,
    mut len: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut xq: [Float; 80] = [0.; 80];
    let mut ltsym: [Float; 346] = [0.; 346];
    let mut a: [Float; 9] = [0.; 9];
    let mut lspq: [Float; 8] = [0.; 8];
    let mut bq: [Float; 3] = [0.; 3];
    let mut gainq: [Float; 2] = [0.; 2];
    let mut lgq: [Float; 2] = [0.; 2];
    let mut E: Float = 0.;
    let mut pp: int16_t = 0;
    let mut i: int16_t = 0;
    let mut bss: Float = 0.;
    let mut bs: BV32_Bit_Stream = BV32_Bit_Stream {
        lspidx: [0; 3],
        ppidx: 0,
        bqidx: 0,
        gidx: [0; 2],
        qvidx: [0; 20],
    };
    let mut ii: ::core::ffi::c_int = 0;
    let mut outlen: ::core::ffi::c_int = 0;
    outlen = 0 as ::core::ffi::c_int;
    ii = 0 as ::core::ffi::c_int;
    while ii < len {
        bv32_bitunpack(in_0.offset(ii as isize) as *const uint8_t, &raw mut bs);
        (*ds).cfecount = 0 as int16_t;
        bv32_lspdec(
            &raw mut lspq as *mut Float,
            &raw mut bs.lspidx as *mut int16_t,
            &raw mut (*ds).lsppm as *mut Float,
            &raw mut (*ds).lsplast as *mut Float,
        );
        lsp2a(&raw mut lspq as *mut Float, &raw mut a as *mut Float);
        pp = (bs.ppidx as ::core::ffi::c_int + MINPP) as int16_t;
        bv32_pp3dec(bs.bqidx, &raw mut bq as *mut Float);
        i = 0 as int16_t;
        while (i as ::core::ffi::c_int) < NSF {
            gainq[i as usize] = bv32_gaindec(
                (&raw mut lgq as *mut Float).offset(i as ::core::ffi::c_int as isize),
                bs.gidx[i as usize],
                &raw mut (*ds).lgpm as *mut Float,
                &raw mut (*ds).prevlg as *mut Float,
                (*ds).level,
                &raw mut (*ds).nclglim,
                (*ds).lctimer,
            );
            if (*ds).lctimer as ::core::ffi::c_int > 0 as ::core::ffi::c_int {
                (*ds).lctimer =
                    ((*ds).lctimer as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as int16_t;
            }
            if (*ds).nclglim as ::core::ffi::c_int == NCLGLIM_TRAPPED {
                (*ds).lctimer = LEVEL_CONVERGENCE_TIME as int16_t;
            }
            bv32_estlevel(
                (*ds).prevlg[0 as ::core::ffi::c_int as usize],
                &raw mut (*ds).level,
                &raw mut (*ds).lmax,
                &raw mut (*ds).lmin,
                &raw mut (*ds).lmean,
                &raw mut (*ds).x1,
            );
            i += 1;
        }
        Fcopy(
            &raw mut ltsym as *mut Float,
            &raw mut (*ds).ltsym as *mut Float,
            LTMOFF,
        );
        bv32_excdec_w_LT_synth(
            &raw mut ltsym as *mut Float,
            &raw mut bs.qvidx as *mut int16_t,
            &raw mut gainq as *mut Float,
            &raw mut bq as *mut Float,
            pp,
            &raw mut E,
        );
        (*ds).E = E;
        apfilter(
            &raw mut a as *mut Float,
            LPCO,
            (&raw mut ltsym as *mut Float).offset(LTMOFF as isize),
            &raw mut xq as *mut Float,
            FRSZ,
            &raw mut (*ds).stsym as *mut Float,
            1 as int16_t,
        );
        (*ds).pp_last = pp;
        Fcopy(
            &raw mut (*ds).ltsym as *mut Float,
            (&raw mut ltsym as *mut Float).offset(FRSZ as isize),
            LTMOFF,
        );
        Fcopy(
            &raw mut (*ds).bq_last as *mut Float,
            &raw mut bq as *mut Float,
            3 as ::core::ffi::c_int,
        );
        (*ds).lgq_last = 0.5f64
            * (lgq[0 as ::core::ffi::c_int as usize] + lgq[1 as ::core::ffi::c_int as usize]);
        azfilter(
            &raw const bv32_a_pre as *const Float,
            PFO,
            &raw mut xq as *mut Float,
            &raw mut xq as *mut Float,
            FRSZ,
            &raw mut (*ds).dezfm as *mut Float,
            1 as int16_t,
        );
        apfilter(
            &raw const bv32_b_pre as *const Float,
            PFO,
            &raw mut xq as *mut Float,
            &raw mut xq as *mut Float,
            FRSZ,
            &raw mut (*ds).depfm as *mut Float,
            1 as int16_t,
        );
        F2s(
            amp.offset(outlen as isize) as *mut int16_t,
            &raw mut xq as *mut Float,
            FRSZ,
        );
        Fcopy(
            &raw mut (*ds).lsplast as *mut Float,
            &raw mut lspq as *mut Float,
            LPCO,
        );
        Fcopy(
            &raw mut (*ds).atplc as *mut Float,
            &raw mut a as *mut Float,
            LPCO + 1 as ::core::ffi::c_int,
        );
        bss = bq[0 as ::core::ffi::c_int as usize]
            + bq[1 as ::core::ffi::c_int as usize]
            + bq[2 as ::core::ffi::c_int as usize];
        if bss > 1.0f64 {
            bss = 1.0f64 as Float;
        } else if bss < 0.0f64 {
            bss = 0.0f64 as Float;
        }
        (*ds).per = 0.5f64 * (*ds).per + 0.5f64 * bss;
        outlen += FRSZ;
        ii += 20 as ::core::ffi::c_int;
    }
    return outlen;
}
#[no_mangle]
pub unsafe extern "C" fn bv32_decode_new() -> *mut bv32_decode_state_t {
    let mut s: *mut bv32_decode_state_t = ::core::ptr::null_mut::<bv32_decode_state_t>();
    s = malloc(::core::mem::size_of::<bv32_decode_state_t>() as size_t) as *mut bv32_decode_state_t;
    if s.is_null() {
        return ::core::ptr::null_mut::<bv32_decode_state_t>();
    }
    bv32_decode_init(s);
    return s;
}
#[no_mangle]
pub unsafe extern "C" fn bv32_decode_release(
    mut s: *mut bv32_decode_state_t,
) -> ::core::ffi::c_int {
    return 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn bv32_decode_free(mut s: *mut bv32_decode_state_t) -> ::core::ffi::c_int {
    free(s as *mut ::core::ffi::c_void);
    return 0 as ::core::ffi::c_int;
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const FRSZ: ::core::ffi::c_int = 80 as ::core::ffi::c_int;
pub const MAXPP: ::core::ffi::c_int = 265 as ::core::ffi::c_int;
pub const MINPP: ::core::ffi::c_int = 10 as ::core::ffi::c_int;
pub const NSF: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const MAXPP1: ::core::ffi::c_int = MAXPP + 1 as ::core::ffi::c_int;
pub const LGPORDER: ::core::ffi::c_int = 16 as ::core::ffi::c_int;
pub const LSPPORDER: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
pub const MinE: ::core::ffi::c_double = -2.0f64;
pub const PFO: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const LTMOFF: ::core::ffi::c_int = MAXPP1;
pub const NCLGLIM_TRAPPED: ::core::ffi::c_int = 50 as ::core::ffi::c_int;
pub const LEVEL_CONVERGENCE_TIME: ::core::ffi::c_int = 100 as ::core::ffi::c_int;
