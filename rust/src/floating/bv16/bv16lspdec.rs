extern "C" {
    fn stblz_lsp(lsp: *mut Float, order: ::core::ffi::c_int);
    fn stblchck(x: *mut Float, vdim: ::core::ffi::c_int) -> ::core::ffi::c_int;
    static bv16_lspecb1: [Float; 1024];
    static bv16_lspecb2: [Float; 512];
    static bv16_lspmean: [Float; 8];
    static bv16_lspp: [Float; 64];
}
pub type __int16_t = i16;
pub type int16_t = __int16_t;
pub type Float = ::core::ffi::c_double;
pub const LSPPORDER: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
pub const LSPECBSZ1: ::core::ffi::c_int = 128 as ::core::ffi::c_int;
pub const LSPECBSZ2: ::core::ffi::c_int = 64 as ::core::ffi::c_int;
pub const LPCO: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
pub const STBLDIM: ::core::ffi::c_int = 3 as ::core::ffi::c_int;
#[no_mangle]
pub unsafe extern "C" fn lspdec(
    mut lspq: *mut Float,
    mut lspidx: *mut int16_t,
    mut lsppm: *mut Float,
    mut lspq_last: *mut Float,
) {
    let mut elsp: [Float; 8] = [0.; 8];
    let mut lspe: [Float; 8] = [0.; 8];
    let mut lspeq1: [Float; 8] = [0.; 8];
    let mut lspeq2: [Float; 8] = [0.; 8];
    let mut a0: Float = 0.;
    let mut fp1: *mut Float = ::core::ptr::null_mut::<Float>();
    let mut fp2: *mut Float = ::core::ptr::null_mut::<Float>();
    let mut fp3: *const Float = ::core::ptr::null::<Float>();
    let mut i: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut sign: ::core::ffi::c_int = 0;
    let mut stbl: ::core::ffi::c_int = 0;
    fp3 = &raw const bv16_lspp as *const Float;
    fp2 = lsppm;
    i = 0 as ::core::ffi::c_int;
    while i < LPCO {
        a0 = 0.0f64;
        k = 0 as ::core::ffi::c_int;
        while k < LSPPORDER {
            let fresh0 = fp3;
            fp3 = fp3.offset(1);
            let fresh1 = fp2;
            fp2 = fp2.offset(1);
            a0 += *fresh0 * *fresh1;
            k += 1;
        }
        elsp[i as usize] = a0;
        i += 1;
    }
    vqdec(
        &raw mut lspeq1 as *mut Float,
        *lspidx.offset(0 as ::core::ffi::c_int as isize),
        &raw const bv16_lspecb1 as *const Float,
        LPCO,
        LSPECBSZ1,
    );
    if *lspidx.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int >= LSPECBSZ2 {
        sign = -(1 as ::core::ffi::c_int);
        *lspidx.offset(1 as ::core::ffi::c_int as isize) = (2 as ::core::ffi::c_int * LSPECBSZ2
            - 1 as ::core::ffi::c_int
            - *lspidx.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int)
            as int16_t;
    } else {
        sign = 1 as ::core::ffi::c_int;
    }
    vqdec(
        &raw mut lspeq2 as *mut Float,
        *lspidx.offset(1 as ::core::ffi::c_int as isize),
        &raw const bv16_lspecb2 as *const Float,
        LPCO,
        LSPECBSZ2,
    );
    i = 0 as ::core::ffi::c_int;
    while i < LPCO {
        lspe[i as usize] = lspeq1[i as usize] + sign as Float * lspeq2[i as usize];
        i += 1;
    }
    i = 0 as ::core::ffi::c_int;
    while i < STBLDIM {
        *lspq.offset(i as isize) = lspe[i as usize] + elsp[i as usize] + bv16_lspmean[i as usize];
        i += 1;
    }
    stbl = stblchck(lspq, STBLDIM);
    if stbl == 0 {
        i = 0 as ::core::ffi::c_int;
        while i < LPCO {
            *lspq.offset(i as isize) = *lspq_last.offset(i as isize);
            lspe[i as usize] =
                *lspq.offset(i as isize) - elsp[i as usize] - bv16_lspmean[i as usize];
            i += 1;
        }
    } else {
        i = STBLDIM;
        while i < LPCO {
            *lspq.offset(i as isize) =
                lspe[i as usize] + elsp[i as usize] + bv16_lspmean[i as usize];
            i += 1;
        }
    }
    i = LPCO * LSPPORDER - 1 as ::core::ffi::c_int;
    fp1 = lsppm.offset(i as isize) as *mut Float;
    fp2 = lsppm.offset((i - 1 as ::core::ffi::c_int) as isize) as *mut Float;
    i = LPCO - 1 as ::core::ffi::c_int;
    while i >= 0 as ::core::ffi::c_int {
        k = LSPPORDER;
        while k > 1 as ::core::ffi::c_int {
            let fresh2 = fp2;
            fp2 = fp2.offset(-1);
            let fresh3 = fp1;
            fp1 = fp1.offset(-1);
            *fresh3 = *fresh2;
            k -= 1;
        }
        let fresh4 = fp1;
        fp1 = fp1.offset(-1);
        *fresh4 = lspe[i as usize];
        fp2 = fp2.offset(-1);
        i -= 1;
    }
    stblz_lsp(lspq, LPCO);
}
#[no_mangle]
pub unsafe extern "C" fn vqdec(
    mut xq: *mut Float,
    mut idx: int16_t,
    mut cb: *const Float,
    mut vdim: ::core::ffi::c_int,
    mut cbsz: ::core::ffi::c_int,
) {
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    j = idx as ::core::ffi::c_int * vdim;
    k = 0 as ::core::ffi::c_int;
    while k < vdim {
        *xq.offset(k as isize) = *cb.offset((j + k) as isize);
        k += 1;
    }
}
#[no_mangle]
pub unsafe extern "C" fn lspplc(mut lspq: *mut Float, mut lsppm: *mut Float) {
    let mut elsp: [Float; 8] = [0.; 8];
    let mut a0: Float = 0.;
    let mut fp1: *mut Float = ::core::ptr::null_mut::<Float>();
    let mut fp2: *const Float = ::core::ptr::null::<Float>();
    let mut fp3: *const Float = ::core::ptr::null::<Float>();
    let mut i: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    fp3 = &raw const bv16_lspp as *const Float;
    fp2 = lsppm;
    i = 0 as ::core::ffi::c_int;
    while i < LPCO {
        a0 = 0.0f64;
        k = 0 as ::core::ffi::c_int;
        while k < LSPPORDER {
            let fresh5 = fp3;
            fp3 = fp3.offset(1);
            let fresh6 = fp2;
            fp2 = fp2.offset(1);
            a0 += *fresh5 * *fresh6;
            k += 1;
        }
        elsp[i as usize] = a0;
        i += 1;
    }
    i = LPCO * LSPPORDER - 1 as ::core::ffi::c_int;
    fp1 = lsppm.offset(i as isize) as *mut Float;
    fp2 = lsppm.offset((i - 1 as ::core::ffi::c_int) as isize) as *mut Float;
    i = LPCO - 1 as ::core::ffi::c_int;
    while i >= 0 as ::core::ffi::c_int {
        k = LSPPORDER;
        while k > 1 as ::core::ffi::c_int {
            let fresh7 = fp2;
            fp2 = fp2.offset(-1);
            let fresh8 = fp1;
            fp1 = fp1.offset(-1);
            *fresh8 = *fresh7;
            k -= 1;
        }
        let fresh9 = fp1;
        fp1 = fp1.offset(-1);
        *fresh9 = *lspq.offset(i as isize) - bv16_lspmean[i as usize] - elsp[i as usize];
        fp2 = fp2.offset(-1);
        i -= 1;
    }
}
