pub type __int16_t = i16;
pub type int16_t = __int16_t;
pub type Float = ::core::ffi::c_double;
pub const MAXPP: ::core::ffi::c_int = 265 as ::core::ffi::c_int;
pub const SFRSZ: ::core::ffi::c_int = 40 as ::core::ffi::c_int;
pub const MAXPP1: ::core::ffi::c_int = MAXPP + 1 as ::core::ffi::c_int;
pub const VDIM: ::core::ffi::c_int = 4 as ::core::ffi::c_int;
pub const CBSZ: ::core::ffi::c_int = 32 as ::core::ffi::c_int;
pub const LPCO: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
#[no_mangle]
pub unsafe extern "C" fn bv32_excquan(
    mut qv: *mut Float,
    mut idx: *mut int16_t,
    mut d: *mut Float,
    mut h: *mut Float,
    mut b: *mut Float,
    mut beta: Float,
    mut ltsym: *mut Float,
    mut ltnfm: *mut Float,
    mut stnfm: *mut Float,
    mut cb: *mut Float,
    mut pp: ::core::ffi::c_int,
) {
    let mut qzir: [Float; 4] = [0.; 4];
    let mut zbuf: [Float; 4] = [0.; 4];
    let mut buf: [Float; 48] = [0.; 48];
    let mut a0: Float = 0.;
    let mut a1: Float = 0.;
    let mut fp1: *mut Float = ::core::ptr::null_mut::<Float>();
    let mut fpm: *mut Float = (&raw mut buf as *mut Float)
        .offset((LPCO - 1 as ::core::ffi::c_int) as isize)
        as *mut Float;
    let mut fp2: *mut Float = ::core::ptr::null_mut::<Float>();
    let mut fp3: *mut Float = ::core::ptr::null_mut::<Float>();
    let mut fp4: *mut Float = ::core::ptr::null_mut::<Float>();
    let mut sign: Float = 1.0f64;
    let mut ltfv: [Float; 4] = [0.; 4];
    let mut ppv: [Float; 4] = [0.; 4];
    let mut qzsr: [Float; 128] = [0.; 128];
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut m: ::core::ffi::c_int = 0;
    let mut n: ::core::ffi::c_int = 0;
    let mut jmin: ::core::ffi::c_int = 0;
    let mut iv: ::core::ffi::c_int = 0;
    let mut E: Float = 0.;
    let mut Emin: Float = 0.;
    let mut e: Float = 0.;
    fp1 = stnfm.offset((LPCO - 1 as ::core::ffi::c_int) as isize) as *mut Float;
    i = 0 as ::core::ffi::c_int;
    while i < LPCO {
        let fresh0 = fp1;
        fp1 = fp1.offset(-1);
        buf[i as usize] = *fresh0;
        i += 1;
    }
    fp2 = cb;
    fp3 = &raw mut qzsr as *mut Float;
    j = 0 as ::core::ffi::c_int;
    while j < CBSZ {
        let fresh1 = fp2;
        fp2 = fp2.offset(1);
        *fp3 = *fresh1;
        n = 1 as ::core::ffi::c_int;
        while n < VDIM {
            fp1 = h.offset(n as isize) as *mut Float;
            fp4 = fp3;
            let fresh2 = fp2;
            fp2 = fp2.offset(1);
            a0 = *fresh2;
            i = 0 as ::core::ffi::c_int;
            while i < n {
                let fresh3 = fp4;
                fp4 = fp4.offset(1);
                let fresh4 = fp1;
                fp1 = fp1.offset(-1);
                a0 -= *fresh3 * *fresh4;
                i += 1;
            }
            *fp4 = a0;
            n += 1;
        }
        fp3 = fp3.offset(VDIM as isize);
        j += 1;
    }
    iv = 0 as ::core::ffi::c_int;
    m = 0 as ::core::ffi::c_int;
    while m < SFRSZ {
        fp2 = &raw mut ltfv as *mut Float;
        fp3 = &raw mut ppv as *mut Float;
        n = m;
        while n < m + VDIM {
            fp1 = ltsym.offset((MAXPP1 + n - pp + 1 as ::core::ffi::c_int) as isize) as *mut Float;
            let fresh5 = fp1;
            fp1 = fp1.offset(-1);
            a1 = *b.offset(0 as ::core::ffi::c_int as isize) * *fresh5;
            let fresh6 = fp1;
            fp1 = fp1.offset(-1);
            a1 += *b.offset(1 as ::core::ffi::c_int as isize) * *fresh6;
            let fresh7 = fp1;
            fp1 = fp1.offset(-1);
            a1 += *b.offset(2 as ::core::ffi::c_int as isize) * *fresh7;
            let fresh8 = fp3;
            fp3 = fp3.offset(1);
            *fresh8 = a1;
            let fresh9 = fp2;
            fp2 = fp2.offset(1);
            *fresh9 = a1 + beta * *ltnfm.offset((MAXPP1 + n - pp) as isize);
            n += 1;
        }
        fp2 = &raw mut ppv as *mut Float;
        fp4 = &raw mut ltfv as *mut Float;
        fp3 = &raw mut qzir as *mut Float;
        n = m;
        while n < m + VDIM {
            fp1 = (&raw mut buf as *mut Float).offset(n as isize) as *mut Float;
            a0 = *d.offset(n as isize);
            i = LPCO;
            while i > 0 as ::core::ffi::c_int {
                let fresh10 = fp1;
                fp1 = fp1.offset(1);
                a0 -= *fresh10 * *h.offset(i as isize);
                i -= 1;
            }
            let fresh11 = fp4;
            fp4 = fp4.offset(1);
            let fresh12 = fp3;
            fp3 = fp3.offset(1);
            *fresh12 = a0 - *fresh11;
            let fresh13 = fp2;
            fp2 = fp2.offset(1);
            a0 -= *fresh13;
            *fp1 = a0;
            n += 1;
        }
        Emin = 1.0e30f64 as Float;
        fp4 = &raw mut qzsr as *mut Float;
        jmin = 0 as ::core::ffi::c_int;
        j = 0 as ::core::ffi::c_int;
        while j < CBSZ {
            fp2 = &raw mut qzir as *mut Float;
            E = 0.0f64 as Float;
            n = 0 as ::core::ffi::c_int;
            while n < VDIM {
                let fresh14 = fp2;
                fp2 = fp2.offset(1);
                let fresh15 = fp4;
                fp4 = fp4.offset(1);
                e = *fresh14 - *fresh15;
                E += e * e;
                n += 1;
            }
            if E < Emin {
                jmin = j;
                Emin = E;
                sign = 1.0f32 as Float;
            }
            fp4 = fp4.offset(-(VDIM as isize));
            fp2 = &raw mut qzir as *mut Float;
            E = 0.0f64 as Float;
            n = 0 as ::core::ffi::c_int;
            while n < VDIM {
                let fresh16 = fp2;
                fp2 = fp2.offset(1);
                let fresh17 = fp4;
                fp4 = fp4.offset(1);
                e = *fresh16 + *fresh17;
                E += e * e;
                n += 1;
            }
            if E < Emin {
                jmin = j;
                Emin = E;
                sign = -1.0f32 as Float;
            }
            j += 1;
        }
        if sign == 1.0f64 {
            let fresh18 = iv;
            iv = iv + 1;
            *idx.offset(fresh18 as isize) = jmin as int16_t;
        } else {
            let fresh19 = iv;
            iv = iv + 1;
            *idx.offset(fresh19 as isize) = (jmin + CBSZ) as int16_t;
        }
        fp3 = cb.offset((jmin * VDIM) as isize) as *mut Float;
        n = 0 as ::core::ffi::c_int;
        while n < VDIM {
            let fresh20 = fp3;
            fp3 = fp3.offset(1);
            zbuf[n as usize] = sign * *fresh20;
            n += 1;
        }
        fp2 = &raw mut ppv as *mut Float;
        fp3 = &raw mut zbuf as *mut Float;
        fp4 = &raw mut ltfv as *mut Float;
        n = m;
        while n < m + VDIM {
            fpm = (&raw mut buf as *mut Float).offset(n as isize) as *mut Float;
            a0 = *d.offset(n as isize);
            i = LPCO;
            while i > 0 as ::core::ffi::c_int {
                let fresh21 = fpm;
                fpm = fpm.offset(1);
                a0 -= *fresh21 * *h.offset(i as isize);
                i -= 1;
            }
            let fresh22 = fp4;
            fp4 = fp4.offset(1);
            a1 = a0 - *fresh22;
            a1 -= *fp3;
            *ltnfm.offset((MAXPP1 + n) as isize) = a1;
            let fresh23 = fp3;
            fp3 = fp3.offset(1);
            let fresh24 = fp2;
            fp2 = fp2.offset(1);
            *qv.offset(n as isize) = *fresh23 + *fresh24;
            *ltsym.offset((MAXPP1 + n) as isize) = *qv.offset(n as isize);
            a0 -= *qv.offset(n as isize);
            *fpm = a0;
            n += 1;
        }
        m += VDIM;
    }
    i = 0 as ::core::ffi::c_int;
    while i < LPCO {
        let fresh25 = fpm;
        fpm = fpm.offset(-1);
        *stnfm.offset(i as isize) = *fresh25;
        i += 1;
    }
    fp2 = ltnfm.offset(SFRSZ as isize) as *mut Float;
    fp3 = ltsym.offset(SFRSZ as isize) as *mut Float;
    i = 0 as ::core::ffi::c_int;
    while i < MAXPP1 {
        *ltnfm.offset(i as isize) = *fp2.offset(i as isize);
        *ltsym.offset(i as isize) = *fp3.offset(i as isize);
        i += 1;
    }
}
