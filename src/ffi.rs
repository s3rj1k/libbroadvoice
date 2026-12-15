//! Helpers for the C ABI wrappers (the `extern "C"` functions exported under
//! the C library's names): C pointers and lengths to slices.

use core::ffi::{c_char, c_int};

#[link(name = "c")]
unsafe extern "C" {
    /// libc's printf: the library's warnings go to stdout as in C
    pub(crate) fn printf(format: *const c_char, ...) -> c_int;
    /// libc's allocator: the codec states are allocated and freed as in C,
    /// so C callers and allocation fault injection see the same calls
    pub(crate) fn malloc(size: usize) -> *mut core::ffi::c_void;
    pub(crate) fn free(p: *mut core::ffi::c_void);
}

/// The `len` elements at `p` as a slice; empty if `len <= 0` or `p` is null
/// (a slice may not be made from a null pointer, even an empty one).
///
/// # Safety
///
/// If `len > 0` and `p` is not null, `p` must point to `len` initialized
/// elements, valid and not written through another pointer for `'a`.
pub(crate) unsafe fn slice<'a, T>(p: *const T, len: c_int) -> &'a [T] {
    unsafe {
        if p.is_null() || len <= 0 {
            &[]
        } else {
            core::slice::from_raw_parts(p, len as usize)
        }
    }
}

/// The `len` elements at `p` as a mutable slice; empty if `len <= 0` or `p`
/// is null.
///
/// # Safety
///
/// If `len > 0` and `p` is not null, `p` must point to `len` initialized
/// elements, valid and not accessed through another pointer for `'a`.
pub(crate) unsafe fn slice_mut<'a, T>(p: *mut T, len: c_int) -> &'a mut [T] {
    unsafe {
        if p.is_null() || len <= 0 {
            &mut []
        } else {
            core::slice::from_raw_parts_mut(p, len as usize)
        }
    }
}

/// Whether the `len` elements at `a` and at `b` share memory.
pub(crate) fn overlap<T>(a: *const T, b: *const T, len: c_int) -> bool {
    if len <= 0 {
        return false;
    }
    let bytes = len as usize * core::mem::size_of::<T>();
    let (a, b) = (a as usize, b as usize);
    a < b.wrapping_add(bytes) && b < a.wrapping_add(bytes)
}
