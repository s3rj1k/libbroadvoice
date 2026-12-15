//! Ported from the C library's tests/test_bitstream.c: the bit packer
//! behind both codecs' bitstreams.

use crate::bitstream::{BitstreamState, c_bitstream_init};

fn mask(bits: i32) -> u32 {
    if bits >= 32 {
        u32::MAX
    } else {
        (1 << bits) - 1
    }
}

#[test]
fn init_null_returns_null() {
    assert!(unsafe { c_bitstream_init(core::ptr::null_mut()) }.is_null());
}

#[test]
fn init_resets_state() {
    let mut s = BitstreamState {
        bitstream: 0xDEAD_BEEF,
        residue: 5,
        pos: 7,
    };
    let p: *mut BitstreamState = &mut s;
    assert_eq!(unsafe { c_bitstream_init(p) }, p);
    assert_eq!((s.bitstream, s.residue, s.pos), (0, 0, 0));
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
fn round_trip(fields: &[(u32, i32)]) {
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
    let fields: Vec<(u32, i32)> = wide.iter().flat_map(|&f| [(0x2, 3), f]).collect();
    round_trip(&fields);
}

#[test]
fn random_fields_round_trip() {
    let mut seed: u32 = 1;
    let mut next = || {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        seed
    };
    let fields: Vec<(u32, i32)> = (0..2000)
        .map(|_| {
            let bits = 1 + (next() >> 27) as i32; // 1..32 bits
            (next(), bits)
        })
        .collect();
    round_trip(&fields);
}
