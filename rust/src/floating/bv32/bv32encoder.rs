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
    static bv32_winl: [Float; 160];
    static bv32_sstwin: [Float; 9];
    static bv32_hpfa: [Float; 3];
    static bv32_hpfb: [Float; 3];
    static bv32_cccb: [Float; 128];
    fn bv32_estlevel(
        lg: Float,
        level: *mut Float,
        lmax: *mut Float,
        lmin: *mut Float,
        lmean: *mut Float,
        x1: *mut Float,
    ) -> Float;
    fn bv32_coarsepitch(
        xw: *mut Float,
        xwd: *mut Float,
        dfm: *mut Float,
        cpplast: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn bv32_refinepitch(
        x: *mut Float,
        cpp: ::core::ffi::c_int,
        ppt: *mut Float,
    ) -> ::core::ffi::c_int;
    fn bv32_pitchtapquan(
        x: *mut Float,
        pp: ::core::ffi::c_int,
        b: *mut Float,
    ) -> ::core::ffi::c_int;
    fn bv32_excquan(
        qv: *mut Float,
        idx: *mut int16_t,
        d: *mut Float,
        h: *mut Float,
        b: *mut Float,
        beta: Float,
        ltsym: *mut Float,
        ltnfm: *mut Float,
        stnfm: *mut Float,
        cb: *mut Float,
        pp: ::core::ffi::c_int,
    );
    fn bv32_gainquan(
        gainq: *mut Float,
        lg: Float,
        lgpm: *mut Float,
        prevlg: *mut Float,
        level: Float,
    ) -> ::core::ffi::c_int;
    fn bv32_lspquan(lspq: *mut Float, lspidx: *mut int16_t, lsp: *mut Float, lsppm: *mut Float);
    fn bv32_bitpack(
        PackedStream: *mut uint8_t,
        BitStruct: *mut BV32_Bit_Stream,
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
pub struct bv32_encode_state_s {
    pub x: [Float; 266],
    pub xwd: [Float; 54],
    pub dq: [Float; 266],
    pub dfm: [Float; 4],
    pub stpem: [Float; 8],
    pub stwpm: [Float; 8],
    pub stnfm: [Float; 8],
    pub stsym: [Float; 8],
    pub ltsym: [Float; 346],
    pub ltnfm: [Float; 346],
    pub lsplast: [Float; 8],
    pub lsppm: [Float; 64],
    pub lgpm: [Float; 16],
    pub hpfzm: [Float; 2],
    pub hpfpm: [Float; 2],
    pub prevlg: [Float; 2],
    pub lmax: Float,
    pub lmin: Float,
    pub lmean: Float,
    pub x1: Float,
    pub level: Float,
    pub cpplast: ::core::ffi::c_int,
    pub allast: [Float; 9],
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
pub type bv32_encode_state_t = bv32_encode_state_s;
pub const LPCO: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
#[no_mangle]
pub unsafe extern "C" fn bv32_encode_init(
    mut s: *mut bv32_encode_state_t,
) -> *mut bv32_encode_state_t {
    let mut k: ::core::ffi::c_int = 0;
    if s.is_null() {
        s = malloc(::core::mem::size_of::<bv32_encode_state_t>() as size_t)
            as *mut bv32_encode_state_t;
        if s.is_null() {
            return ::core::ptr::null_mut::<bv32_encode_state_t>();
        }
    }
    Fzero(&raw mut (*s).lgpm as *mut Float, LGPORDER);
    (*s).allast[0 as ::core::ffi::c_int as usize] = 1.0f64 as Float;
    Fzero(
        (&raw mut (*s).allast as *mut Float).offset(1 as ::core::ffi::c_int as isize),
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
    Fzero(&raw mut (*s).stnfm as *mut Float, LPCO);
    Fzero(&raw mut (*s).stsym as *mut Float, LPCO);
    Fzero(&raw mut (*s).ltsym as *mut Float, MAXPP1 + FRSZ);
    Fzero(&raw mut (*s).ltnfm as *mut Float, MAXPP1 + FRSZ);
    (*s).cpplast = 12 as ::core::ffi::c_int * cpp_scale;
    Fzero(&raw mut (*s).hpfzm as *mut Float, HPO);
    Fzero(&raw mut (*s).hpfpm as *mut Float, HPO);
    (*s).prevlg[0 as ::core::ffi::c_int as usize] = MinE as Float;
    (*s).prevlg[1 as ::core::ffi::c_int as usize] = MinE as Float;
    (*s).lmax = -100.0f64 as Float;
    (*s).lmin = 100.0f64 as Float;
    (*s).lmean = 8.0f64 as Float;
    (*s).x1 = 13.5f64 as Float;
    (*s).level = 13.5f64 as Float;
    return s;
}
#[no_mangle]
pub unsafe extern "C" fn bv32_encode(
    mut cs: *mut bv32_encode_state_t,
    mut out: *mut uint8_t,
    mut amp: *const int16_t,
    mut len: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut x: [Float; 346] = [0.; 346];
    let mut dq: [Float; 346] = [0.; 346];
    let mut xw: [Float; 80] = [0.; 80];
    let mut r: [Float; 9] = [0.; 9];
    let mut a: [Float; 9] = [0.; 9];
    let mut aw: [Float; 9] = [0.; 9];
    let mut lsp: [Float; 8] = [0.; 8];
    let mut lspq: [Float; 8] = [0.; 8];
    let mut cbs: [Float; 128] = [0.; 128];
    let mut qv: [Float; 40] = [0.; 40];
    let mut bq: [Float; 3] = [0.; 3];
    let mut beta: Float = 0.;
    let mut gainq: [Float; 2] = [0.; 2];
    let mut lg: Float = 0.;
    let mut e: Float = 0.;
    let mut ee: Float = 0.;
    let mut ppt: Float = 0.;
    let mut pp: ::core::ffi::c_int = 0;
    let mut cpp: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut issf: ::core::ffi::c_int = 0;
    let mut fp0: *mut Float = ::core::ptr::null_mut::<Float>();
    let mut fp1: *mut Float = ::core::ptr::null_mut::<Float>();
    let mut bs: BV32_Bit_Stream = BV32_Bit_Stream {
        lspidx: [0; 3],
        ppidx: 0,
        bqidx: 0,
        gidx: [0; 2],
        qvidx: [0; 20],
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
            &raw const bv32_hpfb as *const Float,
            HPO,
            (&raw mut x as *mut Float).offset(XOFF as isize),
            (&raw mut x as *mut Float).offset(XOFF as isize),
            FRSZ,
            &raw mut (*cs).hpfzm as *mut Float,
            1 as int16_t,
        );
        apfilter(
            &raw const bv32_hpfa as *const Float,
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
            &raw const bv32_winl as *const Float,
            WINSZ,
            LPCO,
        );
        i = 0 as ::core::ffi::c_int;
        while i <= LPCO {
            r[i as usize] *= bv32_sstwin[i as usize];
            i += 1;
        }
        Levinson(
            &raw mut r as *mut Float,
            &raw mut a as *mut Float,
            &raw mut (*cs).allast as *mut Float,
            LPCO,
        );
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
        bv32_lspquan(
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
        cpp = bv32_coarsepitch(
            &raw mut xw as *mut Float,
            &raw mut (*cs).xwd as *mut Float,
            &raw mut (*cs).dfm as *mut Float,
            (*cs).cpplast,
        );
        (*cs).cpplast = cpp;
        pp = bv32_refinepitch(&raw mut dq as *mut Float, cpp, &raw mut ppt);
        bs.ppidx = (pp - MINPP) as int16_t;
        bs.bqidx =
            bv32_pitchtapquan(&raw mut dq as *mut Float, pp, &raw mut bq as *mut Float) as int16_t;
        if ppt > 1.0f64 {
            beta = LTWFL as Float;
        } else if ppt < 0.0f64 {
            beta = 0.0f64 as Float;
        } else {
            beta = LTWFL * ppt;
        }
        issf = 0 as ::core::ffi::c_int;
        while issf < NSF {
            fp0 = (&raw mut dq as *mut Float)
                .offset(XOFF as isize)
                .offset((issf * SFRSZ) as isize);
            fp1 = (&raw mut dq as *mut Float)
                .offset(XOFF as isize)
                .offset((issf * SFRSZ) as isize)
                .offset(-((pp - 2 as ::core::ffi::c_int) as isize))
                .offset(-(1 as ::core::ffi::c_int as isize));
            ee = 0.0f64 as Float;
            i = 0 as ::core::ffi::c_int;
            while i < SFRSZ {
                let fresh0 = fp0;
                fp0 = fp0.offset(1);
                e = *fresh0
                    - bq[0 as ::core::ffi::c_int as usize]
                        * *fp1.offset(0 as ::core::ffi::c_int as isize)
                    - bq[1 as ::core::ffi::c_int as usize]
                        * *fp1.offset(-(1 as ::core::ffi::c_int) as isize)
                    - bq[2 as ::core::ffi::c_int as usize]
                        * *fp1.offset(-(2 as ::core::ffi::c_int) as isize);
                fp1 = fp1.offset(1);
                ee += e * e;
                i += 1;
            }
            lg = (if ee < TMinE {
                MinE
            } else {
                log(ee as ::core::ffi::c_double / SFRSZ as ::core::ffi::c_double) / log(2.0f64)
            }) as Float;
            bs.gidx[issf as usize] = bv32_gainquan(
                (&raw mut gainq as *mut Float).offset(issf as isize),
                lg,
                &raw mut (*cs).lgpm as *mut Float,
                &raw mut (*cs).prevlg as *mut Float,
                (*cs).level,
            ) as int16_t;
            bv32_estlevel(
                (*cs).prevlg[0 as ::core::ffi::c_int as usize],
                &raw mut (*cs).level,
                &raw mut (*cs).lmax,
                &raw mut (*cs).lmin,
                &raw mut (*cs).lmean,
                &raw mut (*cs).x1,
            );
            i = 0 as ::core::ffi::c_int;
            while i < VDIM * CBSZ {
                cbs[i as usize] = gainq[issf as usize] * bv32_cccb[i as usize];
                i += 1;
            }
            bv32_excquan(
                &raw mut qv as *mut Float,
                (&raw mut bs.qvidx as *mut int16_t).offset((issf * NVPSSF) as isize),
                (&raw mut dq as *mut Float)
                    .offset(XOFF as isize)
                    .offset((issf * SFRSZ) as isize),
                &raw mut aw as *mut Float,
                &raw mut bq as *mut Float,
                beta,
                &raw mut (*cs).ltsym as *mut Float,
                &raw mut (*cs).ltnfm as *mut Float,
                &raw mut (*cs).stnfm as *mut Float,
                &raw mut cbs as *mut Float,
                pp,
            );
            Fcopy(
                (&raw mut dq as *mut Float)
                    .offset(XOFF as isize)
                    .offset((issf * SFRSZ) as isize),
                &raw mut qv as *mut Float,
                SFRSZ,
            );
            issf += 1;
        }
        Fcopy(
            &raw mut (*cs).dq as *mut Float,
            (&raw mut dq as *mut Float).offset(FRSZ as isize),
            XOFF,
        );
        Fcopy(
            &raw mut (*cs).lsplast as *mut Float,
            &raw mut lspq as *mut Float,
            LPCO,
        );
        i = bv32_bitpack(outp, &raw mut bs);
        outp = outp.offset(i as isize);
        outlen += i;
        ii += FRSZ;
    }
    return outlen;
}
#[no_mangle]
pub unsafe extern "C" fn bv32_encode_new() -> *mut bv32_encode_state_t {
    let mut s: *mut bv32_encode_state_t = ::core::ptr::null_mut::<bv32_encode_state_t>();
    s = malloc(::core::mem::size_of::<bv32_encode_state_t>() as size_t) as *mut bv32_encode_state_t;
    if s.is_null() {
        return ::core::ptr::null_mut::<bv32_encode_state_t>();
    }
    bv32_encode_init(s);
    return s;
}
#[no_mangle]
pub unsafe extern "C" fn bv32_encode_release(
    mut s: *mut bv32_encode_state_t,
) -> ::core::ffi::c_int {
    return 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn bv32_encode_free(mut s: *mut bv32_encode_state_t) -> ::core::ffi::c_int {
    free(s as *mut ::core::ffi::c_void);
    return 0 as ::core::ffi::c_int;
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const FRSZ: ::core::ffi::c_int = 80 as ::core::ffi::c_int;
pub const MAXPP: ::core::ffi::c_int = 265 as ::core::ffi::c_int;
pub const MINPP: ::core::ffi::c_int = 10 as ::core::ffi::c_int;
pub const NSF: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const PWSZ: ::core::ffi::c_int = 240 as ::core::ffi::c_int;
pub const SFRSZ: ::core::ffi::c_int = 40 as ::core::ffi::c_int;
pub const WINSZ: ::core::ffi::c_int = 160 as ::core::ffi::c_int;
pub const MAXPP1: ::core::ffi::c_int = MAXPP + 1 as ::core::ffi::c_int;
pub const VDIM: ::core::ffi::c_int = 4 as ::core::ffi::c_int;
pub const CBSZ: ::core::ffi::c_int = 32 as ::core::ffi::c_int;
pub const LGPORDER: ::core::ffi::c_int = 16 as ::core::ffi::c_int;
pub const LSPPORDER: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
pub const NVPSSF: ::core::ffi::c_int = SFRSZ / VDIM;
pub const MinE: ::core::ffi::c_double = -2.0f64;
pub const HPO: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const LTWFL: ::core::ffi::c_double = 0.5f64;
pub const TMinE: ::core::ffi::c_double = SFRSZ as ::core::ffi::c_double * 0.25f64;
pub const cpp_Qvalue: ::core::ffi::c_int = 3 as ::core::ffi::c_int;
pub const cpp_scale: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << cpp_Qvalue;
pub const DECF: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
pub const FRSZD: ::core::ffi::c_int = FRSZ / DECF;
pub const MAXPPD: ::core::ffi::c_int = MAXPP / DECF;
pub const PWSZD: ::core::ffi::c_int = PWSZ / DECF;
pub const DFO: ::core::ffi::c_int = 4 as ::core::ffi::c_int;
pub const MAXPPD1: ::core::ffi::c_int = MAXPPD + 1 as ::core::ffi::c_int;
pub const LXD: ::core::ffi::c_int = MAXPPD1 + PWSZD;
pub const XDOFF: ::core::ffi::c_int = LXD - FRSZD;
pub const XOFF: ::core::ffi::c_int = MAXPP1;
pub const LX: ::core::ffi::c_int = XOFF + FRSZ;
