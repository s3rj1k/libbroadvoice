//! Ported from the C library's src/bitstream.c: packing fields of up to 32 bits
//! into bytes, most significant bit first.

use crate::ffi::{slice, slice_mut};
use core::ffi::c_int;

/// The state of a bit stream being written or read (the C library's
/// bitstream_state_t, with its layout)
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BitstreamState {
    /// The bit stream
    pub bitstream: u32,
    /// The residual bits in bitstream
    pub residue: c_int,
    /// The number of bytes written to or read from the buffer so far
    pub pos: c_int,
}

impl BitstreamState {
    /// A state at the start of a buffer
    pub const fn new() -> Self {
        BitstreamState {
            bitstream: 0,
            residue: 0,
            pos: 0,
        }
    }

    /// Write the low `bits` bits (1 to 32) of `value` to `c`
    pub fn put(&mut self, c: &mut [u8], mut value: u32, mut bits: c_int) {
        if bits < 32 {
            value &= (1u32 << bits) - 1;
        }
        if bits > 24 {
            // Too many bits for one go: split up the operation
            bits -= 8;
            self.bitstream = (self.bitstream << bits) | (value >> 8);
            self.residue += bits;
            self.write_bytes(c);
            bits = 8;
            value &= 0xFF;
        }
        self.bitstream = (self.bitstream << bits) | value;
        self.residue += bits;
        self.write_bytes(c);
    }

    fn write_bytes(&mut self, c: &mut [u8]) {
        while self.residue >= 8 {
            self.residue -= 8;
            c[self.pos as usize] = ((self.bitstream >> self.residue) & 0xFF) as u8;
            self.pos += 1;
        }
    }

    /// Read a field of `bits` bits (1 to 32) from `c`
    pub fn get(&mut self, c: &[u8], mut bits: c_int) -> u32 {
        if bits > 24 {
            // Too many bits for one go: split up the operation
            self.read_bytes(c, 24);
            self.residue -= 24;
            bits -= 24;
            let mut x = ((self.bitstream >> self.residue) & 0xFF_FFFF) << bits;
            self.read_bytes(c, bits);
            self.residue -= bits;
            x |= (self.bitstream >> self.residue) & ((1u32 << bits) - 1);
            x
        } else {
            self.read_bytes(c, bits);
            self.residue -= bits;
            (self.bitstream >> self.residue) & ((1u32 << bits) - 1)
        }
    }

    fn read_bytes(&mut self, c: &[u8], bits: c_int) {
        while self.residue < bits {
            self.bitstream = (self.bitstream << 8) | u32::from(c[self.pos as usize]);
            self.pos += 1;
            self.residue += 8;
        }
    }

    /// Write the bits still held, padded with zeros to a byte
    pub fn flush(&mut self, c: &mut [u8]) {
        if self.residue > 0 {
            c[self.pos as usize] = ((self.bitstream << (8 - self.residue)) & 0xFF) as u8;
            self.pos += 1;
            self.residue = 0;
        }
    }
}

// ---- C ABI -----------------------------------------------------------------

/// The C API has no buffer length: the bytes up to the last one a call
/// touches, which `s` and `bits` determine
fn put_len(s: &BitstreamState, bits: c_int) -> c_int {
    s.pos + (s.residue + bits) / 8
}

fn get_len(s: &BitstreamState, bits: c_int) -> c_int {
    s.pos + (bits - s.residue + 7).max(0) / 8
}

/// The C library's `bitstream_put`.
///
/// # Safety
///
/// `s` must point to a valid state, and `c` to the buffer, with room
/// for the field at `s.pos`.
#[unsafe(export_name = "bitstream_put")]
pub unsafe extern "C" fn c_bitstream_put(
    s: *mut BitstreamState,
    c: *mut u8,
    value: u32,
    bits: c_int,
) {
    unsafe {
        let s = &mut *s;
        s.put(slice_mut(c, put_len(s, bits)), value, bits);
    }
}

/// The C library's `bitstream_get`.
///
/// # Safety
///
/// `s` must point to a valid state, and `c` to the buffer, holding
/// the field at `s.pos`.
#[unsafe(export_name = "bitstream_get")]
pub unsafe extern "C" fn c_bitstream_get(s: *mut BitstreamState, c: *const u8, bits: c_int) -> u32 {
    unsafe {
        let s = &mut *s;
        s.get(slice(c, get_len(s, bits)), bits)
    }
}

/// The C library's `bitstream_flush`.
///
/// # Safety
///
/// `s` must point to a valid state, and `c` to the buffer, with room
/// for a byte at `s.pos`.
#[unsafe(export_name = "bitstream_flush")]
pub unsafe extern "C" fn c_bitstream_flush(s: *mut BitstreamState, c: *mut u8) {
    unsafe {
        let s = &mut *s;
        s.flush(slice_mut(c, s.pos + c_int::from(s.residue > 0)));
    }
}

/// The C library's `bitstream_init`.
///
/// # Safety
///
/// `s` must be null or point to writable memory for a state.
#[unsafe(export_name = "bitstream_init")]
pub unsafe extern "C" fn c_bitstream_init(s: *mut BitstreamState) -> *mut BitstreamState {
    unsafe {
        if let Some(state) = s.as_mut() {
            *state = BitstreamState::new();
        }
        s
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FIELDS: [(u32, c_int); 7] = [
        (0x1, 1),
        (0x5A, 7),
        (0xFFFF_FFFF, 32),
        (0x3, 2),
        (0x00AB_CDEF, 25),
        (0x1234, 13),
        (0x7, 3),
    ];

    #[test]
    fn round_trip() {
        let mut buf = [0u8; 16];
        let mut w = BitstreamState::new();
        for (value, bits) in FIELDS {
            w.put(&mut buf, value, bits);
        }
        w.flush(&mut buf);
        assert_eq!(w.pos, (83 + 7) / 8);
        let mut r = BitstreamState::new();
        for (value, bits) in FIELDS {
            let mask = if bits == 32 {
                u32::MAX
            } else {
                (1 << bits) - 1
            };
            assert_eq!(r.get(&buf, bits), value & mask, "{bits} bits");
        }
    }

    #[test]
    fn msb_first() {
        let mut buf = [0u8; 2];
        let mut w = BitstreamState::new();
        w.put(&mut buf, 0b101, 3);
        w.put(&mut buf, 0xFF, 8);
        w.flush(&mut buf);
        assert_eq!(buf, [0b1011_1111, 0b1110_0000]);
    }
}
