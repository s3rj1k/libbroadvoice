//! ITU-T G.192 codec bitstreams, and packed ones
//!
//! A G.192 frame is 16-bit native-endian words: a sync word (or the erasure
//! word), the number of bits, then one word per bit (0x7F for 0, 0x81 for
//! 1). A packed stream is the frames' bytes back to back. Ported from the C
//! library's tests/g192_bit_stream.c.

use std::io::{self, Read, Write};

/// The bitstream format
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Format {
    /// The frames' bytes, back to back
    Packed,
    /// ITU-T G.192 frames
    G192,
}

pub const FRAME_ERASURE: i16 = 0x6B20;
const FRAME_SYNC_1: i16 = 0x6B21;
const FRAME_SYNC_15: i16 = 0x6B2F;
pub const HARD_ZERO: i16 = 0x7F;
const HARD_ONE: i16 = 0x81;

fn write_words(words: &[i16], out: &mut impl Write) -> io::Result<()> {
    let bytes: Vec<u8> = words.iter().flat_map(|w| w.to_ne_bytes()).collect();
    out.write_all(&bytes)
}

/// Write a frame of `bits` bits from `data`
pub fn write(data: &[u8], bits: usize, format: Format, out: &mut impl Write) -> io::Result<()> {
    let bytes = bits.div_ceil(8);
    if format == Format::Packed {
        return out.write_all(&data[..bytes]);
    }
    let mut words = Vec::with_capacity(2 + bytes * 8);
    words.push(FRAME_SYNC_1);
    words.push(bits as i16);
    for &byte in &data[..bytes] {
        for bit in (0..8).rev() {
            words.push(if (byte >> bit) & 1 != 0 {
                HARD_ONE
            } else {
                HARD_ZERO
            });
        }
    }
    write_words(&words[..2 + bits], out)
}

/// Write a G.192 erasure frame of `bits` bits
pub fn write_erasure(bits: usize, out: &mut impl Write) -> io::Result<()> {
    let mut words = vec![HARD_ZERO; 2 + bits];
    words[0] = FRAME_ERASURE;
    words[1] = bits as i16;
    write_words(&words, out)
}

/// Read up to `buf.len()` bytes, fewer only at the end of the input
fn read_full(input: &mut impl Read, buf: &mut [u8]) -> io::Result<usize> {
    let mut n = 0;
    while n < buf.len() {
        match input.read(&mut buf[n..]) {
            Ok(0) => break,
            Ok(k) => n += k,
            Err(e) if e.kind() == io::ErrorKind::Interrupted => {}
            Err(e) => return Err(e),
        }
    }
    Ok(n)
}

/// Read up to `n` words
fn read_words(input: &mut impl Read, n: usize) -> io::Result<Vec<i16>> {
    let mut bytes = vec![0; 2 * n];
    let got = read_full(input, &mut bytes)? / 2;
    Ok(bytes[..2 * got]
        .chunks_exact(2)
        .map(|b| i16::from_ne_bytes([b[0], b[1]]))
        .collect())
}

/// What `read` found
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Frame {
    /// The number of bits read (packed: 8 times the bytes read); negative
    /// at the end of a G.192 stream
    pub bits: i32,
    /// The frame is bad: an erasure frame, a bad sync word, length or bit
    /// word, or truncated
    pub error: bool,
}

