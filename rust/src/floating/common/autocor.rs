pub type Float = ::core::ffi::c_double;
#[no_mangle]
pub unsafe extern "C" fn Autocor(
    mut r: *mut Float,
    mut x: *mut Float,
    mut window: *const Float,
    mut l_window: ::core::ffi::c_int,
    mut m: ::core::ffi::c_int,
) {
    let mut buf: [Float; 320] = [0.; 320];
    let mut a0: Float = 0.;
    let mut i: ::core::ffi::c_int = 0;
    let mut n: ::core::ffi::c_int = 0;
    n = 0 as ::core::ffi::c_int;
    while n < l_window {
        buf[n as usize] = *x.offset(n as isize) * *window.offset(n as isize);
        n += 1;
    }
    i = 0 as ::core::ffi::c_int;
    while i <= m {
        a0 = 0.0f64;
        n = i;
        while n < l_window {
            a0 += buf[n as usize] * buf[(n - i) as usize];
            n += 1;
        }
        *r.offset(i as isize) = a0;
        i += 1;
    }
}
