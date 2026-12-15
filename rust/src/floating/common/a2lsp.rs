extern "C" {
    fn printf(__format: *const ::core::ffi::c_char, ...) -> ::core::ffi::c_int;
    fn acos(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    static grid: [Float; 60];
}
pub type Float = ::core::ffi::c_double;
pub const LPCO: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
pub const Ngrd: ::core::ffi::c_int = 60 as ::core::ffi::c_int;
pub const PI: ::core::ffi::c_double = 3.14159265358979f64;
pub const NAB: ::core::ffi::c_int = (LPCO >> 1 as ::core::ffi::c_int) + 1 as ::core::ffi::c_int;
pub const NBIS: ::core::ffi::c_int = 4 as ::core::ffi::c_int;
#[no_mangle]
pub unsafe extern "C" fn a2lsp(mut pc: *mut Float, mut lsp: *mut Float, mut old_lsp: *mut Float) {
    let mut fa: [Float; 5] = [0.; 5];
    let mut fb: [Float; 5] = [0.; 5];
    let mut tt: [Float; 10] = [0.; 10];
    let ta: *mut Float = &raw mut tt as *mut Float;
    let tb: *mut Float = (&raw mut tt as *mut Float).offset(NAB as isize);
    let mut t: *mut Float = ::core::ptr::null_mut::<Float>();
    let mut xlow: Float = 0.;
    let mut xmid: Float = 0.;
    let mut xhigh: Float = 0.;
    let mut ylow: Float = 0.;
    let mut ymid: Float = 0.;
    let mut yhigh: Float = 0.;
    let mut xroot: Float = 0.;
    let mut dx: Float = 0.;
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut nf: ::core::ffi::c_int = 0;
    let mut nd2: ::core::ffi::c_int = 0;
    let mut nab: ::core::ffi::c_int = (LPCO >> 1 as ::core::ffi::c_int) + 1 as ::core::ffi::c_int;
    let mut ngrd: ::core::ffi::c_int = 0;
    fa[0 as ::core::ffi::c_int as usize] = 1.0f64 as Float;
    fb[0 as ::core::ffi::c_int as usize] = fa[0 as ::core::ffi::c_int as usize];
    i = 1 as ::core::ffi::c_int;
    j = LPCO;
    while i <= LPCO / 2 as ::core::ffi::c_int {
        fa[i as usize] = *pc.offset(i as isize) + *pc.offset(j as isize)
            - fa[(i - 1 as ::core::ffi::c_int) as usize];
        fb[i as usize] = *pc.offset(i as isize) - *pc.offset(j as isize)
            + fb[(i - 1 as ::core::ffi::c_int) as usize];
        i += 1;
        j -= 1;
    }
    nd2 = LPCO / 2 as ::core::ffi::c_int;
    *ta.offset(0 as ::core::ffi::c_int as isize) = fa[(nab - 1 as ::core::ffi::c_int) as usize];
    *tb.offset(0 as ::core::ffi::c_int as isize) = fb[(nab - 1 as ::core::ffi::c_int) as usize];
    i = 1 as ::core::ffi::c_int;
    j = nab - 2 as ::core::ffi::c_int;
    while i < nab {
        *ta.offset(i as isize) = 2.0f64 * fa[j as usize];
        *tb.offset(i as isize) = 2.0f64 * fb[j as usize];
        i += 1;
        j -= 1;
    }
    nf = 0 as ::core::ffi::c_int;
    t = ta;
    xroot = 2.0f64 as Float;
    ngrd = 0 as ::core::ffi::c_int;
    xlow = grid[0 as ::core::ffi::c_int as usize];
    ylow = FNevChebP(xlow, t, nd2);
    while ngrd < Ngrd - 1 as ::core::ffi::c_int && nf < LPCO {
        ngrd += 1;
        xhigh = xlow;
        yhigh = ylow;
        xlow = grid[ngrd as usize];
        ylow = FNevChebP(xlow, t, nd2);
        if ylow * yhigh <= 0.0f64 {
            dx = xhigh - xlow;
            i = 1 as ::core::ffi::c_int;
            while i <= NBIS {
                dx = 0.5f64 * dx;
                xmid = xlow + dx;
                ymid = FNevChebP(xmid, t, nd2);
                if ylow * ymid <= 0.0f64 {
                    yhigh = ymid;
                } else {
                    ylow = ymid;
                    xlow = xmid;
                }
                i += 1;
            }
            if yhigh != ylow {
                xmid = xlow + dx * ylow / (ylow - yhigh);
            } else {
                xmid = xlow + dx;
            }
            *lsp.offset(nf as isize) = (acos(xmid as ::core::ffi::c_double) / PI) as Float;
            nf += 1;
            if xmid >= xroot {
                xmid = xlow - dx;
            }
            xroot = xmid;
            if t == ta {
                t = tb;
            } else {
                t = ta;
            }
            xlow = xmid;
            ylow = FNevChebP(xlow, t, nd2);
        }
    }
    if nf != LPCO {
        printf(
            b"\nWARNING: a2lsp failed to find all lsp nf=%d LPCO=%d\n\0" as *const u8
                as *const ::core::ffi::c_char,
            nf,
            LPCO,
        );
        i = 0 as ::core::ffi::c_int;
        while i < LPCO {
            *lsp.offset(i as isize) = *old_lsp.offset(i as isize);
            i += 1;
        }
    } else {
        i = 0 as ::core::ffi::c_int;
        while i < LPCO {
            *old_lsp.offset(i as isize) = *lsp.offset(i as isize);
            i += 1;
        }
    };
}
unsafe extern "C" fn FNevChebP(
    mut x: Float,
    mut c: *mut Float,
    mut nd2: ::core::ffi::c_int,
) -> Float {
    let mut t: Float = 0.;
    let mut b: [Float; 5] = [0.; 5];
    let mut i: ::core::ffi::c_int = 0;
    t = x * 2 as ::core::ffi::c_int as Float;
    b[0 as ::core::ffi::c_int as usize] = *c.offset(nd2 as isize);
    b[1 as ::core::ffi::c_int as usize] = *c.offset((nd2 - 1 as ::core::ffi::c_int) as isize)
        + t * b[0 as ::core::ffi::c_int as usize];
    i = 2 as ::core::ffi::c_int;
    while i < nd2 {
        b[i as usize] = *c.offset((nd2 - i) as isize) - b[(i - 2 as ::core::ffi::c_int) as usize]
            + t * b[(i - 1 as ::core::ffi::c_int) as usize];
        i += 1;
    }
    return *c.offset(0 as ::core::ffi::c_int as isize)
        - b[(nd2 - 2 as ::core::ffi::c_int) as usize]
        + x * b[(nd2 - 1 as ::core::ffi::c_int) as usize];
}
