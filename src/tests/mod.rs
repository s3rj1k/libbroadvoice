//! The C library's Criterion tests of its internals, ported to Rust: one
//! module per C test file (the C library's tests/test_*.c). The C API is
//! tested by tests/abi_test.c and tests/abi_interpose.c, the Rust API by
//! tests/codec.rs (with test_broadvoice.c's robustness tests) and
//! tests/vectors.rs.

mod bitstream;
mod faults;
mod filters;
mod lspquan;
