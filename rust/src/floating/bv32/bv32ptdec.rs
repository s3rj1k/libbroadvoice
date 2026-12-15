extern "C" {
    static bv32_pp9cb: [Float; 288];
}
pub type __int16_t = i16;
pub type int16_t = __int16_t;
pub type Float = ::core::ffi::c_double;
#[no_mangle]
pub unsafe extern "C" fn bv32_pp3dec(mut idx: int16_t, mut b: *mut Float) {
    let mut fp: *const Float = ::core::ptr::null::<Float>();
    let mut i: ::core::ffi::c_int = 0;
    fp = (&raw const bv32_pp9cb as *const Float)
        .offset((idx as ::core::ffi::c_int * 9 as ::core::ffi::c_int) as isize);
    i = 0 as ::core::ffi::c_int;
    while i < 3 as ::core::ffi::c_int {
        *b.offset(i as isize) = (*fp.offset(i as isize) as ::core::ffi::c_double * 0.5f64) as Float;
        i += 1;
    }
}
