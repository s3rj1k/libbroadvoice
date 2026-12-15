pub type Float = ::core::ffi::c_double;
#[no_mangle]
pub unsafe extern "C" fn Levinson(
    mut r: *mut Float,
    mut a: *mut Float,
    mut old_a: *mut Float,
    mut m: ::core::ffi::c_int,
) {
    let mut current_block: u64;
    let mut alpha: Float = 0.;
    let mut a0: Float = 0.;
    let mut a1: Float = 0.;
    let mut rc: Float = 0.;
    let mut aip: *mut Float = ::core::ptr::null_mut::<Float>();
    let mut aib: *mut Float = ::core::ptr::null_mut::<Float>();
    let mut alp: *mut Float = ::core::ptr::null_mut::<Float>();
    let mut mh: ::core::ffi::c_int = 0;
    let mut minc: ::core::ffi::c_int = 0;
    let mut ip: ::core::ffi::c_int = 0;
    *a = 1.0f64 as Float;
    if !(*r <= 0.0f64) {
        rc = -*r.offset(1 as ::core::ffi::c_int as isize) / *r;
        *a.offset(1 as ::core::ffi::c_int as isize) = rc;
        alpha = *r + *r.offset(1 as ::core::ffi::c_int as isize) * rc;
        if !(alpha <= 0.0f64) {
            minc = 2 as ::core::ffi::c_int;
            loop {
                if !(minc <= m) {
                    current_block = 14401909646449704462;
                    break;
                }
                a0 = 0.0f64 as Float;
                aip = a;
                aib = r.offset(minc as isize);
                ip = 0 as ::core::ffi::c_int;
                while ip <= minc - 1 as ::core::ffi::c_int {
                    let fresh0 = aib;
                    aib = aib.offset(-1);
                    let fresh1 = aip;
                    aip = aip.offset(1);
                    a0 = a0 + *fresh0 * *fresh1;
                    ip += 1;
                }
                rc = -a0 / alpha;
                mh = minc / 2 as ::core::ffi::c_int;
                aip = a.offset(1 as ::core::ffi::c_int as isize);
                aib = a
                    .offset(minc as isize)
                    .offset(-(1 as ::core::ffi::c_int as isize));
                ip = 1 as ::core::ffi::c_int;
                while ip <= mh {
                    a1 = *aip + rc * *aib;
                    *aib = *aib + rc * *aip;
                    aib = aib.offset(-1);
                    let fresh2 = aip;
                    aip = aip.offset(1);
                    *fresh2 = a1;
                    ip += 1;
                }
                *a.offset(minc as isize) = rc;
                alpha = alpha + rc * a0;
                if alpha <= 0.0f64 {
                    current_block = 9167406298134437679;
                    break;
                }
                minc += 1;
            }
            match current_block {
                9167406298134437679 => {}
                _ => {
                    aip = a;
                    alp = old_a;
                    ip = 0 as ::core::ffi::c_int;
                    while ip <= m {
                        let fresh3 = aip;
                        aip = aip.offset(1);
                        let fresh4 = alp;
                        alp = alp.offset(1);
                        *fresh4 = *fresh3;
                        ip += 1;
                    }
                    return;
                }
            }
        }
    }
    aip = a;
    alp = old_a;
    ip = 0 as ::core::ffi::c_int;
    while ip <= m {
        let fresh5 = alp;
        alp = alp.offset(1);
        let fresh6 = aip;
        aip = aip.offset(1);
        *fresh6 = *fresh5;
        ip += 1;
    }
}
