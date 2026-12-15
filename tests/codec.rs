//! The codecs' behaviour through the Rust API: speech-like input comes back
//! close to itself, the stream and frame calls agree, reset starts over,
//! and concealment fades out over a long loss; and the robustness tests of
//! the C library's tests/test_broadvoice.c: signals at the codecs' limits,
//! pitch outside their range, random bitstreams.

use std::f64::consts::PI;

/// A test signal: two tones with a slow amplitude change, like voiced speech
fn signal(rate: f64, len: usize) -> Vec<i16> {
    (0..len)
        .map(|n| {
            let t = n as f64 / rate;
            let env = 0.6 + 0.4 * (2.0 * PI * 3.0 * t).sin();
            let x = (2.0 * PI * 200.0 * t).sin() + 0.5 * (2.0 * PI * 650.0 * t).sin();
            (6000.0 * env * x) as i16
        })
        .collect()
}

/// The C test's signals that drive the codecs to their limits
#[derive(Clone, Copy, Debug)]
enum Extreme {
    /// Full scale square wave
    Square,
    /// Full scale white noise
    Noise,
    /// Isolated full scale clicks in silence
    Impulses,
    /// Alternating silence and full scale noise
    Bursts,
    /// Slow fade in from silence to full scale
    Ramp,
}

const EXTREMES: [Extreme; 5] = [
    Extreme::Square,
    Extreme::Noise,
    Extreme::Impulses,
    Extreme::Bursts,
    Extreme::Ramp,
];

fn extreme_signal(kind: Extreme, len: usize, frame_len: usize) -> Vec<i16> {
    let mut seed: u32 = 987654321;
    (0..len)
        .map(|i| {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            match kind {
                Extreme::Square => {
                    if (i / 20) & 1 != 0 {
                        32767
                    } else {
                        -32768
                    }
                }
                Extreme::Noise => (seed >> 16) as i16,
                Extreme::Impulses => {
                    if i % (7 * frame_len) == 3 {
                        32767
                    } else {
                        0
                    }
                }
                Extreme::Bursts => {
                    if (i / (15 * frame_len)) & 1 != 0 {
                        (seed >> 16) as i16
                    } else {
                        0
                    }
                }
                Extreme::Ramp => {
                    (i as f64 / len as f64 * 32767.0 * (2.0 * PI * i as f64 / 37.0).sin()) as i16
                }
            }
        })
        .collect()
}

/// A voiced, speech-like signal: a glottal pulse train with a sweeping
/// pitch, shaped by a single formant resonance
fn voiced_sweep(len: usize, rate: f64, f0_start: f64, f0_end: f64) -> Vec<i16> {
    let (mut phase, mut y1, mut y2): (f64, f64, f64) = (0.0, 0.0, 0.0);
    (0..len)
        .map(|i| {
            phase += (f0_start + (f0_end - f0_start) * i as f64 / len as f64) / rate;
            let mut y = 1.6 * y1 - 0.8 * y2;
            if phase >= 1.0 {
                phase -= 1.0;
                y += 20000.0;
            }
            y2 = y1;
            y1 = y;
            y.clamp(-32768.0, 32767.0) as i16
        })
        .collect()
}

fn rms(x: &[i16]) -> f64 {
    (energy(x) / x.len() as f64).sqrt()
}

fn energy(x: &[i16]) -> f64 {
    x.iter().map(|&s| f64::from(s) * f64::from(s)).sum()
}

/// The best signal to noise ratio in dB of `y` against `x`, over small
/// delays of `y` (the codec delays the signal)
fn snr(x: &[i16], y: &[i16]) -> f64 {
    (0..64)
        .map(|delay| {
            let x = &x[..x.len() - delay];
            let y = &y[delay..];
            let noise: f64 = x
                .iter()
                .zip(y)
                .map(|(&a, &b)| (f64::from(a) - f64::from(b)).powi(2))
                .sum();
            10.0 * (energy(x) / noise).log10()
        })
        .fold(f64::NEG_INFINITY, f64::max)
}

