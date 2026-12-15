extern "C" {
    fn malloc(__size: size_t) -> *mut ::core::ffi::c_void;
    fn free(__ptr: *mut ::core::ffi::c_void);
    fn log(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn Fcopy(y: *mut Float, x: *mut Float, size: ::core::ffi::c_int);
    fn Fzero(x: *mut Float, size: ::core::ffi::c_int);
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
    fn Autocor(
        r: *mut Float,
        x: *mut Float,
        window: *const Float,
        l_window: ::core::ffi::c_int,
        m: ::core::ffi::c_int,
    );
    fn Levinson(r: *mut Float, a: *mut Float, old_a: *mut Float, m: ::core::ffi::c_int);
    fn a2lsp(pc: *mut Float, lsp: *mut Float, old_lsp: *mut Float);
    fn lsp2a(lsp: *mut Float, a: *mut Float);
    static bwel: [Float; 9];
    static STWAL: [Float; 9];
    static bv16_winl: [Float; 160];
    static bv16_sstwin: [Float; 9];
    static bv16_gfsz: [Float; 9];
    static bv16_gfsp: [Float; 9];
    static bv16_hpfa: [Float; 3];
    static bv16_hpfb: [Float; 3];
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
    fn coarsepitch(
        xw: *mut Float,
        xwd: *mut Float,
        dfm: *mut Float,
        cpplast: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn refinepitch(x: *mut Float, cpp: ::core::ffi::c_int, ppt: *mut Float) -> ::core::ffi::c_int;
    fn pitchtapquan(
        x: *mut Float,
        pp: ::core::ffi::c_int,
        b: *mut Float,
        re: *mut Float,
    ) -> ::core::ffi::c_int;
    fn excquan(
        idx: *mut int16_t,
        s: *mut Float,
        aq: *mut Float,
        fsz: *mut Float,
        fsp: *mut Float,
        b: *mut Float,
        beta: Float,
        stsym: *mut Float,
        ltsym: *mut Float,
        ltnfm: *mut Float,
        stnfz: *mut Float,
        stnfp: *mut Float,
        cb: *mut Float,
        pp: ::core::ffi::c_int,
    );
    fn gainquan(
        gainq: *mut Float,
        lg: Float,
        lgpm: *mut Float,
        prevlg: *mut Float,
        level: Float,
    ) -> ::core::ffi::c_int;
    fn lspquan(lspq: *mut Float, lspidx: *mut int16_t, lsp: *mut Float, lsppm: *mut Float);
    fn bv16_bitpack(
        PackedStream: *mut uint8_t,
        BitStruct: *mut BV16_Bit_Stream,
    ) -> ::core::ffi::c_int;
}
pub type __uint8_t = u8;
pub type __int16_t = i16;
pub type int16_t = __int16_t;
pub type uint8_t = __uint8_t;
pub type size_t = usize;
pub type Float = ::core::ffi::c_double;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct bv16_encode_state_s {
    pub x: [Float; 138],
    pub xwd: [Float; 55],
    pub dq: [Float; 138],
    pub dfm: [Float; 4],
    pub stpem: [Float; 8],
    pub stwpm: [Float; 8],
    pub stsym: [Float; 8],
    pub ltsym: [Float; 178],
    pub ltnfm: [Float; 178],
    pub lsplast: [Float; 8],
    pub lsppm: [Float; 64],
    pub lgpm: [Float; 8],
    pub hpfzm: [Float; 2],
    pub hpfpm: [Float; 2],
    pub prevlg: [Float; 2],
    pub lmax: Float,
    pub lmin: Float,
    pub lmean: Float,
    pub x1: Float,
    pub level: Float,
    pub cpplast: ::core::ffi::c_int,
    pub old_A: [Float; 9],
    pub stnfz: [Float; 8],
    pub stnfp: [Float; 8],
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
pub type bv16_encode_state_t = bv16_encode_state_s;
pub const LPCO: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
#[no_mangle]
pub unsafe extern "C" fn bv16_encode_init(
    mut s: *mut bv16_encode_state_t,
) -> *mut bv16_encode_state_t {
    let mut k: ::core::ffi::c_int = 0;
    if s.is_null() {
        s = malloc(::core::mem::size_of::<bv16_encode_state_t>() as size_t)
            as *mut bv16_encode_state_t;
        if s.is_null() {
            return ::core::ptr::null_mut::<bv16_encode_state_t>();
        }
    }
    Fzero(&raw mut (*s).lgpm as *mut Float, LGPORDER);
    (*s).old_A[0 as ::core::ffi::c_int as usize] = 1.0f64 as Float;
    Fzero(
        (&raw mut (*s).old_A as *mut Float).offset(1 as ::core::ffi::c_int as isize),
        LPCO,
    );
    k = 0 as ::core::ffi::c_int;
    while k < LPCO {
        (*s).lsplast[k as usize] =
            (k + 1 as ::core::ffi::c_int) as Float / (LPCO + 1 as ::core::ffi::c_int) as Float;
        k += 1;
    }
    Fzero(&raw mut (*s).lsppm as *mut Float, LPCO * LSPPORDER);
    Fzero(&raw mut (*s).x as *mut Float, XOFF);
    Fzero(&raw mut (*s).xwd as *mut Float, XDOFF);
    Fzero(&raw mut (*s).dq as *mut Float, XOFF);
    Fzero(&raw mut (*s).stpem as *mut Float, LPCO);
    Fzero(&raw mut (*s).stwpm as *mut Float, LPCO);
    Fzero(&raw mut (*s).dfm as *mut Float, DFO);
    Fzero(&raw mut (*s).stsym as *mut Float, LPCO);
    Fzero(&raw mut (*s).stnfz as *mut Float, NSTORDER);
    Fzero(&raw mut (*s).stnfp as *mut Float, NSTORDER);
    Fzero(&raw mut (*s).ltsym as *mut Float, MAXPP1 + FRSZ);
    Fzero(&raw mut (*s).ltnfm as *mut Float, MAXPP1 + FRSZ);
    Fzero(&raw mut (*s).hpfzm as *mut Float, HPO);
    Fzero(&raw mut (*s).hpfpm as *mut Float, HPO);
    Fzero(&raw mut (*s).prevlg as *mut Float, 2 as ::core::ffi::c_int);
    (*s).cpplast = 12 as ::core::ffi::c_int * cpp_scale;
    (*s).lmax = -100.0f64 as Float;
    (*s).lmin = 100.0f64 as Float;
    (*s).lmean = 12.5f64 as Float;
    (*s).x1 = 17.0f64 as Float;
    (*s).level = 17.0f64 as Float;
    return s;
}
#[no_mangle]
pub unsafe extern "C" fn bv16_encode_new() -> *mut bv16_encode_state_t {
    let mut s: *mut bv16_encode_state_t = ::core::ptr::null_mut::<bv16_encode_state_t>();
    s = malloc(::core::mem::size_of::<bv16_encode_state_t>() as size_t) as *mut bv16_encode_state_t;
    if s.is_null() {
        return ::core::ptr::null_mut::<bv16_encode_state_t>();
    }
    bv16_encode_init(s);
    return s;
}
#[no_mangle]
pub unsafe extern "C" fn bv16_encode(
    mut cs: *mut bv16_encode_state_t,
    mut out: *mut uint8_t,
    mut amp: *const int16_t,
    mut len: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut x: [Float; 178] = [0.; 178];
    let mut dq: [Float; 178] = [0.; 178];
    let mut xw: [Float; 40] = [0.; 40];
    let mut r: [Float; 9] = [0.; 9];
    let mut a: [Float; 9] = [0.; 9];
    let mut aw: [Float; 9] = [0.; 9];
    let mut fsz: [Float; 9] = [0.; 9];
    let mut fsp: [Float; 9] = [0.; 9];
    let mut lsp: [Float; 8] = [0.; 8];
    let mut lspq: [Float; 8] = [0.; 8];
    let mut cbs: [Float; 64] = [0.; 64];
    let mut bq: [Float; 3] = [0.; 3];
    let mut beta: Float = 0.;
    let mut gainq: Float = 0.;
    let mut lg: Float = 0.;
    let mut ppt: Float = 0.;
    let mut dummy: Float = 0.;
    let mut pp: ::core::ffi::c_int = 0;
    let mut cpp: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut bs: BV16_Bit_Stream = BV16_Bit_Stream {
        lspidx: [0; 2],
        ppidx: 0,
        bqidx: 0,
        gidx: 0,
        qvidx: [0; 10],
    };
    let mut ii: ::core::ffi::c_int = 0;
    let mut outlen: ::core::ffi::c_int = 0;
    let mut outp: *mut uint8_t = out;
    outlen = 0 as ::core::ffi::c_int;
    ii = 0 as ::core::ffi::c_int;
    while ii < len {
        Fcopy(
            &raw mut x as *mut Float,
            &raw mut (*cs).x as *mut Float,
            XOFF,
        );
        i = 0 as ::core::ffi::c_int;
        while i < FRSZ {
            x[(XOFF + i) as usize] = *amp.offset((ii + i) as isize) as Float;
            i += 1;
        }
        azfilter(
            &raw const bv16_hpfb as *const Float,
            HPO,
            (&raw mut x as *mut Float).offset(XOFF as isize),
            (&raw mut x as *mut Float).offset(XOFF as isize),
            FRSZ,
            &raw mut (*cs).hpfzm as *mut Float,
            1 as int16_t,
        );
        apfilter(
            &raw const bv16_hpfa as *const Float,
            HPO,
            (&raw mut x as *mut Float).offset(XOFF as isize),
            (&raw mut x as *mut Float).offset(XOFF as isize),
            FRSZ,
            &raw mut (*cs).hpfpm as *mut Float,
            1 as int16_t,
        );
        Fcopy(
            &raw mut (*cs).x as *mut Float,
            (&raw mut x as *mut Float).offset(FRSZ as isize),
            XOFF,
        );
        Autocor(
            &raw mut r as *mut Float,
            (&raw mut x as *mut Float)
                .offset(LX as isize)
                .offset(-(WINSZ as isize)),
            &raw const bv16_winl as *const Float,
            WINSZ,
            NSTORDER,
        );
        i = 0 as ::core::ffi::c_int;
        while i <= NSTORDER {
            r[i as usize] *= bv16_sstwin[i as usize];
            i += 1;
        }
        Levinson(
            &raw mut r as *mut Float,
            &raw mut a as *mut Float,
            &raw mut (*cs).old_A as *mut Float,
            LPCO,
        );
        i = 0 as ::core::ffi::c_int;
        while i <= NSTORDER {
            fsz[i as usize] = a[i as usize] * bv16_gfsz[i as usize];
            fsp[i as usize] = a[i as usize] * bv16_gfsp[i as usize];
            i += 1;
        }
        i = 0 as ::core::ffi::c_int;
        while i <= LPCO {
            a[i as usize] *= bwel[i as usize];
            i += 1;
        }
        a2lsp(
            &raw mut a as *mut Float,
            &raw mut lsp as *mut Float,
            &raw mut (*cs).lsplast as *mut Float,
        );
        lspquan(
            &raw mut lspq as *mut Float,
            &raw mut bs.lspidx as *mut int16_t,
            &raw mut lsp as *mut Float,
            &raw mut (*cs).lsppm as *mut Float,
        );
        lsp2a(&raw mut lspq as *mut Float, &raw mut a as *mut Float);
        Fcopy(
            &raw mut dq as *mut Float,
            &raw mut (*cs).dq as *mut Float,
            XOFF,
        );
        azfilter(
            &raw mut a as *mut Float,
            LPCO,
            (&raw mut x as *mut Float).offset(XOFF as isize),
            (&raw mut dq as *mut Float).offset(XOFF as isize),
            FRSZ,
            &raw mut (*cs).stpem as *mut Float,
            1 as int16_t,
        );
        i = 0 as ::core::ffi::c_int;
        while i <= LPCO {
            aw[i as usize] = STWAL[i as usize] * a[i as usize];
            i += 1;
        }
        apfilter(
            &raw mut aw as *mut Float,
            LPCO,
            (&raw mut dq as *mut Float).offset(XOFF as isize),
            &raw mut xw as *mut Float,
            FRSZ,
            &raw mut (*cs).stwpm as *mut Float,
            1 as int16_t,
        );
        cpp = coarsepitch(
            &raw mut xw as *mut Float,
            &raw mut (*cs).xwd as *mut Float,
            &raw mut (*cs).dfm as *mut Float,
            (*cs).cpplast,
        );
        (*cs).cpplast = cpp;
        pp = refinepitch(&raw mut dq as *mut Float, cpp, &raw mut ppt);
        bs.ppidx = (pp - MINPP) as int16_t;
        bs.bqidx = pitchtapquan(
            &raw mut dq as *mut Float,
            pp,
            &raw mut bq as *mut Float,
            &raw mut lg,
        ) as int16_t;
        if ppt > 1.0f64 {
            beta = LTWFL as Float;
        } else if ppt < 0.0f64 {
            beta = 0.0f64 as Float;
        } else {
            beta = LTWFL * ppt;
        }
        lg = (if lg < FRSZ as Float {
            0 as ::core::ffi::c_int as ::core::ffi::c_double
        } else {
            log(lg as ::core::ffi::c_double / FRSZ as ::core::ffi::c_double) / log(2.0f64)
        }) as Float;
        bs.gidx = gainquan(
            &raw mut gainq,
            lg,
            &raw mut (*cs).lgpm as *mut Float,
            &raw mut (*cs).prevlg as *mut Float,
            (*cs).level,
        ) as int16_t;
        dummy = estl_alpha as Float;
        estlevel(
            (*cs).prevlg[0 as ::core::ffi::c_int as usize],
            &raw mut (*cs).level,
            &raw mut (*cs).lmax,
            &raw mut (*cs).lmin,
            &raw mut (*cs).lmean,
            &raw mut (*cs).x1,
            (LGPORDER + 1 as ::core::ffi::c_int) as int16_t,
            (Nfdm + 1 as ::core::ffi::c_int) as int16_t,
            &raw mut dummy,
        );
        i = 0 as ::core::ffi::c_int;
        while i < VDIM * CBSZ {
            cbs[i as usize] = gainq * bv16_cccb[i as usize];
            i += 1;
        }
        excquan(
            &raw mut bs.qvidx as *mut int16_t,
            (&raw mut x as *mut Float).offset(XOFF as isize),
            &raw mut a as *mut Float,
            &raw mut fsz as *mut Float,
            &raw mut fsp as *mut Float,
            &raw mut bq as *mut Float,
            beta,
            &raw mut (*cs).stsym as *mut Float,
            &raw mut (*cs).ltsym as *mut Float,
            &raw mut (*cs).ltnfm as *mut Float,
            &raw mut (*cs).stnfz as *mut Float,
            &raw mut (*cs).stnfp as *mut Float,
            &raw mut cbs as *mut Float,
            pp,
        );
        Fcopy(
            (&raw mut dq as *mut Float).offset(XOFF as isize),
            (&raw mut (*cs).ltsym as *mut Float).offset(MAXPP1 as isize),
            FRSZ,
        );
        Fcopy(
            &raw mut (*cs).dq as *mut Float,
            (&raw mut dq as *mut Float).offset(FRSZ as isize),
            XOFF,
        );
        i = bv16_bitpack(outp, &raw mut bs);
        outp = outp.offset(i as isize);
        outlen += i;
        ii += FRSZ;
    }
    return outlen;
}
#[no_mangle]
pub unsafe extern "C" fn bv16_encode_release(
    mut s: *mut bv16_encode_state_t,
) -> ::core::ffi::c_int {
    return 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn bv16_encode_free(mut s: *mut bv16_encode_state_t) -> ::core::ffi::c_int {
    free(s as *mut ::core::ffi::c_void);
    return 0 as ::core::ffi::c_int;
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const FRSZ: ::core::ffi::c_int = 40 as ::core::ffi::c_int;
pub const WINSZ: ::core::ffi::c_int = 160 as ::core::ffi::c_int;
pub const MAXPP: ::core::ffi::c_int = 137 as ::core::ffi::c_int;
pub const MINPP: ::core::ffi::c_int = 10 as ::core::ffi::c_int;
pub const PWSZ: ::core::ffi::c_int = 120 as ::core::ffi::c_int;
pub const MAXPP1: ::core::ffi::c_int = MAXPP + 1 as ::core::ffi::c_int;
pub const VDIM: ::core::ffi::c_int = 4 as ::core::ffi::c_int;
pub const CBSZ: ::core::ffi::c_int = 16 as ::core::ffi::c_int;
pub const LGPORDER: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
pub const LSPPORDER: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
pub const estl_alpha: ::core::ffi::c_double = 4095.0f64 / 4096.0f64;
pub const Nfdm: ::core::ffi::c_int = 100 as ::core::ffi::c_int;
pub const XOFF: ::core::ffi::c_int = MAXPP1;
pub const LX: ::core::ffi::c_int = XOFF + FRSZ;
pub const cpp_Qvalue: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const cpp_scale: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << cpp_Qvalue;
pub const DECF: ::core::ffi::c_int = 4 as ::core::ffi::c_int;
pub const FRSZD: ::core::ffi::c_int = FRSZ / DECF;
pub const MAXPPD: ::core::ffi::c_int = MAXPP / DECF;
pub const PWSZD: ::core::ffi::c_int = PWSZ / DECF;
pub const DFO: ::core::ffi::c_int = 4 as ::core::ffi::c_int;
pub const MAXPPD1: ::core::ffi::c_int = MAXPPD + 1 as ::core::ffi::c_int;
pub const LXD: ::core::ffi::c_int = MAXPPD1 + PWSZD;
pub const XDOFF: ::core::ffi::c_int = LXD - FRSZD;
pub const HPO: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const LTWFL: ::core::ffi::c_double = 0.5f64;
pub const NSTORDER: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
