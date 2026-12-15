extern "C" {
    fn abs(__x: ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn Fcopy(y: *mut Float, x: *mut Float, size: ::core::ffi::c_int);
    fn Fzero(x: *mut Float, size: ::core::ffi::c_int);
    static bv16_adf: [Float; 5];
    static bv16_bdf: [Float; 5];
    static bv16_x: [Float; 2];
    static bv16_x2: [Float; 2];
    static bv16_MPTH: [Float; 4];
}
pub type Float = ::core::ffi::c_double;
pub const FRSZ: ::core::ffi::c_int = 40 as ::core::ffi::c_int;
pub const MAXPP: ::core::ffi::c_int = 137 as ::core::ffi::c_int;
pub const MINPP: ::core::ffi::c_int = 10 as ::core::ffi::c_int;
pub const PWSZ: ::core::ffi::c_int = 120 as ::core::ffi::c_int;
pub const cpp_Qvalue: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const cpp_scale: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << cpp_Qvalue;
pub const MAX_NPEAKS: ::core::ffi::c_int = 7 as ::core::ffi::c_int;
pub const MPTH4: ::core::ffi::c_double = 0.3f64;
pub const DEVTH: ::core::ffi::c_double = 0.25f64;
pub const TH1: ::core::ffi::c_double = 0.73f64;
pub const TH2: ::core::ffi::c_double = 0.4f64;
pub const LPTH1: ::core::ffi::c_double = 0.79f64;
pub const LPTH2: ::core::ffi::c_double = 0.43f64;
pub const MPDTH: ::core::ffi::c_double = 0.065f64;
pub const SMDTH: ::core::ffi::c_double = 0.095f64;
pub const SMDTH1: ::core::ffi::c_double = 1.0f64 - SMDTH;
pub const SMDTH2: ::core::ffi::c_double = 1.0f64 + SMDTH;
pub const MPR1: ::core::ffi::c_double = 1.0f64 - MPDTH;
pub const MPR2: ::core::ffi::c_double = 1.0f64 + MPDTH;
pub const DECF: ::core::ffi::c_int = 4 as ::core::ffi::c_int;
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
pub const INVDECF: ::core::ffi::c_float = 1.0f32 / 4 as ::core::ffi::c_int as ::core::ffi::c_float;
#[no_mangle]
pub unsafe extern "C" fn coarsepitch(
    mut xw: *mut Float,
    mut xwdm: *mut Float,
    mut dfm: *mut Float,
    mut cpplast: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut xwd: [Float; 65] = [0.; 65];
    let mut cor: [Float; 35] = [0.; 35];
    let mut cor2: [Float; 35] = [0.; 35];
    let mut energy: [Float; 35] = [0.; 35];
    let mut cor2i: [Float; 17] = [0.; 17];
    let mut energyi: [Float; 17] = [0.; 17];
    let mut mplth: Float = 0.;
    let mut tmp: [Float; 44] = [0.; 44];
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
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut n: ::core::ffi::c_int = 0;
    let mut npeaks: ::core::ffi::c_int = 0;
    let mut imax: ::core::ffi::c_int = 0;
    let mut im: ::core::ffi::c_int = 0;
    let mut idx: [::core::ffi::c_int; 17] = [0; 17];
    let mut plag: [::core::ffi::c_int; 17] = [0; 17];
    let mut cpp: ::core::ffi::c_int = 0;
    let mut maxdev: ::core::ffi::c_int = 0;
    let mut flag: ::core::ffi::c_int = 0;
    let mut mpflag: ::core::ffi::c_int = 0;
    Fzero(&raw mut cor as *mut Float, MAXPPD1);
    Fzero(&raw mut energy as *mut Float, MAXPPD1);
    Fcopy(&raw mut xwd as *mut Float, xwdm, XDOFF);
    Fcopy(&raw mut tmp as *mut Float, dfm, DFO);
    fp0 = (&raw mut xwd as *mut Float).offset(XDOFF as isize);
    fp1 = (&raw mut tmp as *mut Float).offset(DFO as isize);
    fp3 = xw;
    i = 0 as ::core::ffi::c_int;
    while i < FRSZD {
        k = 0 as ::core::ffi::c_int;
        while k < DECF {
            let fresh0 = fp3;
            fp3 = fp3.offset(1);
            t = *fresh0;
            fp2 = fp1.offset(-(1 as ::core::ffi::c_int as isize));
            j = 0 as ::core::ffi::c_int;
            while j < DFO {
                let fresh1 = fp2;
                fp2 = fp2.offset(-1);
                t -= bv16_adf[(j + 1 as ::core::ffi::c_int) as usize] * *fresh1;
                j += 1;
            }
            let fresh2 = fp1;
            fp1 = fp1.offset(1);
            *fresh2 = t;
            k += 1;
        }
        fp2 = fp1.offset(-(1 as ::core::ffi::c_int as isize));
        let fresh3 = fp2;
        fp2 = fp2.offset(-1);
        t = bv16_bdf[0 as ::core::ffi::c_int as usize] * *fresh3;
        j = 0 as ::core::ffi::c_int;
        while j < DFO {
            let fresh4 = fp2;
            fp2 = fp2.offset(-1);
            t += bv16_bdf[(j + 1 as ::core::ffi::c_int) as usize] * *fresh4;
            j += 1;
        }
        let fresh5 = fp0;
        fp0 = fp0.offset(1);
        *fresh5 = t;
        i += 1;
    }
    fp1 = fp1.offset(-(DFO as isize));
    i = 0 as ::core::ffi::c_int;
    while i < DFO {
        let fresh6 = fp1;
        fp1 = fp1.offset(1);
        *dfm.offset(i as isize) = *fresh6;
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
        let fresh7 = fp0;
        fp0 = fp0.offset(1);
        let fresh8 = fp1;
        fp1 = fp1.offset(1);
        t += *fresh7 * *fresh8;
        i += 1;
    }
    energy[(M1 - 1 as ::core::ffi::c_int) as usize] = s;
    cor[(M1 - 1 as ::core::ffi::c_int) as usize] = t;
    if t > 0.0f64 {
        cor2[(M1 - 1 as ::core::ffi::c_int) as usize] = t * t;
    } else {
        cor2[(M1 - 1 as ::core::ffi::c_int) as usize] = -t * t;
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
            let fresh9 = fp0;
            fp0 = fp0.offset(1);
            let fresh10 = fp1;
            fp1 = fp1.offset(1);
            t += *fresh9 * *fresh10;
            j += 1;
        }
        cor[i as usize] = t;
        if t > 0.0f64 {
            cor2[i as usize] = t * t;
        } else {
            cor2[i as usize] = -t * t;
        }
        s = s - *fp2 * *fp2 + *fp3 * *fp3;
        fp2 = fp2.offset(-1);
        fp3 = fp3.offset(-1);
        energy[i as usize] = s;
        i += 1;
    }
    npeaks = 0 as ::core::ffi::c_int;
    n = MINPPD - 1 as ::core::ffi::c_int;
    while n < MAXPPD && npeaks < MAX_NPEAKS {
        if cor2[n as usize] * energy[(n - 1 as ::core::ffi::c_int) as usize]
            > cor2[(n - 1 as ::core::ffi::c_int) as usize] * energy[n as usize]
            && cor2[n as usize] * energy[(n + 1 as ::core::ffi::c_int) as usize]
                > cor2[(n + 1 as ::core::ffi::c_int) as usize] * energy[n as usize]
            && cor2[n as usize] > 0 as ::core::ffi::c_int as Float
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
            * (cor[(n + 1 as ::core::ffi::c_int) as usize]
                + cor[(n - 1 as ::core::ffi::c_int) as usize])
            - cor[n as usize];
        b = 0.5f64
            * (cor[(n + 1 as ::core::ffi::c_int) as usize]
                - cor[(n - 1 as ::core::ffi::c_int) as usize]);
        c = cor[n as usize];
        im = 0 as ::core::ffi::c_int;
        cor2m = cor2[n as usize];
        energym = energy[n as usize];
        eni = energy[n as usize];
        if cor2[(n + 1 as ::core::ffi::c_int) as usize]
            * energy[(n - 1 as ::core::ffi::c_int) as usize]
            > cor2[(n - 1 as ::core::ffi::c_int) as usize]
                * energy[(n + 1 as ::core::ffi::c_int) as usize]
        {
            deltae = (energy[(n + 1 as ::core::ffi::c_int) as usize] - eni) * INVDECF as Float;
            k = 0 as ::core::ffi::c_int;
            while k < HDECF {
                ci = a * bv16_x2[k as usize] + b * bv16_x[k as usize] + c;
                eni += deltae;
                if ci * ci * energym > cor2m * eni {
                    im = k + 1 as ::core::ffi::c_int;
                    cor2m = ci * ci;
                    energym = eni;
                }
                k += 1;
            }
        } else {
            deltae = (energy[(n - 1 as ::core::ffi::c_int) as usize] - eni) * INVDECF as Float;
            k = 0 as ::core::ffi::c_int;
            while k < HDECF {
                ci = a * bv16_x2[k as usize] - b * bv16_x[k as usize] + c;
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
    mplth = (plag[(npeaks - 1 as ::core::ffi::c_int) as usize] as ::core::ffi::c_double * 1.0f64
        / DECF as ::core::ffi::c_double) as Float;
    maxdev = (DEVTH * cpplast as ::core::ffi::c_double) as ::core::ffi::c_int;
    im = -(1 as ::core::ffi::c_int);
    cor2m = -1e30f64 as Float;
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
    while (plag[i as usize] as ::core::ffi::c_double)
        < 0.5f64 * mplth as ::core::ffi::c_double * DECF as ::core::ffi::c_double
    {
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
            while s <= mplth * DECF as Float {
                mpflag = 0 as ::core::ffi::c_int;
                a = MPR1 * s;
                b = MPR2 * s;
                while j < npeaks {
                    if plag[j as usize] as Float > b {
                        break;
                    }
                    if plag[j as usize] as Float > a {
                        if k < 4 as ::core::ffi::c_int {
                            c = bv16_MPTH[k as usize];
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
