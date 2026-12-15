pub type Float = ::core::ffi::c_double;
pub const LSPMIN: ::core::ffi::c_double = 0.00150f64;
pub const LSPMAX: ::core::ffi::c_double = 0.99775f64;
pub const DLSPMIN: ::core::ffi::c_double = 0.01250f64;
#[no_mangle]
pub unsafe extern "C" fn stblz_lsp(mut lsp: *mut Float, mut order: ::core::ffi::c_int) {
    let mut k: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut mintmp: Float = 0.;
    let mut maxtmp: Float = 0.;
    let mut a0: Float = 0.;
    loop {
        k = 0 as ::core::ffi::c_int;
        i = 0 as ::core::ffi::c_int;
        while i < order - 1 as ::core::ffi::c_int {
            if *lsp.offset(i as isize) > *lsp.offset((i + 1 as ::core::ffi::c_int) as isize) {
                a0 = *lsp.offset((i + 1 as ::core::ffi::c_int) as isize);
                *lsp.offset((i + 1 as ::core::ffi::c_int) as isize) = *lsp.offset(i as isize);
                *lsp.offset(i as isize) = a0;
                k = 1 as ::core::ffi::c_int;
            }
            i += 1;
        }
        if !(k > 0 as ::core::ffi::c_int) {
            break;
        }
    }
    maxtmp =
        (LSPMAX - (order - 1 as ::core::ffi::c_int) as ::core::ffi::c_double * DLSPMIN) as Float;
    if *lsp.offset(0 as ::core::ffi::c_int as isize) < LSPMIN {
        *lsp.offset(0 as ::core::ffi::c_int as isize) = LSPMIN as Float;
    } else if *lsp.offset(0 as ::core::ffi::c_int as isize) > maxtmp {
        *lsp.offset(0 as ::core::ffi::c_int as isize) = maxtmp;
    }
    i = 0 as ::core::ffi::c_int;
    while i < order - 1 as ::core::ffi::c_int {
        mintmp = (*lsp.offset(i as isize) as ::core::ffi::c_double + DLSPMIN) as Float;
        maxtmp += DLSPMIN;
        if *lsp.offset((i + 1 as ::core::ffi::c_int) as isize) < mintmp {
            *lsp.offset((i + 1 as ::core::ffi::c_int) as isize) = mintmp;
        } else if *lsp.offset((i + 1 as ::core::ffi::c_int) as isize) > maxtmp {
            *lsp.offset((i + 1 as ::core::ffi::c_int) as isize) = maxtmp;
        }
        i += 1;
    }
}
