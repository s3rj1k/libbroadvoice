extern "C" {
    static bv32_cccb: [Float; 128];
}
pub type __int16_t = i16;
pub type int16_t = __int16_t;
pub type Float = ::core::ffi::c_double;
pub const MAXPP: ::core::ffi::c_int = 265 as ::core::ffi::c_int;
pub const NSF: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const SFRSZ: ::core::ffi::c_int = 40 as ::core::ffi::c_int;
pub const MAXPP1: ::core::ffi::c_int = MAXPP + 1 as ::core::ffi::c_int;
pub const VDIM: ::core::ffi::c_int = 4 as ::core::ffi::c_int;
pub const CBSZ: ::core::ffi::c_int = 32 as ::core::ffi::c_int;
pub const LTMOFF: ::core::ffi::c_int = MAXPP1;
#[no_mangle]
pub unsafe extern "C" fn bv32_excdec_w_LT_synth(
    mut ltsymd: *mut Float,
    mut idx: *mut int16_t,
    mut gainq: *mut Float,
    mut b: *mut Float,
    mut pp: int16_t,
    mut EE: *mut Float,
) {
    let mut a0: Float = 0.;
    let mut fp1: *mut Float = ::core::ptr::null_mut::<Float>();
    let mut fp2: *mut Float = ::core::ptr::null_mut::<Float>();
    let mut fp3: *const Float = ::core::ptr::null::<Float>();
    let mut gain: Float = 0.;
    let mut i: ::core::ffi::c_int = 0;
    let mut m: ::core::ffi::c_int = 0;
    let mut n: ::core::ffi::c_int = 0;
    let mut id: ::core::ffi::c_int = 0;
    let mut ip: *mut int16_t = ::core::ptr::null_mut::<int16_t>();
    let mut E: Float = 0.0f64;
    let mut t: Float = 0.;
    ip = idx;
    fp1 = ltsymd.offset(LTMOFF as isize) as *mut Float;
    fp2 = ltsymd.offset((LTMOFF - pp as ::core::ffi::c_int + 1 as ::core::ffi::c_int) as isize)
        as *mut Float;
    i = 0 as ::core::ffi::c_int;
    while i < NSF {
        E = 0.0f64 as Float;
        m = 0 as ::core::ffi::c_int;
        while m < SFRSZ {
            let fresh0 = ip;
            ip = ip.offset(1);
            id = *fresh0 as ::core::ffi::c_int;
            if id < CBSZ {
                gain = *gainq.offset(i as isize);
            } else {
                gain = -*gainq.offset(i as isize);
                id -= CBSZ;
            }
            fp3 =
                (&raw const bv32_cccb as *const Float).offset((id * VDIM) as isize) as *const Float;
            n = 0 as ::core::ffi::c_int;
            while n < VDIM {
                let fresh1 = fp2;
                fp2 = fp2.offset(-1);
                a0 = *b.offset(0 as ::core::ffi::c_int as isize) * *fresh1;
                let fresh2 = fp2;
                fp2 = fp2.offset(-1);
                a0 += *b.offset(1 as ::core::ffi::c_int as isize) * *fresh2;
                a0 += *b.offset(2 as ::core::ffi::c_int as isize) * *fp2;
                let fresh3 = fp3;
                fp3 = fp3.offset(1);
                t = *fresh3 * gain;
                E += t * t;
                let fresh4 = fp1;
                fp1 = fp1.offset(1);
                *fresh4 = a0 + t;
                fp2 = fp2.offset(3 as ::core::ffi::c_int as isize) as *mut Float;
                n += 1;
            }
            m += VDIM;
        }
        i += 1;
    }
    *EE = E;
}