macro_rules! codec_tests {
    ($codec:ident) => {
        mod $codec {
            use super::*;
            use broadvoice::$codec::{Decoder, Encoder, FRAME_BYTES, FRAME_LEN, SAMPLE_RATE};

            const FRAMES: usize = 200;

            fn code(x: &[i16]) -> (Vec<u8>, Vec<i16>) {
                let (mut encoder, mut decoder) = (Encoder::new(), Decoder::new());
                let mut packets = vec![0; x.len() / FRAME_LEN * FRAME_BYTES];
                assert_eq!(encoder.encode(x, &mut packets), packets.len());
                let mut y = vec![0; x.len()];
                assert_eq!(decoder.decode(&packets, &mut y), y.len());
                (packets, y)
            }

            #[test]
            fn round_trip_keeps_the_signal() {
                let x = signal(f64::from(SAMPLE_RATE), FRAMES * FRAME_LEN);
                let (_, y) = code(&x);
                // Past the start-up frames
                let skip = 20 * FRAME_LEN;
                let snr = snr(&x[skip..], &y[skip..]);
                assert!(snr > 10.0, "SNR {snr:.1} dB");
            }

            #[test]
            fn frames_and_streams_agree() {
                let x = signal(f64::from(SAMPLE_RATE), FRAMES * FRAME_LEN);
                let (packets, y) = code(&x);
                let (mut encoder, mut decoder) = (Encoder::new(), Decoder::new());
                for (i, frame) in x.chunks_exact(FRAME_LEN).enumerate() {
                    let packet = encoder.encode_frame(frame.try_into().unwrap());
                    assert_eq!(
                        packet[..],
                        packets[i * FRAME_BYTES..(i + 1) * FRAME_BYTES],
                        "packet {i}"
                    );
                    let out = decoder.decode_frame(&packet);
                    assert_eq!(out[..], y[i * FRAME_LEN..(i + 1) * FRAME_LEN], "frame {i}");
                }
            }

            #[test]
            fn partial_frames_are_left_out() {
                let x = signal(f64::from(SAMPLE_RATE), 3 * FRAME_LEN + 7);
                let mut packets = vec![0; 4 * FRAME_BYTES];
                assert_eq!(Encoder::new().encode(&x, &mut packets), 3 * FRAME_BYTES);
                assert!(packets[3 * FRAME_BYTES..].iter().all(|&b| b == 0));
                // ...and frames the output can't hold
                let mut short = vec![0; 2 * FRAME_BYTES + 1];
                assert_eq!(Encoder::new().encode(&x, &mut short), 2 * FRAME_BYTES);
                let mut y = vec![0; 2 * FRAME_LEN];
                assert_eq!(
                    Decoder::new().decode(&packets[..3 * FRAME_BYTES - 1], &mut y),
                    2 * FRAME_LEN
                );
            }

            #[test]
            fn reset_starts_over() {
                let x = signal(f64::from(SAMPLE_RATE), 20 * FRAME_LEN);
                let (packets, y) = code(&x);
                let (mut encoder, mut decoder) = (Encoder::new(), Decoder::new());
                let mut scratch = vec![0; packets.len()];
                encoder.encode(&x[FRAME_LEN..], &mut scratch);
                decoder.decode(&packets[FRAME_BYTES..], &mut vec![0; y.len()]);
                decoder.conceal_frame();
                encoder.reset();
                decoder.reset();
                let mut again = vec![0; packets.len()];
                encoder.encode(&x, &mut again);
                assert_eq!(again, packets);
                let mut z = vec![0; y.len()];
                decoder.decode(&packets, &mut z);
                assert_eq!(z, y);
            }

            #[test]
            fn concealment_fades_out() {
                let x = signal(f64::from(SAMPLE_RATE), 50 * FRAME_LEN);
                let (packets, y) = code(&x);
                let mut decoder = Decoder::new();
                decoder.decode(&packets, &mut vec![0; y.len()]);
                let last = energy(&y[y.len() - FRAME_LEN..]);
                // The first lost frames carry on the signal...
                let first = decoder.conceal_frame();
                assert!(
                    energy(&first) > 0.01 * last,
                    "first concealed frame too quiet"
                );
                // ...a long loss ends in silence
                let mut tail = [0; FRAME_LEN];
                for _ in 0..200 {
                    tail = decoder.conceal_frame();
                }
                assert!(
                    tail.iter().all(|&s| s.abs() <= 1),
                    "still loud after a long loss: {tail:?}"
                );
                // and decoding picks up again
                let mut z = vec![0; y.len()];
                assert_eq!(decoder.decode(&packets, &mut z), z.len());
                assert!(energy(&z[z.len() / 2..]) > 0.1 * energy(&y[y.len() / 2..]));
            }

            #[test]
            fn encoding_is_repeatable() {
                let x = signal(f64::from(SAMPLE_RATE), 50 * FRAME_LEN);
                assert_eq!(code(&x), code(&x));
            }

            #[test]
            fn round_trip_keeps_the_level() {
                let x = signal(f64::from(SAMPLE_RATE), 100 * FRAME_LEN);
                let (_, y) = code(&x);
                // Past the start-up frames
                let skip = 10 * FRAME_LEN;
                let ratio = rms(&y[skip..]) / rms(&x[skip..]);
                assert!(ratio > 0.5 && ratio < 2.0, "level ratio {ratio}");
            }

            /// Every frame of a signal at the codec's limits still comes
            /// out whole, and decoding it is repeatable
            #[test]
            fn extreme_signals() {
                for kind in EXTREMES {
                    let x = extreme_signal(kind, FRAMES * FRAME_LEN, FRAME_LEN);
                    let (packets, y) = code(&x);
                    let mut again = vec![0; y.len()];
                    assert_eq!(Decoder::new().decode(&packets, &mut again), y.len());
                    assert_eq!(
                        again, y,
                        "{kind:?}: decoding the same bitstream twice differs"
                    );
                }
            }

            /// A wide pitch sweep (the pitch multiple checks), and one below
            /// the coder's pitch range (lag clamping): the voice must survive
            #[test]
            fn voiced_pitch_sweep() {
                for (f0_start, f0_end) in [(70.0, 400.0), (55.0, 65.0)] {
                    let x = voiced_sweep(800 * FRAME_LEN, f64::from(SAMPLE_RATE), f0_start, f0_end);
                    let (_, y) = code(&x);
                    assert!(
                        rms(&y) > 0.1 * rms(&x),
                        "{f0_start}-{f0_end} Hz: voiced signal mostly lost in coding"
                    );
                }
            }

            /// Random bits, with lost frames between them, as a corrupted or
            /// hostile stream would be: the decoder keeps producing frames
            #[test]
            fn random_bitstream_decode() {
                let mut decoder = Decoder::new();
                let mut seed: u32 = 42;
                for i in 0..2000 {
                    let packet: [u8; FRAME_BYTES] = std::array::from_fn(|_| {
                        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
                        (seed >> 24) as u8
                    });
                    if i % 11 == 5 {
                        decoder.conceal_frame();
                    } else {
                        let mut y = [0; FRAME_LEN];
                        assert_eq!(decoder.decode(&packet, &mut y), FRAME_LEN, "frame {i}");
                    }
                }
            }

            /// A long loss after a loud signal fades out, then decoding
            /// resumes
            #[test]
            fn long_loss_of_a_loud_signal_fades_out() {
                let x = extreme_signal(Extreme::Square, 50 * FRAME_LEN, FRAME_LEN);
                let (packets, y) = code(&x);
                let mut decoder = Decoder::new();
                decoder.decode(&packets, &mut vec![0; y.len()]);
                let concealed: Vec<[i16; FRAME_LEN]> =
                    (0..60).map(|_| decoder.conceal_frame()).collect();
                let (first, last) = (rms(&concealed[0]), rms(&concealed[59]));
                assert!(
                    first > 0.0,
                    "concealment of a loud signal should not start silent"
                );
                assert!(
                    last < first / 10.0,
                    "concealment did not fade out ({first} to {last})"
                );
                assert_eq!(decoder.decode(&packets, &mut vec![0; y.len()]), y.len());
            }

            #[test]
            fn silence_stays_quiet() {
                let (_, y) = code(&vec![0; FRAMES * FRAME_LEN]);
                assert!(
                    y.iter().all(|&s| s.abs() <= 64),
                    "max {}",
                    y.iter().map(|s| s.abs()).max().unwrap()
                );
            }
        }
    };
}

codec_tests!(bv16);
codec_tests!(bv32);