/// Read a frame of up to `bits` bits into `data`
pub fn read(
    data: &mut [u8],
    bits: usize,
    format: Format,
    input: &mut impl Read,
) -> io::Result<Frame> {
    if format == Format::Packed {
        let n = read_full(input, &mut data[..bits / 8])?;
        return Ok(Frame {
            bits: 8 * n as i32,
            error: false,
        });
    }
    let head = read_words(input, 2)?;
    if head.len() < 2 {
        return Ok(Frame {
            bits: -1,
            error: false,
        });
    }
    if !(FRAME_ERASURE..=FRAME_SYNC_15).contains(&head[0]) {
        return Ok(Frame {
            bits: 0,
            error: true,
        });
    }
    let erased = head[0] == FRAME_ERASURE;
    // The C code took a negative length as a huge one; it is a bad frame
    let len = head[1];
    if len < 0 || len as usize > bits {
        return Ok(Frame {
            bits: 0,
            error: true,
        });
    }
    let words = read_words(input, len as usize)?;
    if words.len() != len as usize {
        return Ok(Frame {
            bits: words.len() as i32,
            error: true,
        });
    }
    let mut error = erased;
    for (byte, chunk) in data.iter_mut().zip(words.chunks_exact(8)) {
        let mut packed = 0u8;
        for (pos, &word) in (0..8).rev().zip(chunk) {
            match word {
                0x0000..=0x007F => {}
                0x0081..=0x00FF => packed |= 1 << pos,
                _ => error = true,
            }
        }
        *byte = packed;
    }
    Ok(Frame {
        bits: words.len() as i32,
        error,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    const BITS: usize = 80;

    fn frame() -> [u8; BITS / 8] {
        [0x00, 0xFF, 0xA5, 0x5A, 0x01, 0x80, 0x12, 0x34, 0xC3, 0x3C]
    }

    // The words of a G.192 stream
    fn words(stream: &[u8]) -> Vec<i16> {
        stream
            .chunks_exact(2)
            .map(|b| i16::from_ne_bytes([b[0], b[1]]))
            .collect()
    }

    fn stream(words: &[i16]) -> Vec<u8> {
        words.iter().flat_map(|w| w.to_ne_bytes()).collect()
    }

    #[test]
    fn g192_round_trip() {
        let mut out = Vec::new();
        write(&frame(), BITS, Format::G192, &mut out).unwrap();
        let w = words(&out);
        assert_eq!(w.len(), 2 + BITS);
        assert_eq!((w[0], w[1]), (FRAME_SYNC_1, BITS as i16));
        // 0x00, then 0xFF: MSB first
        assert!(w[2..10].iter().all(|&b| b == HARD_ZERO));
        assert!(w[10..18].iter().all(|&b| b == HARD_ONE));

        let mut data = [0; BITS / 8];
        let got = read(&mut data, BITS, Format::G192, &mut Cursor::new(out)).unwrap();
        assert_eq!(
            got,
            Frame {
                bits: BITS as i32,
                error: false
            }
        );
        assert_eq!(data, frame());
    }

    #[test]
    fn packed_round_trip() {
        let mut out = Vec::new();
        write(&frame(), BITS, Format::Packed, &mut out).unwrap();
        assert_eq!(out, frame());
        let mut data = [0; BITS / 8];
        let got = read(&mut data, BITS, Format::Packed, &mut Cursor::new(out)).unwrap();
        assert_eq!(
            got,
            Frame {
                bits: BITS as i32,
                error: false
            }
        );
        assert_eq!(data, frame());
    }

    #[test]
    fn erased_frame_sets_error_flag() {
        let mut out = Vec::new();
        write_erasure(BITS, &mut out).unwrap();
        let mut data = [0xEE; BITS / 8];
        let got = read(&mut data, BITS, Format::G192, &mut Cursor::new(out)).unwrap();
        assert_eq!(
            got,
            Frame {
                bits: BITS as i32,
                error: true
            }
        );
        assert_eq!(data, [0; BITS / 8]);
    }

    #[test]
    fn bad_sync_word_sets_error_flag() {
        let mut out = Vec::new();
        write(&frame(), BITS, Format::G192, &mut out).unwrap();
        let mut w = words(&out);
        w[0] = 0x1234;
        let mut data = [0; BITS / 8];
        let got = read(&mut data, BITS, Format::G192, &mut Cursor::new(stream(&w))).unwrap();
        assert_eq!(
            got,
            Frame {
                bits: 0,
                error: true
            }
        );
    }

    #[test]
    fn bad_length_and_bit_words_set_error_flag() {
        let mut data = [0; BITS / 8];
        for len in [-1, BITS as i16 + 1] {
            let w = [FRAME_SYNC_1, len];
            let got = read(&mut data, BITS, Format::G192, &mut Cursor::new(stream(&w))).unwrap();
            assert_eq!(
                got,
                Frame {
                    bits: 0,
                    error: true
                },
                "length {len}"
            );
        }
        let mut w = vec![FRAME_SYNC_1, 8];
        w.extend([
            HARD_ZERO, 0x80, HARD_ZERO, HARD_ZERO, HARD_ZERO, HARD_ZERO, HARD_ZERO, HARD_ONE,
        ]);
        let got = read(&mut data, BITS, Format::G192, &mut Cursor::new(stream(&w))).unwrap();
        assert_eq!(
            got,
            Frame {
                bits: 8,
                error: true
            }
        );
        assert_eq!(data[0], 0x01);
    }

    #[test]
    fn truncated_and_empty_streams() {
        let mut data = [0; BITS / 8];
        let got = read(&mut data, BITS, Format::G192, &mut Cursor::new(Vec::new())).unwrap();
        assert_eq!(
            got,
            Frame {
                bits: -1,
                error: false
            }
        );
        let w = [FRAME_SYNC_1, BITS as i16, HARD_ONE, HARD_ONE];
        let got = read(&mut data, BITS, Format::G192, &mut Cursor::new(stream(&w))).unwrap();
        assert_eq!(
            got,
            Frame {
                bits: 2,
                error: true
            }
        );
        let got = read(
            &mut data,
            BITS,
            Format::Packed,
            &mut Cursor::new(vec![1, 2, 3]),
        )
        .unwrap();
        assert_eq!(
            got,
            Frame {
                bits: 24,
                error: false
            }
        );
    }
}
