//! The parts both codecs share, module by module of the C library's
//! src/floating/common/

pub(crate) mod a2lsp;
pub(crate) mod allpole;
pub(crate) mod allzero;
pub(crate) mod autocor;
pub(crate) mod codec;
pub(crate) mod consts;
pub(crate) mod fine_pitch;
pub(crate) mod gainquan;
pub(crate) mod levdur;
pub(crate) mod lsp2a;
pub(crate) mod ptquan;
pub(crate) mod stblchck;
pub(crate) mod stblzlsp;
#[rustfmt::skip] // the C rows and columns
pub(crate) mod tables;
pub(crate) mod utility;
