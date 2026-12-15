extern "C" {
    fn abs(__x: ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn Fcopy(y: *mut Float, x: *mut Float, size: ::core::ffi::c_int);
    static bv32_adf: [Float; 5];
    static bv32_bdf: [Float; 5];
    static bv32_x: [Float; 4];
    static bv32_x2: [Float; 4];
    static bv32_MPTH: [Float; 4];
}
pub type Float = ::core::ffi::c_double;
pub const FRSZ: ::core::ffi::c_int = 80 as ::core::ffi::c_int;
pub const MAXPP: ::core::ffi::c_int = 265 as ::core::ffi::c_int;
pub const MINPP: ::core::ffi::c_int = 10 as ::core::ffi::c_int;
pub const PWSZ: ::core::ffi::c_int = 240 as ::core::ffi::c_int;
pub const cpp_Qvalue: ::core::ffi::c_int = 3 as ::core::ffi::c_int;
pub const cpp_scale: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << cpp_Qvalue;
pub const DECF: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
pub const FRSZD: ::core::ffi::c_int = FRSZ / DECF;
pub const MAXPPD: ::core::ffi::c_int = MAXPP / DECF;
pub const MINPPD: ::core::ffi::c_int = MINPP / DECF;
pub const PWSZD: ::core::ffi::c_int = PWSZ / DECF;
pub const DFO: ::core::ffi::c_int = 4 as ::core::ffi::c_int;
pub const MAXPPD1: ::core::ffi::c_int = MAXPPD + 1 as ::core::ffi::c_int;
pub const LXD: ::core::ffi::c_int = MAXPPD1 + PWSZD;
pub const XDOFF: ::core::ffi::c_int = LXD - FRSZD;
pub const HMAXPPD: ::core::ffi::c_int = MAXPPD / 2 as ::core::ffi::c_int;
pub const M1: ::core::ffi::c_int = MINPPD - 1 as ::core::ffi::c_int;
pub const M2: ::core::ffi::c_int = MAXPPD1;
pub const HDECF: ::core::ffi::c_int = DECF / 2 as ::core::ffi::c_int;
pub const INVDECF: ::core::ffi::c_float = 1.0f32 / 8 as ::core::ffi::c_int as ::core::ffi::c_float;
pub const MPTH4: ::core::ffi::c_double = 0.3f64;
pub const DEVTH: ::core::ffi::c_double = 0.25f64;
pub const TH1: ::core::ffi::c_double = 0.73f64;
pub const TH2: ::core::ffi::c_double = 0.4f64;
pub const LPTH1: ::core::ffi::c_double = 0.78f64;
pub const LPTH2: ::core::ffi::c_double = 0.43f64;
pub const MPDTH: ::core::ffi::c_double = 0.06f64;
pub const SMDTH: ::core::ffi::c_double = 0.095f64;
pub const SMDTH1: ::core::ffi::c_double = 1.0f64 - SMDTH;
pub const SMDTH2: ::core::ffi::c_double = 1.0f64 + SMDTH;
pub const MPR1: ::core::ffi::c_double = 1.0f64 - MPDTH;
pub const MPR2: ::core::ffi::c_double = 1.0f64 + MPDTH;
pub const MAX_NPEAKS: ::core::ffi::c_int = 7 as ::core::ffi::c_int;
#[no_mangle]
pub unsafe extern "C" fn bv32_coarsepitch(
    mut xw: *mut Float,
    mut xwdm: *mut Float,
    mut dfm: *mut Float,
    mut cpplast: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut xwd: [Float; 64] = [0.; 64];
    let mut _cor: [Float; 35] = [0.; 35];
    let mut _cor2: [Float; 35] = [0.; 35];
    let mut _energy: [Float; 35] = [0.; 35];
    let mut cor: *mut Float = ::core::ptr::null_mut::<Float>();
    let mut cor2: *mut Float = ::core::ptr::null_mut::<Float>();
    let mut energy: *mut Float = ::core::ptr::null_mut::<Float>();
    let mut cor2i: [Float; 7] = [0.; 7];
    let mut energyi: [Float; 7] = [0.; 7];
    let mut tmp: [Float; 84] = [0.; 84];
    let mut threshold: Float = 0.;
    let mut fp0: *mut Float = ::core::ptr::null_mut::<Float>();
    let mut fp1: *mut Float = ::core::ptr::null_mut::<Float>();
    let mut fp2: *mut Float = ::core::ptr::null_mut::<Float>();
    let mut fp3: *mut Float = ::core::ptr::null_mut::<Float>();
    let mut s: Float = 0.;
    let mut t: Float = 0.;
    let mut a: Float = 0.;
    let mut b: Float = 0.;
    let mut c: Float = 0.;
    let mut deltae: Float = 0.;
    let mut cor2max: Float = 0.;
    let mut energymax: Float = 0.;
    let mut cor2m: Float = 0.;
    let mut energym: Float = 0.;
    let mut ci: Float = 0.;
    let mut eni: Float = 0.;
    let mut cpp: ::core::ffi::c_int = 0;
    let mut maxdev: ::core::ffi::c_int = 0;
    let mut plag: [::core::ffi::c_int; 7] = [0; 7];
    let mut mplth: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut n: ::core::ffi::c_int = 0;
    let mut npeaks: ::core::ffi::c_int = 0;
    let mut imax: ::core::ffi::c_int = 0;
    let mut im: ::core::ffi::c_int = 0;
    let mut idx: [::core::ffi::c_int; 16] = [0; 16];
    let mut flag: ::core::ffi::c_int = 0;
    let mut mpflag: ::core::ffi::c_int = 0;
    cor = (&raw mut _cor as *mut Float).offset(1 as ::core::ffi::c_int as isize);
    cor2 = (&raw mut _cor2 as *mut Float).offset(1 as ::core::ffi::c_int as isize);
    energy = (&raw mut _energy as *mut Float).offset(1 as ::core::ffi::c_int as isize);
    Fcopy(&raw mut xwd as *mut Float, xwdm, XDOFF);
    fp1 = &raw mut tmp as *mut Float;
    fp2 = dfm;
    i = 0 as ::core::ffi::c_int;
    while i < DFO {
        let fresh0 = fp2;
        fp2 = fp2.offset(1);
        let fresh1 = fp1;
        fp1 = fp1.offset(1);
        *fresh1 = *fresh0;
        i += 1;
    }
    fp0 = (&raw mut xwd as *mut Float).offset(XDOFF as isize);
    fp3 = xw;
    i = 0 as ::core::ffi::c_int;
    while i < FRSZD {
        k = 0 as ::core::ffi::c_int;
        while k < DECF {
            let fresh2 = fp3;
            fp3 = fp3.offset(1);
            t = *fresh2;
            fp2 = fp1.offset(-(1 as ::core::ffi::c_int as isize));
            j = 0 as ::core::ffi::c_int;
            while j < DFO {
                let fresh3 = fp2;
                fp2 = fp2.offset(-1);
                t -= bv32_adf[(j + 1 as ::core::ffi::c_int) as usize] * *fresh3;
                j += 1;
            }
            let fresh4 = fp1;
            fp1 = fp1.offset(1);
            *fresh4 = t;
            k += 1;
        }
        fp2 = fp1.offset(-(1 as ::core::ffi::c_int as isize));
        let fresh5 = fp2;
        fp2 = fp2.offset(-1);
        t = bv32_bdf[0 as ::core::ffi::c_int as usize] * *fresh5;
        j = 0 as ::core::ffi::c_int;
        while j < DFO {
            let fresh6 = fp2;
            fp2 = fp2.offset(-1);
            t += bv32_bdf[(j + 1 as ::core::ffi::c_int) as usize] * *fresh6;
            j += 1;
        }
        let fresh7 = fp0;
        fp0 = fp0.offset(1);
        *fresh7 = t;
        i += 1;
    }
    fp1 = fp1.offset(-(DFO as isize));
    i = 0 as ::core::ffi::c_int;
    while i < DFO {
        let fresh8 = fp1;
        fp1 = fp1.offset(1);
        *dfm.offset(i as isize) = *fresh8;
        i += 1;
    }
    Fcopy(
        xwdm,
        (&raw mut xwd as *mut Float).offset(FRSZD as isize),
        XDOFF,
    );
    fp0 = (&raw mut xwd as *mut Float).offset(MAXPPD1 as isize);
    fp1 = (&raw mut xwd as *mut Float)
        .offset(MAXPPD1 as isize)
        .offset(-(M1 as isize));
    t = 0.0f64 as Float;
    s = t;
    i = 0 as ::core::ffi::c_int;
    while i < LXD - MAXPPD1 {
        s += *fp1 * *fp1;
        let fresh9 = fp0;
        fp0 = fp0.offset(1);
        let fresh10 = fp1;
        fp1 = fp1.offset(1);
        t += *fresh9 * *fresh10;
        i += 1;
    }
    if s < 1.0e-10f64 {
        t = 0.0f64 as Float;
        s = t;
    }
    *energy.offset((M1 - 1 as ::core::ffi::c_int) as isize) = s;
    *cor.offset((M1 - 1 as ::core::ffi::c_int) as isize) = t;
    if t > 0.0f64 {
        *cor2.offset((M1 - 1 as ::core::ffi::c_int) as isize) = t * t;
    } else {
        *cor2.offset((M1 - 1 as ::core::ffi::c_int) as isize) = -t * t;
    }
    fp2 = (&raw mut xwd as *mut Float)
        .offset(LXD as isize)
        .offset(-(M1 as isize))
        .offset(-(1 as ::core::ffi::c_int as isize));
    fp3 = (&raw mut xwd as *mut Float)
        .offset(MAXPPD1 as isize)
        .offset(-(M1 as isize))
        .offset(-(1 as ::core::ffi::c_int as isize));
    i = M1;
    while i < M2 {
        fp0 = (&raw mut xwd as *mut Float).offset(MAXPPD1 as isize);
        fp1 = (&raw mut xwd as *mut Float)
            .offset(MAXPPD1 as isize)
            .offset(-(i as isize))
            .offset(-(1 as ::core::ffi::c_int as isize));
        t = 0.0f64 as Float;
        j = 0 as ::core::ffi::c_int;
        while j < LXD - MAXPPD1 {
            let fresh11 = fp0;
            fp0 = fp0.offset(1);
            let fresh12 = fp1;
            fp1 = fp1.offset(1);
            t += *fresh11 * *fresh12;
            j += 1;
        }
        s = s - *fp2 * *fp2 + *fp3 * *fp3;
        if s < 1.0e-10f64 {
            t = 0.0f64 as Float;
            s = t;
        }
        *cor.offset(i as isize) = t;
        if t > 0.0f64 {
            *cor2.offset(i as isize) = t * t;
        } else {
            *cor2.offset(i as isize) = -t * t;
        }
        fp2 = fp2.offset(-1);
        fp3 = fp3.offset(-1);
        *energy.offset(i as isize) = s;
        i += 1;
    }
    npeaks = 0 as ::core::ffi::c_int;
    n = MINPPD - 1 as ::core::ffi::c_int;
    while npeaks < MAX_NPEAKS && n < MAXPPD {
        if *cor2.offset(n as isize) * *energy.offset((n - 1 as ::core::ffi::c_int) as isize)
            > *cor2.offset((n - 1 as ::core::ffi::c_int) as isize) * *energy.offset(n as isize)
            && *cor2.offset(n as isize) * *energy.offset((n + 1 as ::core::ffi::c_int) as isize)
                > *cor2.offset((n + 1 as ::core::ffi::c_int) as isize) * *energy.offset(n as isize)
            && *cor2.offset(n as isize) > 0 as ::core::ffi::c_int as Float
        {
            idx[npeaks as usize] = n;
            npeaks += 1;
        }
        n += 1;
    }
    if npeaks == 0 as ::core::ffi::c_int {
        return MINPPD * cpp_scale;
    }
    if npeaks == 1 as ::core::ffi::c_int {
        return (idx[0 as ::core::ffi::c_int as usize] + 1 as ::core::ffi::c_int) * cpp_scale;
    }
    cor2max = -1e30f64 as Float;
    energymax = 1.0f64;
    imax = 0 as ::core::ffi::c_int;
    i = 0 as ::core::ffi::c_int;
    while i < npeaks {
        n = idx[i as usize];
        a = 0.5f64
            * (*cor.offset((n + 1 as ::core::ffi::c_int) as isize)
                + *cor.offset((n - 1 as ::core::ffi::c_int) as isize))
            - *cor.offset(n as isize);
        b = 0.5f64
            * (*cor.offset((n + 1 as ::core::ffi::c_int) as isize)
                - *cor.offset((n - 1 as ::core::ffi::c_int) as isize));
        c = *cor.offset(n as isize);
        im = 0 as ::core::ffi::c_int;
        cor2m = *cor2.offset(n as isize);
        energym = *energy.offset(n as isize);
        eni = *energy.offset(n as isize);
        if *cor2.offset((n + 1 as ::core::ffi::c_int) as isize)
            * *energy.offset((n - 1 as ::core::ffi::c_int) as isize)
            > *cor2.offset((n - 1 as ::core::ffi::c_int) as isize)
                * *energy.offset((n + 1 as ::core::ffi::c_int) as isize)
        {
            deltae =
                (*energy.offset((n + 1 as ::core::ffi::c_int) as isize) - eni) * INVDECF as Float;
            k = 0 as ::core::ffi::c_int;
            while k < HDECF {
                ci = a * bv32_x2[k as usize] + b * bv32_x[k as usize] + c;
                eni += deltae;
                if ci * ci * energym > cor2m * eni {
                    im = k + 1 as ::core::ffi::c_int;
                    cor2m = ci * ci;
                    energym = eni;
                }
                k += 1;
            }
        } else {
            deltae =
                (*energy.offset((n - 1 as ::core::ffi::c_int) as isize) - eni) * INVDECF as Float;
            k = 0 as ::core::ffi::c_int;
            while k < HDECF {
                ci = a * bv32_x2[k as usize] - b * bv32_x[k as usize] + c;
                eni += deltae;
                if ci * ci * energym > cor2m * eni {
                    im = -k - 1 as ::core::ffi::c_int;
                    cor2m = ci * ci;
                    energym = eni;
                }
                k += 1;
            }
        }
        plag[i as usize] = (idx[i as usize] + 1 as ::core::ffi::c_int) * cpp_scale + im;
        cor2i[i as usize] = cor2m;
        energyi[i as usize] = energym;
        if cor2m * energymax > cor2max * energym {
            imax = i;
            cor2max = cor2m;
            energymax = energym;
        }
        i += 1;
    }
    cpp = plag[imax as usize];
    mplth = plag[(npeaks - 1 as ::core::ffi::c_int) as usize];
    maxdev = (DEVTH * cpplast as ::core::ffi::c_double) as ::core::ffi::c_int;
    im = -(1 as ::core::ffi::c_int);
    cor2m = -1.0e30f64 as Float;
    energym = 1.0f64;
    i = 0 as ::core::ffi::c_int;
    while i < npeaks {
        if abs(plag[i as usize] - cpplast) <= maxdev {
            if cor2i[i as usize] * energym > cor2m * energyi[i as usize] {
                im = i;
                cor2m = cor2i[i as usize];
                energym = energyi[i as usize];
            }
        }
        i += 1;
    }
    i = 0 as ::core::ffi::c_int;
    while (plag[i as usize] as ::core::ffi::c_double) < 0.5f64 * mplth as ::core::ffi::c_double {
        if i != im {
            threshold = TH1 as Float;
        } else {
            threshold = TH2 as Float;
        }
        if cor2i[i as usize] * energymax > threshold * cor2max * energyi[i as usize] {
            flag = 1 as ::core::ffi::c_int;
            j = i + 1 as ::core::ffi::c_int;
            k = 0 as ::core::ffi::c_int;
            s = (2.0f32 * plag[i as usize] as ::core::ffi::c_float) as Float;
            while s <= mplth as Float {
                mpflag = 0 as ::core::ffi::c_int;
                a = MPR1 * s;
                b = MPR2 * s;
                while j < npeaks {
                    if plag[j as usize] as Float > b {
                        break;
                    }
                    if plag[j as usize] as Float > a {
                        if k < 4 as ::core::ffi::c_int {
                            c = bv32_MPTH[k as usize];
                        } else {
                            c = MPTH4 as Float;
                        }
                        if cor2i[j as usize] * energymax > c * cor2max * energyi[j as usize] {
                            mpflag = 1 as ::core::ffi::c_int;
                            break;
                        }
                    }
                    j += 1;
                }
                if mpflag == 0 as ::core::ffi::c_int {
                    flag = 0 as ::core::ffi::c_int;
                    break;
                } else {
                    k += 1;
                    s += plag[i as usize] as Float;
                }
            }
            if flag == 1 as ::core::ffi::c_int {
                return plag[i as usize];
            }
        }
        i += 1;
        if i == npeaks {
            break;
        }
    }
    if im != -(1 as ::core::ffi::c_int) {
        if im == imax {
            return cpp;
        }
        if im < imax {
            if cor2m * energymax > LPTH2 * cor2max * energym {
                if plag[im as usize] > HMAXPPD * cpp_scale {
                    return plag[im as usize];
                }
                k = 2 as ::core::ffi::c_int;
                while k <= 5 as ::core::ffi::c_int {
                    s = (plag[imax as usize] as ::core::ffi::c_float / k as ::core::ffi::c_float)
                        as Float;
                    a = SMDTH1 * s;
                    b = SMDTH2 * s;
                    if plag[im as usize] as Float > a && (plag[im as usize] as Float) < b {
                        return plag[im as usize];
                    }
                    k += 1;
                }
            }
        } else if cor2m * energymax > LPTH1 * cor2max * energym {
            return plag[im as usize];
        }
    }
    return cpp;
}
