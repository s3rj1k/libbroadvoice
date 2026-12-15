extern "C" {
    fn malloc(__size: size_t) -> *mut ::core::ffi::c_void;
    fn free(__ptr: *mut ::core::ffi::c_void);
    fn apfilter(
        a: *const Float,
        m: ::core::ffi::c_int,
        x: *mut Float,
        y: *mut Float,
        lg: ::core::ffi::c_int,
        mem: *mut Float,
        update: int16_t,
    );
    fn lsp2a(lsp: *mut Float, a: *mut Float);
    static bv16_cccb: [Float; 64];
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
    fn excdec_w_LT_synth(
        ltsym: *mut Float,
        idx: *mut int16_t,
        gainq: Float,
        b: *mut Float,
        pp: int16_t,
        cb: *const Float,
        EE: *mut Float,
    );
    fn gaindec(
        lgq: *mut Float,
        gidx: int16_t,
        lgpm: *mut Float,
        prevlg: *mut Float,
        level: Float,
        nggalgc: *mut int16_t,
        lg_el: *mut Float,
    ) -> Float;
    fn lspdec(lspq: *mut Float, lspidx: *mut int16_t, lsppm: *mut Float, lspq_last: *mut Float);
    fn bv16_pp3dec(idx: int16_t, b: *mut Float);
    fn Fcopy(y: *mut Float, x: *mut Float, size: ::core::ffi::c_int);
    fn Fzero(x: *mut Float, size: ::core::ffi::c_int);
    fn F2s(s: *mut int16_t, f: *mut Float, size: ::core::ffi::c_int);
    fn postfilter(
        s: *mut Float,
        pp: ::core::ffi::c_int,
        ma_a: *mut Float,
        b_prv: *mut Float,
        pp_prv: *mut ::core::ffi::c_int,
        e: *mut Float,
    );
    fn bv16_bitunpack(PackedStream: *const uint8_t, BitStruct: *mut BV16_Bit_Stream);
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct BV16_Bit_Stream {
    pub lspidx: [int16_t; 2],
    pub ppidx: int16_t,
    pub bqidx: int16_t,
    pub gidx: int16_t,
    pub qvidx: [int16_t; 10],
}
pub type bv16_decode_state_t = bv16_decode_state_s;
pub const LPCO: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
#[no_mangle]
pub unsafe extern "C" fn bv16_decode_init(
    mut s: *mut bv16_decode_state_t,
) -> *mut bv16_decode_state_t {
    let mut i: ::core::ffi::c_int = 0;
    if s.is_null() {
        s = malloc(::core::mem::size_of::<bv16_decode_state_t>() as size_t)
            as *mut bv16_decode_state_t;
        if s.is_null() {
            return ::core::ptr::null_mut::<bv16_decode_state_t>();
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
    Fzero(&raw mut (*s).xq as *mut Float, XQOFF);
    Fzero(&raw mut (*s).lgpm as *mut Float, LGPORDER);
    Fzero(&raw mut (*s).lsppm as *mut Float, LPCO * LSPPORDER);
    Fzero(&raw mut (*s).prevlg as *mut Float, 2 as ::core::ffi::c_int);
    (*s).pp_last = 50 as int16_t;
    (*s).cfecount = 0 as int16_t;
    (*s).idum = 0 as uint32_t;
    (*s).per = 0 as ::core::ffi::c_int as Float;
    (*s).E = 0.0f64 as Float;
    i = 0 as ::core::ffi::c_int;
    while i < LPCO {
        (*s).atplc[(i + 1 as ::core::ffi::c_int) as usize] = 0.0f64 as Float;
        i += 1;
    }
    (*s).ngfae = (LGPORDER + 1 as ::core::ffi::c_int) as int16_t;
    (*s).lmax = -100.0f64 as Float;
    (*s).lmin = 100.0f64 as Float;
    (*s).lmean = 12.5f64 as Float;
    (*s).x1 = 17.0f64 as Float;
    (*s).level = 17.0f64 as Float;
    (*s).nggalgc = (Nfdm + 1 as ::core::ffi::c_int) as int16_t;
    (*s).estl_alpha_min = estl_alpha as Float;
    (*s).ma_a = 0.0f64 as Float;
    (*s).b_prv[0 as ::core::ffi::c_int as usize] = 1.0f64 as Float;
    (*s).b_prv[1 as ::core::ffi::c_int as usize] = 0.0f64 as Float;
    (*s).pp_prv = 100 as ::core::ffi::c_int;
    return s;
}
#[no_mangle]
pub unsafe extern "C" fn bv16_decode(
    mut ds: *mut bv16_decode_state_t,
    mut amp: *mut int16_t,
    mut in_0: *const uint8_t,
    mut len: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut xq: [Float; 178] = [0.; 178];
    let mut ltsym: [Float; 178] = [0.; 178];
    let mut a: [Float; 9] = [0.; 9];
    let mut lspq: [Float; 8] = [0.; 8];
    let mut bq: [Float; 3] = [0.; 3];
    let mut gainq: Float = 0.;
    let mut lgq: Float = 0.;
    let mut lg_el: Float = 0.;
    let mut xpf: [Float; 40] = [0.; 40];
    let mut pp: int16_t = 0;
    let mut bss: Float = 0.;
    let mut E: Float = 0.;
    let mut bs: BV16_Bit_Stream = BV16_Bit_Stream {
        lspidx: [0; 2],
        ppidx: 0,
        bqidx: 0,
        gidx: 0,
        qvidx: [0; 10],
    };
    let mut ii: ::core::ffi::c_int = 0;
    let mut outlen: ::core::ffi::c_int = 0;
    outlen = 0 as ::core::ffi::c_int;
    ii = 0 as ::core::ffi::c_int;
    while ii < len {
        bv16_bitunpack(in_0.offset(ii as isize) as *const uint8_t, &raw mut bs);
        if (*ds).cfecount as ::core::ffi::c_int != 0 as ::core::ffi::c_int {
            (*ds).ngfae = 1 as int16_t;
        } else {
            (*ds).ngfae += 1;
            if (*ds).ngfae as ::core::ffi::c_int > LGPORDER {
                (*ds).ngfae = (LGPORDER + 1 as ::core::ffi::c_int) as int16_t;
            }
        }
        (*ds).cfecount = 0 as int16_t;
        pp = (bs.ppidx as ::core::ffi::c_int + MINPP) as int16_t;
        lspdec(
            &raw mut lspq as *mut Float,
            &raw mut bs.lspidx as *mut int16_t,
            &raw mut (*ds).lsppm as *mut Float,
            &raw mut (*ds).lsplast as *mut Float,
        );
        lsp2a(&raw mut lspq as *mut Float, &raw mut a as *mut Float);
        Fcopy(
            &raw mut (*ds).lsplast as *mut Float,
            &raw mut lspq as *mut Float,
            LPCO,
        );
        bv16_pp3dec(bs.bqidx, &raw mut bq as *mut Float);
        gainq = gaindec(
            &raw mut lgq,
            bs.gidx,
            &raw mut (*ds).lgpm as *mut Float,
            &raw mut (*ds).prevlg as *mut Float,
            (*ds).level,
            &raw mut (*ds).nggalgc,
            &raw mut lg_el,
        );
        Fcopy(
            &raw mut ltsym as *mut Float,
            &raw mut (*ds).ltsym as *mut Float,
            LTMOFF,
        );
        Fcopy(
            &raw mut xq as *mut Float,
            &raw mut (*ds).xq as *mut Float,
            XQOFF,
        );
        excdec_w_LT_synth(
            &raw mut ltsym as *mut Float,
            &raw mut bs.qvidx as *mut int16_t,
            gainq,
            &raw mut bq as *mut Float,
            pp,
            &raw const bv16_cccb as *const Float,
            &raw mut E,
        );
        (*ds).E = E;
        apfilter(
            &raw mut a as *mut Float,
            LPCO,
            (&raw mut ltsym as *mut Float).offset(LTMOFF as isize),
            (&raw mut xq as *mut Float).offset(XQOFF as isize),
            FRSZ,
            &raw mut (*ds).stsym as *mut Float,
            1 as int16_t,
        );
        (*ds).pp_last = pp;
        Fcopy(
            &raw mut (*ds).xq as *mut Float,
            (&raw mut xq as *mut Float).offset(FRSZ as isize),
            XQOFF,
        );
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
        estlevel(
            lg_el,
            &raw mut (*ds).level,
            &raw mut (*ds).lmax,
            &raw mut (*ds).lmin,
            &raw mut (*ds).lmean,
            &raw mut (*ds).x1,
            (*ds).ngfae,
            (*ds).nggalgc,
            &raw mut (*ds).estl_alpha_min,
        );
        postfilter(
            &raw mut xq as *mut Float,
            pp as ::core::ffi::c_int,
            &raw mut (*ds).ma_a,
            &raw mut (*ds).b_prv as *mut Float,
            &raw mut (*ds).pp_prv,
            &raw mut xpf as *mut Float,
        );
        F2s(
            amp.offset(outlen as isize) as *mut int16_t,
            &raw mut xpf as *mut Float,
            FRSZ,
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
        ii += 10 as ::core::ffi::c_int;
    }
    return outlen;
}
#[no_mangle]
pub unsafe extern "C" fn bv16_decode_new() -> *mut bv16_decode_state_t {
    let mut s: *mut bv16_decode_state_t = ::core::ptr::null_mut::<bv16_decode_state_t>();
    s = malloc(::core::mem::size_of::<bv16_decode_state_t>() as size_t) as *mut bv16_decode_state_t;
    if s.is_null() {
        return ::core::ptr::null_mut::<bv16_decode_state_t>();
    }
    bv16_decode_init(s);
    return s;
}
#[no_mangle]
pub unsafe extern "C" fn bv16_decode_release(
    mut s: *mut bv16_decode_state_t,
) -> ::core::ffi::c_int {
    return 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn bv16_decode_free(mut s: *mut bv16_decode_state_t) -> ::core::ffi::c_int {
    free(s as *mut ::core::ffi::c_void);
    return 0 as ::core::ffi::c_int;
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const FRSZ: ::core::ffi::c_int = 40 as ::core::ffi::c_int;
pub const MAXPP: ::core::ffi::c_int = 137 as ::core::ffi::c_int;
pub const MINPP: ::core::ffi::c_int = 10 as ::core::ffi::c_int;
pub const MAXPP1: ::core::ffi::c_int = MAXPP + 1 as ::core::ffi::c_int;
pub const LGPORDER: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
pub const LSPPORDER: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
pub const estl_alpha: ::core::ffi::c_double = 4095.0f64 / 4096.0f64;
pub const Nfdm: ::core::ffi::c_int = 100 as ::core::ffi::c_int;
pub const XQOFF: ::core::ffi::c_int = MAXPP + 1 as ::core::ffi::c_int;
pub const LTMOFF: ::core::ffi::c_int = MAXPP + 1 as ::core::ffi::c_int;
