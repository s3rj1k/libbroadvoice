extern "C" {
    fn cos(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
}
pub type Float = ::core::ffi::c_double;
pub const LPCO: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
pub const PI: ::core::ffi::c_double = 3.14159265358979f64;
#[no_mangle]
pub unsafe extern "C" fn lsp2a(mut lsp: *mut Float, mut a: *mut Float) {
    let mut c1: Float = 0.;
    let mut c2: Float = 0.;
    let mut p: [Float; 9] = [0.; 9];
    let mut q: [Float; 9] = [0.; 9];
    let mut orderd2: ::core::ffi::c_int = 0;
    let mut n: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut nor: ::core::ffi::c_int = 0;
    orderd2 = LPCO / 2 as ::core::ffi::c_int;
    i = 1 as ::core::ffi::c_int;
    while i <= LPCO {
        q[i as usize] = 0.0f64 as Float;
        p[i as usize] = q[i as usize];
        i += 1;
    }
    q[0 as ::core::ffi::c_int as usize] = 1.0f64 as Float;
    p[0 as ::core::ffi::c_int as usize] = q[0 as ::core::ffi::c_int as usize];
    n = 1 as ::core::ffi::c_int;
    while n <= orderd2 {
        nor = 2 as ::core::ffi::c_int * n;
        c1 = (2.0f64
            * cos(
                PI * *lsp.offset((nor - 1 as ::core::ffi::c_int) as isize) as ::core::ffi::c_double
            )) as Float;
        c2 = (2.0f64
            * cos(
                PI * *lsp.offset((nor - 2 as ::core::ffi::c_int) as isize) as ::core::ffi::c_double
            )) as Float;
        i = nor;
        while i >= 2 as ::core::ffi::c_int {
            q[i as usize] += q[(i - 2 as ::core::ffi::c_int) as usize]
                - c1 * q[(i - 1 as ::core::ffi::c_int) as usize];
            p[i as usize] += p[(i - 2 as ::core::ffi::c_int) as usize]
                - c2 * p[(i - 1 as ::core::ffi::c_int) as usize];
            i -= 1;
        }
        q[1 as ::core::ffi::c_int as usize] -= c1;
        p[1 as ::core::ffi::c_int as usize] -= c2;
        n += 1;
    }
    *a.offset(0 as ::core::ffi::c_int as isize) = 1.0f64 as Float;
    *a.offset(1 as ::core::ffi::c_int as isize) =
        0.5f64 * (p[1 as ::core::ffi::c_int as usize] + q[1 as ::core::ffi::c_int as usize]);
    i = 1 as ::core::ffi::c_int;
    n = 2 as ::core::ffi::c_int;
    while i < LPCO {
        *a.offset(n as isize) =
            0.5f64 * (p[i as usize] + p[n as usize] + q[n as usize] - q[i as usize]);
        i += 1;
        n += 1;
    }
}
