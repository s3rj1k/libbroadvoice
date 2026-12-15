pub type Float = ::core::ffi::c_double;
#[no_mangle]
pub unsafe extern "C" fn stblchck(
    mut x: *mut Float,
    mut vdim: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut k: ::core::ffi::c_int = 0;
    let mut stbl: ::core::ffi::c_int = 0;
    if *x.offset(0 as ::core::ffi::c_int as isize) < 0.0f64 {
        stbl = 0 as ::core::ffi::c_int;
    } else {
        stbl = 1 as ::core::ffi::c_int;
        k = 1 as ::core::ffi::c_int;
        while k < vdim {
            if *x.offset(k as isize) - *x.offset((k - 1 as ::core::ffi::c_int) as isize) < 0.0f64 {
                stbl = 0 as ::core::ffi::c_int;
            }
            k += 1;
        }
    }
    return stbl;
}
