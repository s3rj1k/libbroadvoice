pub type __uint8_t = u8;
pub type __uint32_t = u32;
pub type uint8_t = __uint8_t;
pub type uint32_t = __uint32_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct bitstream_state_t {
    pub bitstream: uint32_t,
    pub residue: ::core::ffi::c_int,
    pub pos: ::core::ffi::c_int,
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
#[no_mangle]
pub unsafe extern "C" fn bitstream_put(
    mut s: *mut bitstream_state_t,
    mut c: *mut uint8_t,
    mut value: uint32_t,
    mut bits: ::core::ffi::c_int,
) {
    if bits < 32 as ::core::ffi::c_int {
        value = (value as ::core::ffi::c_uint
            & ((1 as ::core::ffi::c_uint) << bits).wrapping_sub(1 as ::core::ffi::c_uint))
            as uint32_t;
    }
    if bits > 24 as ::core::ffi::c_int {
        bits -= 8 as ::core::ffi::c_int;
        (*s).bitstream = (*s).bitstream << bits | value >> 8 as ::core::ffi::c_int;
        (*s).residue += bits;
        while (*s).residue >= 8 as ::core::ffi::c_int {
            (*s).residue -= 8 as ::core::ffi::c_int;
            let fresh0 = (*s).pos;
            (*s).pos = (*s).pos + 1;
            *c.offset(fresh0 as isize) =
                ((*s).bitstream >> (*s).residue & 0xff as uint32_t) as uint8_t;
        }
        bits = 8 as ::core::ffi::c_int;
        value &= 0xff as uint32_t;
    }
    (*s).bitstream = (*s).bitstream << bits | value;
    (*s).residue += bits;
    while (*s).residue >= 8 as ::core::ffi::c_int {
        (*s).residue -= 8 as ::core::ffi::c_int;
        let fresh1 = (*s).pos;
        (*s).pos = (*s).pos + 1;
        *c.offset(fresh1 as isize) = ((*s).bitstream >> (*s).residue & 0xff as uint32_t) as uint8_t;
    }
}
#[no_mangle]
pub unsafe extern "C" fn bitstream_get(
    mut s: *mut bitstream_state_t,
    mut c: *const uint8_t,
    mut bits: ::core::ffi::c_int,
) -> uint32_t {
    let mut x: uint32_t = 0;
    if bits > 24 as ::core::ffi::c_int {
        while (*s).residue < 24 as ::core::ffi::c_int {
            let fresh2 = (*s).pos;
            (*s).pos = (*s).pos + 1;
            (*s).bitstream =
                (*s).bitstream << 8 as ::core::ffi::c_int | *c.offset(fresh2 as isize) as uint32_t;
            (*s).residue += 8 as ::core::ffi::c_int;
        }
        (*s).residue -= 24 as ::core::ffi::c_int;
        bits -= 24 as ::core::ffi::c_int;
        x = ((*s).bitstream >> (*s).residue & 0xffffff as uint32_t) << bits;
        while (*s).residue < bits {
            let fresh3 = (*s).pos;
            (*s).pos = (*s).pos + 1;
            (*s).bitstream =
                (*s).bitstream << 8 as ::core::ffi::c_int | *c.offset(fresh3 as isize) as uint32_t;
            (*s).residue += 8 as ::core::ffi::c_int;
        }
        (*s).residue -= bits;
        x = (x as ::core::ffi::c_uint
            | ((*s).bitstream >> (*s).residue
                & ((1 as uint32_t) << bits).wrapping_sub(1 as uint32_t))
                as ::core::ffi::c_uint) as uint32_t;
    } else {
        while (*s).residue < bits {
            let fresh4 = (*s).pos;
            (*s).pos = (*s).pos + 1;
            (*s).bitstream =
                (*s).bitstream << 8 as ::core::ffi::c_int | *c.offset(fresh4 as isize) as uint32_t;
            (*s).residue += 8 as ::core::ffi::c_int;
        }
        (*s).residue -= bits;
        x = (*s).bitstream >> (*s).residue & ((1 as uint32_t) << bits).wrapping_sub(1 as uint32_t);
    }
    return x;
}
#[no_mangle]
pub unsafe extern "C" fn bitstream_flush(mut s: *mut bitstream_state_t, mut c: *mut uint8_t) {
    if (*s).residue > 0 as ::core::ffi::c_int {
        let fresh5 = (*s).pos;
        (*s).pos = (*s).pos + 1;
        *c.offset(fresh5 as isize) = ((*s).bitstream << 8 as ::core::ffi::c_int - (*s).residue
            & 0xff as uint32_t) as uint8_t;
        (*s).residue = 0 as ::core::ffi::c_int;
    }
}
#[no_mangle]
pub unsafe extern "C" fn bitstream_init(mut s: *mut bitstream_state_t) -> *mut bitstream_state_t {
    if s.is_null() {
        return ::core::ptr::null_mut::<bitstream_state_t>();
    }
    (*s).bitstream = 0 as uint32_t;
    (*s).residue = 0 as ::core::ffi::c_int;
    (*s).pos = 0 as ::core::ffi::c_int;
    return s;
}
