//! broadvoice - a library for the BroadVoice 16 and 32 codecs
//!
//! Ported from the C library (transpiled by c2rust 0.22.1, then rewritten
//! into safe Rust; the C sources are in the git history): one module per
//! C file, with safe functions on slices and state types
//! (`Bv16EncodeState::encode`, `apfilter`, ...), and thin `unsafe extern
//! "C"` wrappers exported under the C library's names and signatures, so the
//! crate builds into a libbroadvoice with the C library's ABI, tested with
//! its C test suite (see README.md). The tables keep the C files' rows and
//! values: read-only data.
//!
//! The Rust API is [`bv16`] and [`bv32`]: an `Encoder` and a `Decoder` for
//! each codec. The rest of the crate is internal.
//!
//! The crate is `no_std` (it needs `alloc`, and libm), so the C library
//! (`capi/`, which adds the panic handler and the allocator) does not carry
//! Rust's standard library.

#![cfg_attr(not(test), no_std)]

extern crate alloc;

pub mod bv16;
pub mod bv32;

/// The C headers, generated from the Rust declarations (for `gen_headers`)
#[doc(hidden)]
pub mod cheader;

mod bitpack16;
mod bitpack32;
mod bitstream;
mod ffi;
mod math;
#[cfg(test)]
mod tests;
mod floating {
    pub mod bv16 {
        pub mod bv16cnst;
        pub mod bv16coarse_pitch;
        pub mod bv16decoder;
        pub mod bv16encoder;
        pub mod bv16excdec;
        pub mod bv16excquan;
        pub mod bv16fine_pitch;
        pub mod bv16gaindec;
        pub mod bv16gainquan;
        pub mod bv16levelest;
        pub mod bv16lspdec;
        pub mod bv16lspquan;
        pub mod bv16plc;
        pub mod bv16postfilter;
        pub mod bv16ptdec;
        pub mod bv16ptquan;
        #[rustfmt::skip] // the C rows and columns
        #[allow(non_upper_case_globals)] // the C names
        pub mod bv16tables;
    } // mod bv16
    pub mod bv32 {
        pub mod bv32cnst;
        pub mod bv32coarse_pitch;
        pub mod bv32decoder;
        pub mod bv32encoder;
        pub mod bv32excdec;
        pub mod bv32excquan;
        pub mod bv32fine_pitch;
        pub mod bv32gaindec;
        pub mod bv32gainquan;
        pub mod bv32levelest;
        pub mod bv32lspdec;
        pub mod bv32lspquan;
        pub mod bv32plc;
        pub mod bv32ptdec;
        pub mod bv32ptquan;
        #[rustfmt::skip] // the C rows and columns
        #[allow(non_upper_case_globals)] // the C names
        pub mod bv32tables;
    } // mod bv32
    pub mod common {
        pub mod a2lsp;
        pub mod allpole;
        pub mod allzero;
        pub mod autocor;
        pub mod bvcommon;
        #[rustfmt::skip] // the C rows and columns
        #[allow(non_upper_case_globals)] // the C names
        pub mod cmtables;
        pub mod levdur;
        pub mod lsp2a;
        pub mod stblchck;
        pub mod stblzlsp;
        pub mod typedef;
        pub mod utility;
    } // mod common
} // mod floating
