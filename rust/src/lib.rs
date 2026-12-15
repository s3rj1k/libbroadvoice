//! broadvoice - a library for the BroadVoice 16 and 32 codecs
//!
//! The C library, transpiled to Rust by c2rust (tools/transpile.sh): one
//! module per C file, with the C library's exported names and signatures
//! (#[no_mangle] extern "C"), so it builds into a libbroadvoice with the
//! same C ABI. The modules are still the unsafe, mechanical translation; they
//! are rewritten into idiomatic Rust one by one, tested against the
//! original C test suite (see README.md).
#![allow(dead_code)]
#![allow(non_camel_case_types)]
#![allow(non_snake_case)]
#![allow(non_upper_case_globals)]
#![allow(unused_assignments)]
#![allow(unused_mut)]

mod ffi;

pub mod bitpack16;
pub mod bitpack32;
pub mod bitstream;
pub mod floating {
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
        pub mod bv32tables;
    } // mod bv32
    pub mod common {
        pub mod a2lsp;
        pub mod allpole;
        pub mod allzero;
        pub mod autocor;
        pub mod bvcommon;
        pub mod cmtables;
        pub mod levdur;
        pub mod lsp2a;
        pub mod stblchck;
        pub mod stblzlsp;
        pub mod typedef;
        pub mod utility;
    } // mod common
} // mod floating
