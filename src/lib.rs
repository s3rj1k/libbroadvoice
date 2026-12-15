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
//! (`src/c/`, which adds the panic handler and the allocator) does not carry
//! Rust's standard library.

#![cfg_attr(not(test), no_std)]

extern crate alloc;

pub mod bv16;
pub mod bv32;

/// The C headers, generated from the Rust declarations (for `gen_headers`)
#[doc(hidden)]
pub mod cheader;

mod bitstream;
mod common;
mod ffi;
mod math;
#[cfg(test)]
mod tests;
