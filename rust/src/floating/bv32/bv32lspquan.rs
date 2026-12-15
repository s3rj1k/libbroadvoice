extern "C" {
    fn stblz_lsp(lsp: *mut Float, order: ::core::ffi::c_int);
    static bv32_lspecb1: [Float; 1024];
    static bv32_lspecb21: [Float; 96];
    static bv32_lspecb22: [Float; 160];
    static bv32_lspmean: [Float; 8];
    static bv32_lspp: [Float; 64];
}
pub type __int16_t = i16;
pub type int16_t = __int16_t;
pub type Float = ::core::ffi::c_double;
pub const LSPPORDER: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
pub const LSPECBSZ1: ::core::ffi::c_int = 128 as ::core::ffi::c_int;
pub const SVD1: ::core::ffi::c_int = 3 as ::core::ffi::c_int;
pub const LSPECBSZ21: ::core::ffi::c_int = 32 as ::core::ffi::c_int;
pub const SVD2: ::core::ffi::c_int = 5 as ::core::ffi::c_int;
pub const LSPECBSZ22: ::core::ffi::c_int = 32 as ::core::ffi::c_int;
pub const LPCO: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
#[no_mangle]
pub unsafe extern "C" fn bv32_lspquan(
    mut lspq: *mut Float,
    mut lspidx: *mut int16_t,
    mut lsp: *mut Float,
    mut lsppm: *mut Float,
) {
    let mut d: [Float; 8] = [0.; 8];
    let mut w: [Float; 8] = [0.; 8];
    let mut elsp: [Float; 8] = [0.; 8];
    let mut lspe: [Float; 8] = [0.; 8];
    let mut lspeq1: [Float; 8] = [0.; 8];
    let mut lspeq2: [Float; 8] = [0.; 8];
    let mut lspa: [Float; 8] = [0.; 8];
    let mut a0: Float = 0.;
    let mut fp1: *const Float = ::core::ptr::null::<Float>();
    let mut fp2: *mut Float = ::core::ptr::null_mut::<Float>();
    let mut fp3: *mut Float = ::core::ptr::null_mut::<Float>();
    let mut i: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    i = 0 as ::core::ffi::c_int;
    while i < LPCO - 1 as ::core::ffi::c_int {
        d[i as usize] =
            *lsp.offset((i + 1 as ::core::ffi::c_int) as isize) - *lsp.offset(i as isize);
        i += 1;
    }
    w[0 as ::core::ffi::c_int as usize] = 1.0f64 / d[0 as ::core::ffi::c_int as usize];
    i = 1 as ::core::ffi::c_int;
    while i < LPCO - 1 as ::core::ffi::c_int {
        if d[i as usize] < d[(i - 1 as ::core::ffi::c_int) as usize] {
            w[i as usize] = 1.0f64 / d[i as usize];
        } else {
            w[i as usize] = 1.0f64 / d[(i - 1 as ::core::ffi::c_int) as usize];
        }
        i += 1;
    }
    w[(LPCO - 1 as ::core::ffi::c_int) as usize] =
        1.0f64 / d[(LPCO - 2 as ::core::ffi::c_int) as usize];
    fp1 = &raw const bv32_lspp as *const Float;
    fp2 = lsppm;
    i = 0 as ::core::ffi::c_int;
    while i < LPCO {
        a0 = 0.0f64;
        k = 0 as ::core::ffi::c_int;
        while k < LSPPORDER {
            let fresh0 = fp1;
            fp1 = fp1.offset(1);
            let fresh1 = fp2;
            fp2 = fp2.offset(1);
            a0 += *fresh0 * *fresh1;
            k += 1;
        }
        elsp[i as usize] = a0;
        i += 1;
    }
    i = 0 as ::core::ffi::c_int;
    while i < LPCO {
        lspe[i as usize] = *lsp.offset(i as isize) - bv32_lspmean[i as usize] - elsp[i as usize];
        i += 1;
    }
    vqmse(
        &raw mut lspeq1 as *mut Float,
        lspidx.offset(0 as ::core::ffi::c_int as isize) as *mut int16_t,
        &raw mut lspe as *mut Float,
        &raw const bv32_lspecb1 as *const Float,
        LPCO,
        LSPECBSZ1,
    );
    i = 0 as ::core::ffi::c_int;
    while i < LPCO {
        d[i as usize] = lspe[i as usize] - lspeq1[i as usize];
        i += 1;
    }
    i = 0 as ::core::ffi::c_int;
    while i < SVD1 {
        lspa[i as usize] = bv32_lspmean[i as usize] + elsp[i as usize] + lspeq1[i as usize];
        i += 1;
    }
    vqwmse_stbl(
        &raw mut lspeq2 as *mut Float,
        lspidx.offset(1 as ::core::ffi::c_int as isize) as *mut int16_t,
        &raw mut d as *mut Float,
        &raw mut w as *mut Float,
        &raw mut lspa as *mut Float,
        &raw const bv32_lspecb21 as *const Float,
        SVD1,
        LSPECBSZ21,
    );
    vqwmse(
        (&raw mut lspeq2 as *mut Float).offset(SVD1 as isize) as *mut Float,
        lspidx.offset(2 as ::core::ffi::c_int as isize) as *mut int16_t,
        (&raw mut d as *mut Float).offset(SVD1 as isize) as *mut Float,
        (&raw mut w as *mut Float).offset(SVD1 as isize) as *mut Float,
        &raw const bv32_lspecb22 as *const Float,
        SVD2,
        LSPECBSZ22,
    );
    i = 0 as ::core::ffi::c_int;
    while i < LPCO {
        lspe[i as usize] = lspeq1[i as usize] + lspeq2[i as usize];
        i += 1;
    }
    i = LPCO * LSPPORDER - 1 as ::core::ffi::c_int;
    fp3 = lsppm.offset(i as isize) as *mut Float;
    fp2 = lsppm.offset((i - 1 as ::core::ffi::c_int) as isize) as *mut Float;
    i = LPCO - 1 as ::core::ffi::c_int;
    while i >= 0 as ::core::ffi::c_int {
        k = LSPPORDER;
        while k > 1 as ::core::ffi::c_int {
            let fresh2 = fp2;
            fp2 = fp2.offset(-1);
            let fresh3 = fp3;
            fp3 = fp3.offset(-1);
            *fresh3 = *fresh2;
            k -= 1;
        }
        let fresh4 = fp3;
        fp3 = fp3.offset(-1);
        *fresh4 = lspe[i as usize];
        fp2 = fp2.offset(-1);
        i -= 1;
    }
    i = 0 as ::core::ffi::c_int;
    while i < LPCO {
        *lspq.offset(i as isize) = lspe[i as usize] + elsp[i as usize] + bv32_lspmean[i as usize];
        i += 1;
    }
    stblz_lsp(lspq, LPCO);
}
unsafe extern "C" fn vqmse(
    mut xq: *mut Float,
    mut idx: *mut int16_t,
    mut x: *mut Float,
    mut cb: *const Float,
    mut vdim: ::core::ffi::c_int,
    mut cbsz: ::core::ffi::c_int,
) {
    let mut fp1: *const Float = ::core::ptr::null::<Float>();
    let mut dmin: Float = 0.;
    let mut d: Float = 0.;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut e: Float = 0.;
    fp1 = cb;
    dmin = 1.0e30f64 as Float;
    j = 0 as ::core::ffi::c_int;
    while j < cbsz {
        d = 0.0f64;
        k = 0 as ::core::ffi::c_int;
        while k < vdim {
            let fresh10 = fp1;
            fp1 = fp1.offset(1);
            e = *x.offset(k as isize) - *fresh10;
            d += e * e;
            k += 1;
        }
        if d < dmin {
            dmin = d;
            *idx = j as int16_t;
        }
        j += 1;
    }
    j = *idx as ::core::ffi::c_int * vdim;
    k = 0 as ::core::ffi::c_int;
    while k < vdim {
        *xq.offset(k as isize) = *cb.offset((j + k) as isize);
        k += 1;
    }
}
unsafe extern "C" fn vqwmse_stbl(
    mut xq: *mut Float,
    mut idx: *mut int16_t,
    mut x: *mut Float,
    mut w: *mut Float,
    mut xa: *mut Float,
    mut cb: *const Float,
    mut vdim: ::core::ffi::c_int,
    mut cbsz: ::core::ffi::c_int,
) {
    let mut a0: Float = 0.;
    let mut fp1: *const Float = ::core::ptr::null::<Float>();
    let mut fp2: *const Float = ::core::ptr::null::<Float>();
    let mut dmin: Float = 0.;
    let mut d: Float = 0.;
    let mut xqc: [Float; 8] = [0.; 8];
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut stbl: ::core::ffi::c_int = 0;
    fp1 = cb;
    dmin = 1.0e30f64 as Float;
    *idx = -(1 as ::core::ffi::c_int) as int16_t;
    j = 0 as ::core::ffi::c_int;
    while j < cbsz {
        fp2 = fp1;
        let fresh6 = fp2;
        fp2 = fp2.offset(1);
        xqc[0 as ::core::ffi::c_int as usize] =
            *xa.offset(0 as ::core::ffi::c_int as isize) + *fresh6;
        stbl = if xqc[0 as ::core::ffi::c_int as usize] < 0.0f64 {
            0 as ::core::ffi::c_int
        } else {
            1 as ::core::ffi::c_int
        };
        k = 1 as ::core::ffi::c_int;
        while k < vdim {
            let fresh7 = fp2;
            fp2 = fp2.offset(1);
            xqc[k as usize] = *xa.offset(k as isize) + *fresh7;
            if xqc[k as usize] - xqc[(k - 1 as ::core::ffi::c_int) as usize] < 0.0f64 {
                stbl = 0 as ::core::ffi::c_int;
            }
            k += 1;
        }
        d = 0.0f64;
        k = 0 as ::core::ffi::c_int;
        while k < vdim {
            let fresh8 = fp1;
            fp1 = fp1.offset(1);
            a0 = *x.offset(k as isize) - *fresh8;
            d += *w.offset(k as isize) * a0 * a0;
            k += 1;
        }
        if stbl > 0 as ::core::ffi::c_int {
            if d < dmin {
                dmin = d;
                *idx = j as int16_t;
            }
        }
        j += 1;
    }
    if *idx as ::core::ffi::c_int == -(1 as ::core::ffi::c_int) {
        *idx = 1 as int16_t;
    }
    fp1 = cb.offset((*idx as ::core::ffi::c_int * vdim) as isize);
    k = 0 as ::core::ffi::c_int;
    while k < vdim {
        let fresh9 = fp1;
        fp1 = fp1.offset(1);
        *xq.offset(k as isize) = *fresh9;
        k += 1;
    }
}
unsafe extern "C" fn vqwmse(
    mut xq: *mut Float,
    mut idx: *mut int16_t,
    mut x: *mut Float,
    mut w: *mut Float,
    mut cb: *const Float,
    mut vdim: ::core::ffi::c_int,
    mut cbsz: ::core::ffi::c_int,
) {
    let mut a0: Float = 0.;
    let mut fp1: *const Float = ::core::ptr::null::<Float>();
    let mut dmin: Float = 0.;
    let mut d: Float = 0.;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    fp1 = cb;
    dmin = 1.0e30f64 as Float;
    *idx = 0 as int16_t;
    j = 0 as ::core::ffi::c_int;
    while j < cbsz {
        d = 0.0f64;
        k = 0 as ::core::ffi::c_int;
        while k < vdim {
            let fresh5 = fp1;
            fp1 = fp1.offset(1);
            a0 = *x.offset(k as isize) - *fresh5;
            d += *w.offset(k as isize) * a0 * a0;
            k += 1;
        }
        if d < dmin {
            dmin = d;
            *idx = j as int16_t;
        }
        j += 1;
    }
    j = *idx as ::core::ffi::c_int * vdim;
    k = 0 as ::core::ffi::c_int;
    while k < vdim {
        *xq.offset(k as isize) = *cb.offset((j + k) as isize);
        k += 1;
    }
}
