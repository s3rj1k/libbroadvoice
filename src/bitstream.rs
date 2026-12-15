//! Ported from the C library's src/bitstream.c: packing fields of up to 32 bits
//! into bytes, most significant bit first.

/// The state of a bit stream being written or read (the C library's
/// bitstream_state_t)
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BitstreamState {
    /// The bit stream
    pub bitstream: u32,
    /// The residual bits in bitstream
    pub residue: u32,
    /// The number of bytes written to or read from the buffer so far
    pub pos: usize,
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
    pub fn put(&mut self, c: &mut [u8], mut value: u32, mut bits: u32) {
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
            c[self.pos] = ((self.bitstream >> self.residue) & 0xFF) as u8;
            self.pos += 1;
        }
    }

    /// Read a field of `bits` bits (1 to 32) from `c`
    pub fn get(&mut self, c: &[u8], mut bits: u32) -> u32 {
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

    fn read_bytes(&mut self, c: &[u8], bits: u32) {
        while self.residue < bits {
            self.bitstream = (self.bitstream << 8) | u32::from(c[self.pos]);
            self.pos += 1;
            self.residue += 8;
        }
    }

    /// Write the bits still held, padded with zeros to a byte
    pub fn flush(&mut self, c: &mut [u8]) {
        if self.residue > 0 {
            c[self.pos] = ((self.bitstream << (8 - self.residue)) & 0xFF) as u8;
            self.pos += 1;
            self.residue = 0;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FIELDS: [(u32, u32); 7] = [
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
        assert_eq!(w.pos, 83_usize.div_ceil(8));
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

    // From the C library's tests/test_bitstream.c

    fn mask(bits: u32) -> u32 {
        if bits >= 32 {
            u32::MAX
        } else {
            (1 << bits) - 1
        }
    }

    #[test]
    fn put_is_msb_first() {
        let mut buf = [0u8; 4];
        let mut s = BitstreamState::new();
        s.put(&mut buf, 0x5, 3); // 101
        s.put(&mut buf, 0x1F, 5); // 11111
        s.put(&mut buf, 0x3C, 8); // 00111100
        assert_eq!(s.pos, 2);
        assert_eq!(buf[..2], [0xBF, 0x3C]);
    }

    #[test]
    fn put_masks_excess_value_bits() {
        let mut buf = [0u8; 1];
        let mut s = BitstreamState::new();
        s.put(&mut buf, 0xFFFF_FFF0, 4); // only the low 4 bits (0000) count
        s.put(&mut buf, 0xF, 4);
        assert_eq!(s.pos, 1);
        assert_eq!(buf[0], 0x0F);
    }

    #[test]
    fn flush_pads_partial_byte() {
        let mut buf = [0u8; 2];
        let mut s = BitstreamState::new();
        s.put(&mut buf, 0x5, 3);
        assert_eq!(s.pos, 0);
        s.flush(&mut buf);
        assert_eq!((s.pos, buf[0], s.residue), (1, 0xA0, 0));
        // Flushing an empty stream writes nothing
        s.flush(&mut buf);
        assert_eq!(s.pos, 1);
    }

    /// Write the fields, read them back
    fn round_trip_fields(fields: &[(u32, u32)]) {
        let mut buf = vec![0u8; fields.len() * 4 + 4];
        let mut s = BitstreamState::new();
        for &(value, bits) in fields {
            s.put(&mut buf, value, bits);
        }
        s.flush(&mut buf);
        let written = s.pos;
        let mut s = BitstreamState::new();
        for (i, &(value, bits)) in fields.iter().enumerate() {
            assert_eq!(
                s.get(&buf, bits),
                value & mask(bits),
                "field {i}: {bits}-bit value"
            );
        }
        assert_eq!(
            s.pos, written,
            "reader and writer disagree on stream length"
        );
    }

    #[test]
    fn wide_fields_round_trip() {
        // Includes a 31-bit field: building its mask must not shift into the
        // sign bit; each field after a 3-bit one, to misalign it
        let wide = [
            (0x1234_5678, 32),
            (0xFFFF_FFFF, 32),
            (0x0000_0001, 25),
            (0x8000_0000, 32),
            (0x01AB_CDEF, 25),
            (0x7FFF_FFFF, 31),
        ];
        let fields: Vec<(u32, u32)> = wide.iter().flat_map(|&f| [(0x2, 3), f]).collect();
        round_trip_fields(&fields);
    }

    #[test]
    fn random_fields_round_trip() {
        let mut seed: u32 = 1;
        let mut next = || {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            seed
        };
        let fields: Vec<(u32, u32)> = (0..2000)
            .map(|_| {
                let bits = 1 + (next() >> 27); // 1..32 bits
                (next(), bits)
            })
            .collect();
        round_trip_fields(&fields);
    }
}
