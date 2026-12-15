//! The codecs' behaviour through the Rust API: speech-like input comes back
//! close to itself, the stream and frame calls agree, reset starts over,
//! and concealment fades out over a long loss.

/// A test signal: two tones with a slow amplitude change, like voiced speech
fn signal(rate: f64, len: usize) -> Vec<i16> {
    (0..len)
        .map(|n| {
            let t = n as f64 / rate;
            let env = 0.6 + 0.4 * (2.0 * std::f64::consts::PI * 3.0 * t).sin();
            let x = (2.0 * std::f64::consts::PI * 200.0 * t).sin()
                + 0.5 * (2.0 * std::f64::consts::PI * 650.0 * t).sin();
            (6000.0 * env * x) as i16
        })
        .collect()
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
