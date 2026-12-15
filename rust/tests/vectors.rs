//! Conformance with the Broadcom reference vectors, through the Rust API:
//! the encoder's bitstream and the decoder's output (with and without frame
//! erasures) must be byte-identical to the reference files. The vectors are
//! read from `BROADVOICE_TEST_DATA_DIR` (or `TEST_DATA_DIR`), the
//! `floating` directory of the Broadcom test data (`make fetch-test-data`);
//! without them the tests pass with a note.

use std::path::PathBuf;

/// G.192 frame header words and soft bit values
const G192_ERASURE: u16 = 0x6B20;
const G192_SYNC: u16 = 0x6B21;
const G192_ONE: u16 = 0x81;
const G192_ZERO: u16 = 0x7F;

fn data_dir() -> Option<PathBuf> {
    let dir = ["BROADVOICE_TEST_DATA_DIR", "TEST_DATA_DIR"]
        .iter()
        .find_map(|v| std::env::var_os(v).filter(|d| !d.is_empty()))
        .map(PathBuf::from)?;
    if dir.join("bv16/tv.raw").exists() {
        Some(dir)
    } else {
        None
    }
}

fn read(dir: &std::path::Path, name: &str) -> Vec<u8> {
    std::fs::read(dir.join(name)).unwrap_or_else(|e| panic!("{name}: {e}"))
}

fn samples(bytes: &[u8]) -> Vec<i16> {
    bytes
        .chunks_exact(2)
        .map(|b| i16::from_le_bytes([b[0], b[1]]))
        .collect()
}

fn sample_bytes(samples: &[i16]) -> Vec<u8> {
    samples.iter().flat_map(|s| s.to_le_bytes()).collect()
}

/// A frame as G.192: sync, bit count, then a word per bit, MSB first
fn g192_write(out: &mut Vec<u8>, frame: &[u8]) {
    let mut words = vec![G192_SYNC, (8 * frame.len()) as u16];
    for &byte in frame {
        for bit in (0..8).rev() {
            words.push(if byte >> bit & 1 != 0 {
                G192_ONE
            } else {
                G192_ZERO
            });
        }
    }
    out.extend(words.iter().flat_map(|w| w.to_le_bytes()));
}

/// The frames of a G.192 file: the packed bits, or None for an erasure
fn g192_frames(bytes: &[u8], frame_bytes: usize) -> Vec<Option<Vec<u8>>> {
    let words: Vec<u16> = bytes
        .chunks_exact(2)
        .map(|b| u16::from_le_bytes([b[0], b[1]]))
        .collect();
    words
        .chunks_exact(2 + 8 * frame_bytes)
        .map(|f| {
            assert!(
                f[0] == G192_SYNC || f[0] == G192_ERASURE,
                "bad G.192 sync word {:#x}",
                f[0]
            );
            assert_eq!(usize::from(f[1]), 8 * frame_bytes, "bad G.192 frame length");
            let packed = f[2..].chunks_exact(8).map(|bits| {
                bits.iter().fold(0u8, |byte, &b| {
                    byte << 1 | u8::from((0x81..=0xFF).contains(&b))
                })
            });
            (f[0] == G192_SYNC).then(|| packed.collect())
        })
        .collect()
}

/// Compare with a reference file, reporting the first difference
fn assert_same(name: &str, actual: &[u8], expected: &[u8]) {
    if let Some(i) = actual.iter().zip(expected).position(|(a, e)| a != e) {
        panic!("{name}: first difference at byte {i}");
    }
    assert_eq!(actual.len(), expected.len(), "{name}: length");
}

macro_rules! codec_tests {
    ($codec:ident, $dir:literal) => {
        mod $codec {
            use super::*;
            use broadvoice::$codec::{Decoder, Encoder, FRAME_BYTES, FRAME_LEN};

            #[test]
            fn encode() {
                let Some(dir) = data_dir() else {
                    eprintln!("note: reference vectors not found, not tested");
                    return;
                };
                let input = samples(&read(&dir, concat!($dir, "/tv.raw")));
                let mut encoder = Encoder::new();
                let mut out = Vec::new();
                for chunk in input.chunks(FRAME_LEN) {
                    // The last frame, if partial, padded with silence
                    let mut frame = [0; FRAME_LEN];
                    frame[..chunk.len()].copy_from_slice(chunk);
                    g192_write(&mut out, &encoder.encode_frame(&frame));
                }
                let reference = concat!($dir, "/tv.", stringify!($codec), ".ref");
                assert_same(reference, &out, &read(&dir, reference));
            }

            fn decode(input: &str, reference: &str) {
                let Some(dir) = data_dir() else {
                    eprintln!("note: reference vectors not found, not tested");
                    return;
                };
                let mut decoder = Decoder::new();
                let mut out = Vec::new();
                for frame in g192_frames(&read(&dir, input), FRAME_BYTES) {
                    let samples = match frame {
                        Some(packet) => decoder.decode_frame(&packet.try_into().unwrap()),
                        None => decoder.conceal_frame(),
                    };
                    out.extend(sample_bytes(&samples));
                }
                assert_same(reference, &out, &read(&dir, reference));
            }

            #[test]
            fn decode_clean() {
                decode(
                    concat!($dir, "/tv.", stringify!($codec), ".ref"),
                    concat!($dir, "/tv.", stringify!($codec), ".ref.raw"),
                );
            }

            #[test]
            fn decode_with_erasures() {
                decode(
                    concat!($dir, "/tv.bfe10.", stringify!($codec)),
                    concat!($dir, "/tv.", stringify!($codec), ".bfe10.ref.raw"),
                );
            }
        }
    };
}

codec_tests!(bv16, "bv16");
codec_tests!(bv32, "bv32");
