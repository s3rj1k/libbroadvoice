pub type __int16_t = i16;
pub type int16_t = __int16_t;
pub type Float = ::core::ffi::c_double;
#[no_mangle]
pub unsafe extern "C" fn Fcopy(mut y: *mut Float, mut x: *mut Float, mut size: ::core::ffi::c_int) {
    let mut yp: *mut Float = y;
    let mut xp: *mut Float = x;
    let mut n: ::core::ffi::c_int = size;
    loop {
        let fresh0 = n;
        n = n - 1;
        if !(fresh0 > 0 as ::core::ffi::c_int) {
            break;
        }
        let fresh1 = xp;
        xp = xp.offset(1);
        let fresh2 = yp;
        yp = yp.offset(1);
        *fresh2 = *fresh1;
    }
}
#[no_mangle]
pub unsafe extern "C" fn Fzero(mut x: *mut Float, mut size: ::core::ffi::c_int) {
    let mut xp: *mut Float = x;
    let mut n: ::core::ffi::c_int = size;
    loop {
        let fresh3 = n;
        n = n - 1;
        if !(fresh3 > 0 as ::core::ffi::c_int) {
            break;
        }
        let fresh4 = xp;
        xp = xp.offset(1);
        *fresh4 = 0.0f64 as Float;
    }
}
#[no_mangle]
pub unsafe extern "C" fn F2s(mut s: *mut int16_t, mut f: *mut Float, mut size: ::core::ffi::c_int) {
    let mut t: Float = 0.;
    let mut v: int16_t = 0;
    let mut sp: *mut int16_t = s;
    let mut fp: *mut Float = f;
    let mut i: ::core::ffi::c_int = 0;
    i = 0 as ::core::ffi::c_int;
    while i < size {
        let fresh5 = fp;
        fp = fp.offset(1);
        t = *fresh5;
        if t >= 0 as ::core::ffi::c_int as Float {
            t += 0.5f64;
        } else {
            t -= 0.5f64;
        }
        if t > 32767.0f64 {
            v = 32767 as int16_t;
        } else if t < -32768.0f64 {
            v = -(32768 as ::core::ffi::c_int) as int16_t;
        } else {
            v = t as int16_t;
        }
        let fresh6 = sp;
        sp = sp.offset(1);
        *fresh6 = v;
        i += 1;
    }
}
