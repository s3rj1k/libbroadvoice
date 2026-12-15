//! The broadvoice crate as the C library, without Rust's standard library.
//!
//! The C API is the crate's `#[no_mangle]` functions and tables, exported
//! from here; this crate adds what a `no_std` library needs to link (not in
//! test builds, which have the standard library's).
#![cfg_attr(not(test), no_std)]

// Linked for its exports
extern crate broadvoice;

#[cfg(not(test))]
mod rt {
    use core::alloc::{GlobalAlloc, Layout};
    use core::ffi::c_void;
    use core::panic::PanicInfo;

    #[link(name = "c")]
    unsafe extern "C" {
        fn abort() -> !;
        fn malloc(size: usize) -> *mut c_void;
        fn free(p: *mut c_void);
        fn posix_memalign(p: *mut *mut c_void, align: usize, size: usize) -> i32;
    }

    /// A panic is a broken invariant (an index outside a table, ...): abort,
    /// as the `panic = "abort"` profile did
    #[panic_handler]
    fn panic(_: &PanicInfo) -> ! {
        // Safety: abort() has no preconditions
        unsafe { abort() }
    }

    /// The allocator of the Rust API's codec states, on libc's
    struct Malloc;

    /// What malloc's result is aligned to (16 bytes on 64-bit targets, 8 on
    /// 32-bit ones)
    const MALLOC_ALIGN: usize = 2 * size_of::<usize>();

    // Safety: the memory comes from malloc or posix_memalign, aligned for
    // the layout, and goes back to free.
    unsafe impl GlobalAlloc for Malloc {
        unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
            unsafe {
                if layout.align() <= MALLOC_ALIGN {
                    malloc(layout.size()).cast()
                } else {
                    let mut p = core::ptr::null_mut();
                    if posix_memalign(&mut p, layout.align(), layout.size()) != 0 {
                        return core::ptr::null_mut();
                    }
                    p.cast()
                }
            }
        }

        unsafe fn dealloc(&self, p: *mut u8, _layout: Layout) {
            unsafe {
                free(p.cast());
            }
        }
    }

    #[global_allocator]
    static ALLOCATOR: Malloc = Malloc;

    // The unwinding personality routine. The precompiled `core` has unwind
    // tables that name it, so programs linking the library need it defined;
    // nothing unwinds (a panic aborts), so it is never called. It is
    // defined in assembly, hidden: a Rust #[no_mangle] function would be
    // exported, and the exports must be the C library's.
    macro_rules! personality {
        ($ret:literal) => {
            core::arch::global_asm!(
                ".text",
                ".globl rust_eh_personality",
                ".hidden rust_eh_personality",
                ".type rust_eh_personality, %function",
                "rust_eh_personality:",
                $ret,
                ".size rust_eh_personality, . - rust_eh_personality",
            );
        };
    }
    #[cfg(any(
        target_arch = "x86_64",
        target_arch = "x86",
        target_arch = "aarch64",
        target_arch = "riscv64"
    ))]
    personality!("ret");
    #[cfg(target_arch = "arm")]
    personality!("bx lr");
    #[cfg(not(any(
        target_arch = "x86_64",
        target_arch = "x86",
        target_arch = "aarch64",
        target_arch = "riscv64",
        target_arch = "arm"
    )))]
    compile_error!("rust_eh_personality: add the return instruction of this architecture");
}
