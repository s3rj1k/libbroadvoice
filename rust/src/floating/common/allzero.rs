pub type __int16_t = i16;
pub type int16_t = __int16_t;
pub type Float = ::core::ffi::c_double;
#[no_mangle]
pub unsafe extern "C" fn azfilter(
    mut a: *const Float,
    mut m: ::core::ffi::c_int,
    mut x: *mut Float,
    mut y: *mut Float,
    mut lg: ::core::ffi::c_int,
    mut mem: *mut Float,
    mut update: int16_t,
) {
    let mut buf: [Float; 168] = [0.; 168];
    let mut a0: Float = 0.;
    let mut fp0: *mut Float = ::core::ptr::null_mut::<Float>();
    let mut fp1: *mut Float = ::core::ptr::null_mut::<Float>();
    let mut i: ::core::ffi::c_int = 0;
    let mut n: ::core::ffi::c_int = 0;
    fp0 = mem.offset((m - 1 as ::core::ffi::c_int) as isize) as *mut Float;
    i = 0 as ::core::ffi::c_int;
    while i < m {
        let fresh0 = fp0;
        fp0 = fp0.offset(-1);
        buf[i as usize] = *fresh0;
        i += 1;
    }
    fp1 = (&raw mut buf as *mut Float).offset((m - 1 as ::core::ffi::c_int) as isize) as *mut Float;
    n = 0 as ::core::ffi::c_int;
    while n < lg {
        fp1 = (&raw mut buf as *mut Float).offset(n as isize) as *mut Float;
        a0 = 0.0f64;
        i = m;
        while i > 0 as ::core::ffi::c_int {
            let fresh1 = fp1;
            fp1 = fp1.offset(1);
            a0 += *fresh1 * *a.offset(i as isize);
            i -= 1;
        }
        *fp1 = *x.offset(n as isize);
        *y.offset(n as isize) =
            a0 + *x.offset(n as isize) * *a.offset(0 as ::core::ffi::c_int as isize);
        n += 1;
    }
    if update != 0 {
        i = 0 as ::core::ffi::c_int;
        while i < m {
            let fresh2 = fp1;
            fp1 = fp1.offset(-1);
            *mem.offset(i as isize) = *fresh2;
            i += 1;
        }
    }
}
