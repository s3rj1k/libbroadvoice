pub type __int16_t = i16;
pub type int16_t = __int16_t;
pub type Float = ::core::ffi::c_double;
pub const FRSZ: ::core::ffi::c_int = 40 as ::core::ffi::c_int;
pub const MAXPP: ::core::ffi::c_int = 137 as ::core::ffi::c_int;
pub const MAXPP1: ::core::ffi::c_int = MAXPP + 1 as ::core::ffi::c_int;
pub const VDIM: ::core::ffi::c_int = 4 as ::core::ffi::c_int;
pub const CBSZ: ::core::ffi::c_int = 16 as ::core::ffi::c_int;
pub const NSTORDER: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
pub const LPCO: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
#[no_mangle]
pub unsafe extern "C" fn excquan(
    mut idx: *mut int16_t,
    mut s: *mut Float,
    mut aq: *mut Float,
    mut fsz: *mut Float,
    mut fsp: *mut Float,
    mut b: *mut Float,
    mut beta: Float,
    mut stsym: *mut Float,
    mut ltsym: *mut Float,
    mut ltnfm: *mut Float,
    mut stnfz: *mut Float,
    mut stnfp: *mut Float,
    mut cb: *mut Float,
    mut pp: ::core::ffi::c_int,
) {
    let mut qzir: [Float; 4] = [0.; 4];
    let mut qzsr: [Float; 64] = [0.; 64];
    let mut uq: [Float; 4] = [0.; 4];
    let mut buf1: [Float; 48] = [0.; 48];
    let mut buf2: [Float; 48] = [0.; 48];
    let mut buf3: [Float; 48] = [0.; 48];
    let mut buf4: [Float; 4] = [0.; 4];
    let mut a0: Float = 0.;
    let mut a1: Float = 0.;
    let mut a2: Float = 0.;
    let mut fp1: *mut Float = ::core::ptr::null_mut::<Float>();
    let mut fps: *mut Float = (&raw mut buf1 as *mut Float).offset(LPCO as isize) as *mut Float;
    let mut fp2: *mut Float = ::core::ptr::null_mut::<Float>();
    let mut fp3: *mut Float = ::core::ptr::null_mut::<Float>();
    let mut fp4: *mut Float = ::core::ptr::null_mut::<Float>();
    let mut sign: Float = 0.;
    let mut fpa: *mut Float = ::core::ptr::null_mut::<Float>();
    let mut fpb: *mut Float = ::core::ptr::null_mut::<Float>();
    let mut fpz: *mut Float = (&raw mut buf2 as *mut Float).offset(NSTORDER as isize) as *mut Float;
    let mut fpp: *mut Float = (&raw mut buf3 as *mut Float).offset(NSTORDER as isize) as *mut Float;
    let mut ltfv: [Float; 4] = [0.; 4];
    let mut ppv: [Float; 4] = [0.; 4];
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut m: ::core::ffi::c_int = 0;
    let mut n: ::core::ffi::c_int = 0;
    let mut jmin: ::core::ffi::c_int = 0;
    let mut iv: ::core::ffi::c_int = 0;
    let mut buf5: [Float; 4] = [0.; 4];
    let mut buf6: [Float; 4] = [0.; 4];
    let mut e: Float = 0.;
    let mut E: Float = 0.;
    let mut Emin: Float = 0.;
    let mut p_ppv: *mut Float = ::core::ptr::null_mut::<Float>();
    let mut p_ltfv: *mut Float = ::core::ptr::null_mut::<Float>();
    let mut p_uq: *mut Float = ::core::ptr::null_mut::<Float>();
    let mut v: Float = 0.;
    fp1 = stsym.offset((LPCO - 1 as ::core::ffi::c_int) as isize) as *mut Float;
    i = 0 as ::core::ffi::c_int;
    while i < LPCO {
        let fresh0 = fp1;
        fp1 = fp1.offset(-1);
        buf1[i as usize] = *fresh0;
        i += 1;
    }
    fp1 = stnfz.offset((NSTORDER - 1 as ::core::ffi::c_int) as isize) as *mut Float;
    fp2 = stnfp.offset((NSTORDER - 1 as ::core::ffi::c_int) as isize) as *mut Float;
    i = 0 as ::core::ffi::c_int;
    while i < NSTORDER {
        let fresh1 = fp1;
        fp1 = fp1.offset(-1);
        buf2[i as usize] = *fresh1;
        let fresh2 = fp2;
        fp2 = fp2.offset(-1);
        buf3[i as usize] = *fresh2;
        i += 1;
    }
    fp2 = cb;
    fp3 = &raw mut qzsr as *mut Float;
    j = 0 as ::core::ffi::c_int;
    while j < CBSZ {
        i = 0 as ::core::ffi::c_int;
        while i < VDIM {
            a0 = 0.0f64 as Float;
            fp1 = &raw mut buf4 as *mut Float;
            n = i;
            while n > 0 as ::core::ffi::c_int {
                let fresh3 = fp1;
                fp1 = fp1.offset(1);
                a0 -= *fresh3 * *aq.offset(n as isize);
                n -= 1;
            }
            let fresh4 = fp1;
            fp1 = fp1.offset(1);
            *fresh4 = a0 + *fp2;
            a1 = 0.0f64 as Float;
            fpa = &raw mut buf5 as *mut Float;
            fpb = &raw mut buf6 as *mut Float;
            n = i;
            while n > 0 as ::core::ffi::c_int {
                let fresh5 = fpa;
                fpa = fpa.offset(1);
                let fresh6 = fpb;
                fpb = fpb.offset(1);
                a1 += *fresh5 * *fsz.offset(n as isize) - *fresh6 * *fsp.offset(n as isize);
                n -= 1;
            }
            let fresh7 = fpb;
            fpb = fpb.offset(1);
            *fresh7 = a1;
            let fresh8 = fp2;
            fp2 = fp2.offset(1);
            *fp3 = *fresh8 + a0 + a1;
            let fresh9 = fp3;
            fp3 = fp3.offset(1);
            let fresh10 = fpa;
            fpa = fpa.offset(1);
            *fresh10 = -*fresh9;
            i += 1;
        }
        j += 1;
    }
    iv = 0 as ::core::ffi::c_int;
    m = 0 as ::core::ffi::c_int;
    while m < FRSZ {
        fp2 = &raw mut ltfv as *mut Float;
        fp3 = &raw mut ppv as *mut Float;
        n = m;
        while n < m + VDIM {
            fp1 = ltsym.offset((MAXPP1 + n - pp + 1 as ::core::ffi::c_int) as isize) as *mut Float;
            let fresh11 = fp1;
            fp1 = fp1.offset(-1);
            a1 = *b.offset(0 as ::core::ffi::c_int as isize) * *fresh11;
            let fresh12 = fp1;
            fp1 = fp1.offset(-1);
            a1 += *b.offset(1 as ::core::ffi::c_int as isize) * *fresh12;
            let fresh13 = fp1;
            fp1 = fp1.offset(-1);
            a1 += *b.offset(2 as ::core::ffi::c_int as isize) * *fresh13;
            let fresh14 = fp3;
            fp3 = fp3.offset(1);
            *fresh14 = a1;
            let fresh15 = fp2;
            fp2 = fp2.offset(1);
            *fresh15 = a1 + beta * *ltnfm.offset((MAXPP1 + n - pp) as isize);
            n += 1;
        }
        fp2 = &raw mut ppv as *mut Float;
        fp4 = &raw mut ltfv as *mut Float;
        fp3 = &raw mut qzir as *mut Float;
        n = m;
        while n < m + VDIM {
            fp1 = (&raw mut buf1 as *mut Float).offset(n as isize) as *mut Float;
            a0 = 0.0f64 as Float;
            i = LPCO;
            while i > 0 as ::core::ffi::c_int {
                let fresh16 = fp1;
                fp1 = fp1.offset(1);
                a0 -= *fresh16 * *aq.offset(i as isize);
                i -= 1;
            }
            fpa = (&raw mut buf2 as *mut Float).offset(n as isize) as *mut Float;
            fpb = (&raw mut buf3 as *mut Float).offset(n as isize) as *mut Float;
            a1 = 0.0f64 as Float;
            i = NSTORDER;
            while i > 0 as ::core::ffi::c_int {
                let fresh17 = fpa;
                fpa = fpa.offset(1);
                let fresh18 = fpb;
                fpb = fpb.offset(1);
                a1 += *fresh17 * *fsz.offset(i as isize) - *fresh18 * *fsp.offset(i as isize);
                i -= 1;
            }
            *fpb = a1;
            a2 = *s.offset(n as isize) - (a0 + a1);
            let fresh19 = fp4;
            fp4 = fp4.offset(1);
            let fresh20 = fp3;
            fp3 = fp3.offset(1);
            *fresh20 = a2 - *fresh19;
            a0 += *fp2;
            *fp1 = a0;
            let fresh21 = fp2;
            fp2 = fp2.offset(1);
            a2 -= *fresh21;
            *fpa = a2;
            n += 1;
        }
        Emin = 1e30f64 as Float;
        fp4 = &raw mut qzsr as *mut Float;
        sign = 0.0f64;
        jmin = 0 as ::core::ffi::c_int;
        j = 0 as ::core::ffi::c_int;
        while j < CBSZ {
            fp2 = &raw mut qzir as *mut Float;
            E = 0.0f64 as Float;
            n = 0 as ::core::ffi::c_int;
            while n < VDIM {
                let fresh22 = fp2;
                fp2 = fp2.offset(1);
                let fresh23 = fp4;
                fp4 = fp4.offset(1);
                e = *fresh22 - *fresh23;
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
                let fresh24 = fp2;
                fp2 = fp2.offset(1);
                let fresh25 = fp4;
                fp4 = fp4.offset(1);
                e = *fresh24 + *fresh25;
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
            let fresh26 = iv;
            iv = iv + 1;
            *idx.offset(fresh26 as isize) = jmin as int16_t;
        } else {
            let fresh27 = iv;
            iv = iv + 1;
            *idx.offset(fresh27 as isize) = (jmin + CBSZ) as int16_t;
        }
        fp3 = cb.offset((jmin * VDIM) as isize) as *mut Float;
        n = 0 as ::core::ffi::c_int;
        while n < VDIM {
            let fresh28 = fp3;
            fp3 = fp3.offset(1);
            uq[n as usize] = sign * *fresh28;
            n += 1;
        }
        fp3 = ltsym.offset(MAXPP1 as isize).offset(m as isize);
        fp4 = ltnfm.offset(MAXPP1 as isize).offset(m as isize);
        p_ltfv = &raw mut ltfv as *mut Float;
        p_ppv = &raw mut ppv as *mut Float;
        p_uq = &raw mut uq as *mut Float;
        n = m;
        while n < m + VDIM {
            let fresh29 = p_ppv;
            p_ppv = p_ppv.offset(1);
            *fp3 = *fresh29 + *p_uq;
            a0 = 0.0f64 as Float;
            fps = (&raw mut buf1 as *mut Float).offset(n as isize) as *mut Float;
            i = LPCO;
            while i > 0 as ::core::ffi::c_int {
                let fresh30 = fps;
                fps = fps.offset(1);
                a0 -= *fresh30 * *aq.offset(i as isize);
                i -= 1;
            }
            let fresh31 = fps;
            fps = fps.offset(1);
            *fresh31 = a0 + *fp3;
            fpz = (&raw mut buf2 as *mut Float).offset(n as isize) as *mut Float;
            fpp = (&raw mut buf3 as *mut Float).offset(n as isize) as *mut Float;
            a1 = 0.0f64 as Float;
            i = NSTORDER;
            while i > 0 as ::core::ffi::c_int {
                let fresh32 = fpz;
                fpz = fpz.offset(1);
                let fresh33 = fpp;
                fpp = fpp.offset(1);
                a1 += *fresh32 * *fsz.offset(i as isize) - *fresh33 * *fsp.offset(i as isize);
                i -= 1;
            }
            let fresh34 = fpp;
            fpp = fpp.offset(1);
            *fresh34 = a1;
            v = *s.offset(n as isize) - a0 - a1;
            let fresh35 = fp3;
            fp3 = fp3.offset(1);
            let fresh36 = fpz;
            fpz = fpz.offset(1);
            *fresh36 = v - *fresh35;
            let fresh37 = p_ltfv;
            p_ltfv = p_ltfv.offset(1);
            let fresh38 = p_uq;
            p_uq = p_uq.offset(1);
            let fresh39 = fp4;
            fp4 = fp4.offset(1);
            *fresh39 = v - *fresh37 - *fresh38;
            n += 1;
        }
        m += VDIM;
    }
    i = 0 as ::core::ffi::c_int;
    while i < LPCO {
        fps = fps.offset(-1);
        *stsym.offset(i as isize) = *fps;
        i += 1;
    }
    i = 0 as ::core::ffi::c_int;
    while i < NSTORDER {
        fpz = fpz.offset(-1);
        *stnfz.offset(i as isize) = *fpz;
        fpp = fpp.offset(-1);
        *stnfp.offset(i as isize) = *fpp;
        i += 1;
    }
    fp2 = ltnfm.offset(FRSZ as isize) as *mut Float;
    fp3 = ltsym.offset(FRSZ as isize) as *mut Float;
    i = 0 as ::core::ffi::c_int;
    while i < MAXPP1 {
        *ltnfm.offset(i as isize) = *fp2.offset(i as isize);
        *ltsym.offset(i as isize) = *fp3.offset(i as isize);
        i += 1;
    }
}
