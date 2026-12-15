//! Ported from the C library's src/bitpack32.c: packing a BV32 frame's
//! parameters into bytes.

use crate::bitstream::BitstreamState;
use crate::ffi::{slice, slice_mut};
use core::ffi::c_int;

/// The parameters of a frame (the C library's `struct BV32_Bit_Stream`,
/// with its layout)
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Bv32BitStream {
    /// LSP codebook indices
    pub lspidx: [i16; 3],
    /// Pitch period index
    pub ppidx: i16,
    /// Pitch tap index
    pub bqidx: i16,
    /// Gain indices, one per subframe
    pub gidx: [i16; 2],
    /// Excitation vector indices
    pub qvidx: [i16; 20],
}

/// The size of a packed frame in bytes
pub const FRAME_BYTES: usize = 20;

/// The bits of each field of a frame
const LSP_BITS: [c_int; 3] = [7, 5, 5];
const PP_BITS: c_int = 8;
const BQ_BITS: c_int = 5;
const G_BITS: [c_int; 2] = [5, 5];
const QV_BITS: c_int = 6;

/// Pack the parameters `bs` into `packed` (FRAME_BYTES), most
/// significant bit first; return the number of bytes written
pub fn bitpack(packed: &mut [u8], bs: &Bv32BitStream) -> usize {
    let mut s = BitstreamState::new();
    for (&v, bits) in bs.lspidx.iter().zip(LSP_BITS) {
        s.put(packed, v as u32, bits);
    }
    s.put(packed, bs.ppidx as u32, PP_BITS);
    s.put(packed, bs.bqidx as u32, BQ_BITS);
    for (&g, bits) in bs.gidx.iter().zip(G_BITS) {
        s.put(packed, g as u32, bits);
    }
    for &v in &bs.qvidx {
        s.put(packed, v as u32, QV_BITS);
    }
    s.flush(packed);
    s.pos as usize
}

/// Unpack the parameters of the frame `packed` (FRAME_BYTES)
pub fn bitunpack(packed: &[u8]) -> Bv32BitStream {
    let mut s = BitstreamState::new();
    let mut bs = Bv32BitStream::default();
    for (v, bits) in bs.lspidx.iter_mut().zip(LSP_BITS) {
        *v = s.get(packed, bits) as i16;
    }
    bs.ppidx = s.get(packed, PP_BITS) as i16;
    bs.bqidx = s.get(packed, BQ_BITS) as i16;
    for (g, bits) in bs.gidx.iter_mut().zip(G_BITS) {
        *g = s.get(packed, bits) as i16;
    }
    for v in &mut bs.qvidx {
        *v = s.get(packed, QV_BITS) as i16;
    }
    bs
}

// ---- C ABI -----------------------------------------------------------------

/// The C library's `bv32_bitpack`.
///
/// # Safety
///
/// `packed` must be valid for FRAME_BYTES bytes, `bs` point to a valid
/// struct.
#[unsafe(export_name = "bv32_bitpack")]
pub unsafe extern "C" fn c_bitpack(packed: *mut u8, bs: *mut Bv32BitStream) -> c_int {
    unsafe { bitpack(slice_mut(packed, FRAME_BYTES as c_int), &*bs) as c_int }
}

/// The C library's `bv32_bitunpack`.
///
/// # Safety
///
/// `packed` must be valid for FRAME_BYTES bytes, `bs` point to a
/// writable struct.
#[unsafe(export_name = "bv32_bitunpack")]
pub unsafe extern "C" fn c_bitunpack(packed: *const u8, bs: *mut Bv32BitStream) {
    unsafe {
        *bs = bitunpack(slice(packed, FRAME_BYTES as c_int));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip_fills_the_frame() {
        let mut bs = Bv32BitStream::default();
        // The largest value of each field
        for (v, bits) in bs.lspidx.iter_mut().zip(LSP_BITS) {
            *v = (1 << bits) - 1;
        }
        bs.ppidx = (1 << PP_BITS) - 1;
        bs.bqidx = 3;
        for (i, v) in bs.qvidx.iter_mut().enumerate() {
            *v = (i as i16 * 7) & ((1 << QV_BITS) - 1);
        }
        let mut packed = [0u8; FRAME_BYTES];
        assert_eq!(bitpack(&mut packed, &bs), FRAME_BYTES);
        assert_eq!(bitunpack(&packed), bs);
        assert_eq!(
            packed[0] >> 1,
            0x7F,
            "the first LSP index is the top 7 bits"
        );
    }
}
