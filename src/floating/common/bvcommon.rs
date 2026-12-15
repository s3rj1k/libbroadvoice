//! Ported from the C library's src/floating/common/bvcommon.h: constants shared
//! by BV16 and BV32.

use super::typedef::Float;

/// LPC order
pub const LPCO: usize = 8;
/// LPC to LSP conversion grid points
pub const NGRD: usize = 60;
/// Minimum LSP frequency, 6/12 Hz for BV16/BV32
pub const LSPMIN: Float = 0.00150;
/// Maximum LSP frequency, 3991/7982 Hz for BV16/BV32
pub const LSPMAX: Float = 0.99775;
/// Minimum LSP spacing, 50/100 Hz for BV16/BV32
pub const DLSPMIN: Float = 0.01250;
/// Dimension of stability enforcement
pub const STBLDIM: usize = 3;
