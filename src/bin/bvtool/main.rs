//! bvtool - generate test signals, encode and decode them with BroadVoice,
//! and compare the results; see `bvtool --help`.
//!
//! Ported from the C library's tests/bvtool.c, with the same options,
//! messages, exit status and output, on the Rust API (`broadvoice::bv16`,
//! `broadvoice::bv32`). `make compare` checks its output against the C
//! library's, and tests/bvtool_tests.sh checks it as a command.

mod g192;
mod getopt;

use broadvoice::{bv16, bv32};
use g192::Format;
use getopt::{Item, Opt};
use std::cmp::Ordering;
use std::f64::consts::PI;
use std::fs::File;
use std::io::{self, BufReader, BufWriter, Read, Write};
use std::process::exit;

const MAX_FRAMES_PER_CALL: i64 = 64;

const SIGNALS: [&str; 7] = [
    "silence", "sine", "sweep", "noise", "square", "impulses", "voiced",
];

#[derive(Clone, Copy, PartialEq)]
enum Signal {
    Silence,
    Sine,
    Sweep,
    Noise,
    Square,
    Impulses,
    Voiced,
}

struct Options {
    // gen
    signal: Signal,
    rate: i64,
    duration: f64,
    samples: i64,
    freq: f64,
    freq2: f64,
    amplitude: f64,
    // encode/decode
    codec: i64,
    format: Format,
    frames_per_call: usize,
    // frame loss: encode writes G.192 erasure frames, decode conceals
    loss_list: Vec<(i64, i64)>,
    loss_every: i64,
    loss_rate: f64,
    seed: u32,
    quiet: bool,
    // compare
    compare_bytes: bool,
    max_diff: i64,
    min_snr: f64,
}

fn usage(out: &mut dyn Write) {
    let _ = write!(
        out,
        "Usage:
  bvtool gen    [options] OUTPUT.raw
  bvtool encode [options] INPUT.raw OUTPUT.bit
  bvtool decode [options] INPUT.bit OUTPUT.raw
  bvtool compare [options] A B

Audio is raw 16-bit native-endian PCM (8 kHz for BV16, 16 kHz for BV32).

gen options:
  -S, --signal NAME       silence, sine, sweep, noise, square, impulses, voiced
                          (default sine)
  -r, --rate HZ           sample rate (default: 8000, or 16000 with --codec 32)
  -d, --duration SEC      length in seconds (default 1.0)
  -n, --samples N         length in samples (overrides --duration)
  -f, --freq HZ           tone/square/impulse frequency, sweep or voiced start
                          pitch (default 440)
  -F, --freq2 HZ          sweep or voiced end frequency (default 3000)
  -a, --amplitude A       peak amplitude, 0-32767 (default 8000)

encode/decode options:
  -c, --codec 16|32       BV16 or BV32 (default 16)
  -b, --format g192|packed  bitstream format (default g192)
  -k, --frames-per-call N samples/bytes passed per library call, in frames
                          (1-{MAX_FRAMES_PER_CALL}, default 1)
      --state alloc|new|caller  accepted for the C tool's command lines; the
                          Rust API has one kind of state, so all are the same
      --caller-state      same as --state caller

frame loss (encode: write G.192 erasure frames; decode: conceal with fillin):
  -l, --loss LIST         lose these 1-based frames, e.g. 5,9,20-25
  -e, --loss-every N      lose every Nth frame
  -p, --loss-rate P       lose each frame with probability P (0-1)

compare options (exit status 0 = match, 1 = differ, 2 = error):
  -t, --type pcm|bytes    compare as 16-bit PCM samples (default) or raw
                          bytes, e.g. bitstreams
  -m, --max-diff N        pcm: accept samples differing by up to N
  -R, --min-snr DB        pcm: require SNR of B against A >= DB
                          without -m or -R, samples must be bit-exact;
                          lengths must always match

common options:
  -s, --seed N            random seed for noise and --loss-rate (default 1)
  -q, --quiet             no summary on stderr
  -h, --help              show this help
"
    );
}

fn die(msg: &str, arg: Option<&str>) -> ! {
    match arg {
        Some(a) => eprintln!("bvtool: {msg}: {a}"),
        None => eprintln!("bvtool: {msg}"),
    }
    exit(2);
}

/// C's strtol in base 10: the value (saturated, with the overflow flag) and
/// the bytes it used, after optional white space and a sign; 0 if no digits
fn strtol(s: &str) -> (i64, usize, bool) {
    let b = s.as_bytes();
    let mut i = 0;
    while i < b.len() && b[i].is_ascii_whitespace() {
        i += 1;
    }
    let neg = i < b.len() && b[i] == b'-';
    if i < b.len() && (b[i] == b'-' || b[i] == b'+') {
        i += 1;
    }
    let start = i;
    let mut v: i64 = 0;
    let mut overflow = false;
    while i < b.len() && b[i].is_ascii_digit() {
        let d = (b[i] - b'0') as i64;
        match v.checked_mul(10).and_then(|v| {
            if neg {
                v.checked_sub(d)
            } else {
                v.checked_add(d)
            }
        }) {
            Some(n) => v = n,
            None => {
                overflow = true;
                v = if neg { i64::MIN } else { i64::MAX };
            }
        }
        i += 1;
    }
    if i == start {
        return (0, 0, false);
    }
    (v, i, overflow)
}

fn parse_long(s: &str, what: &str) -> i64 {
    match strtol(s) {
        (v, n, false) if n > 0 && n == s.len() => v,
        _ => die(what, Some(s)),
    }
}

fn parse_double(s: &str, what: &str) -> f64 {
    let t = s.trim_start_matches(|c: char| c.is_ascii_whitespace());
    match t.parse::<f64>() {
        // strtod's ERANGE: a finite number too large
        Ok(v) if v.is_infinite() && !t.to_ascii_lowercase().contains("inf") => die(what, Some(s)),
        Ok(v) => v,
        Err(_) => die(what, Some(s)),
    }
}

/// The frames of a --loss list (checked as the C tool did)
fn parse_loss_list(list: &str) -> Vec<(i64, i64)> {
    let mut ranges = Vec::new();
    let mut p = 0;
    while p < list.len() {
        let (lo, n, _) = strtol(&list[p..]);
        if n == 0 || lo < 1 {
            die("bad --loss list", Some(list));
        }
        let mut end = p + n;
        let mut hi = lo;
        if list[end..].starts_with('-') {
            let (h, n, _) = strtol(&list[end + 1..]);
            if n == 0 || h < lo {
                die("bad --loss list", Some(list));
            }
            hi = h;
            end += 1 + n;
        }
        ranges.push((lo, hi));
        if end == list.len() {
            break;
        }
        if !list[end..].starts_with(',') {
            die("bad --loss list", Some(list));
        }
        p = end + 1;
    }
    ranges
}

fn rng(seed: &mut u32) -> u32 {
    *seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
    *seed
}

/// Is the 1-based frame lost?
fn frame_lost(o: &Options, frame: i64, seed: &mut u32) -> bool {
    if o.loss_every > 0 && frame % o.loss_every == 0 {
        return true;
    }
    if o.loss_rate > 0.0 && (rng(seed) >> 8) as f64 / 16777216.0 < o.loss_rate {
        return true;
    }
    o.loss_list
        .iter()
        .any(|&(lo, hi)| frame >= lo && frame <= hi)
}

fn create(path: &str) -> BufWriter<File> {
    match File::create(path) {
        Ok(f) => BufWriter::new(f),
        Err(_) => die("cannot create", Some(path)),
    }
}

fn open(path: &str) -> BufReader<File> {
    match File::open(path) {
        Ok(f) => BufReader::new(f),
        Err(_) => die("cannot open", Some(path)),
    }
}

/// Flush and close an output file (C's fclose)
fn finish(mut out: BufWriter<File>, path: &str) {
    if out.flush().is_err() {
        die("write failed", Some(path));
    }
}

fn write_samples(out: &mut impl Write, samples: &[i16], path: Option<&str>) {
    let bytes: Vec<u8> = samples.iter().flat_map(|s| s.to_ne_bytes()).collect();
    if out.write_all(&bytes).is_err() {
        die("write failed", path);
    }
}

/// Read up to `buf.len()` bytes, fewer only at the end of the input
fn read_full(input: &mut impl Read, buf: &mut [u8]) -> usize {
    let mut n = 0;
    while n < buf.len() {
        match input.read(&mut buf[n..]) {
            Ok(0) => break,
            Ok(k) => n += k,
            Err(e) if e.kind() == io::ErrorKind::Interrupted => {}
            Err(_) => break,
        }
    }
    n
}

/*- Signal generation ------------------------------------------------------*/

fn cmd_gen(o: &Options, out_path: &str) -> i32 {
    let len = if o.samples >= 0 {
        o.samples
    } else {
        (o.duration * o.rate as f64 + 0.5) as i64
    };
    let mut out = create(out_path);
    let rate = o.rate as f64;
    let mut seed = o.seed;
    let mut phase = 0.0;
    let mut y1 = 0.0;
    let mut y2 = 0.0;
    let mut samples = Vec::with_capacity(len.max(0) as usize);
    for i in 0..len {
        let t = i as f64 / rate;
        let mut v = match o.signal {
            Signal::Silence => 0.0,
            Signal::Sine => o.amplitude * (2.0 * PI * o.freq * t).sin(),
            Signal::Sweep => {
                let f = o.freq + (o.freq2 - o.freq) * i as f64 / len.max(1) as f64;
                phase += f / rate;
                o.amplitude * (2.0 * PI * phase).sin()
            }
            Signal::Noise => o.amplitude * ((rng(&mut seed) >> 8) as f64 / 8388608.0 - 1.0),
            Signal::Square => {
                if (o.freq * t) % 1.0 < 0.5 {
                    o.amplitude
                } else {
                    -o.amplitude
                }
            }
            Signal::Impulses => {
                phase += o.freq / rate;
                if phase >= 1.0 {
                    phase -= 1.0;
                    o.amplitude
                } else {
                    0.0
                }
            }
            Signal::Voiced => {
                // Glottal pulse train with sweeping pitch through one formant
                let f = o.freq + (o.freq2 - o.freq) * i as f64 / len.max(1) as f64;
                phase += f / rate;
                let mut v = 1.6 * y1 - 0.8 * y2;
                if phase >= 1.0 {
                    phase -= 1.0;
                    v += o.amplitude;
                }
                y2 = y1;
                y1 = v;
                v
            }
        };
        v = v.clamp(-32768.0, 32767.0);
        // lrint, in the default rounding mode
        samples.push(v.round_ties_even() as i16);
    }
    write_samples(&mut out, &samples, Some(out_path));
    finish(out, out_path);
    if !o.quiet {
        eprintln!(
            "bvtool: generated {len} samples ({}, {} Hz)",
            SIGNALS[o.signal as usize], o.rate
        );
    }
    0
}

/*- Codecs -----------------------------------------------------------------*/

enum Encoder {
    Bv16(bv16::Encoder),
    Bv32(bv32::Encoder),
}

enum Decoder {
    Bv16(bv16::Decoder),
    Bv32(bv32::Decoder),
}

impl Decoder {
    fn conceal(&mut self) -> Vec<i16> {
        match self {
            Decoder::Bv16(d) => d.conceal_frame().to_vec(),
            Decoder::Bv32(d) => d.conceal_frame().to_vec(),
        }
    }
}

fn frame_sizes(codec: i64) -> (usize, usize) {
    if codec == 16 {
        (bv16::FRAME_LEN, bv16::FRAME_BYTES)
    } else {
        (bv32::FRAME_LEN, bv32::FRAME_BYTES)
    }
}

/*- Encode -----------------------------------------------------------------*/

fn cmd_encode(o: &Options, in_path: &str, out_path: &str) -> i32 {
    let mut input = open(in_path);
    let mut out = create(out_path);
    let (frame_len, frame_bytes) = frame_sizes(o.codec);
    let mut enc = if o.codec == 16 {
        Encoder::Bv16(bv16::Encoder::new())
    } else {
        Encoder::Bv32(bv32::Encoder::new())
    };
    let mut raw = vec![0u8; o.frames_per_call * frame_len * 2];
    let mut code = vec![0u8; o.frames_per_call * frame_bytes];
    let mut seed = o.seed;
    let mut frame: i64 = 0;
    let mut lost: i64 = 0;
    loop {
        let got = read_full(&mut input, &mut raw);
        let n = got / 2;
        if n == 0 {
            break;
        }
        // Pad a partial final frame with silence
        let frames = n.div_ceil(frame_len);
        let mut amp = vec![0i16; frames * frame_len];
        for (s, b) in amp.iter_mut().zip(raw[..2 * n].chunks_exact(2)) {
            *s = i16::from_ne_bytes([b[0], b[1]]);
        }
        let bytes = match &mut enc {
            Encoder::Bv16(e) => e.encode(&amp, &mut code),
            Encoder::Bv32(e) => e.encode(&amp, &mut code),
        };
        if bytes != frames * frame_bytes {
            die("encoder returned an unexpected byte count", None);
        }
        for i in 0..frames {
            frame += 1;
            let written = if frame_lost(o, frame, &mut seed) {
                if o.format != Format::G192 {
                    // What is written stays, as C's exit() flushed it
                    let _ = out.flush();
                    die(
                        "frame loss on encode needs --format g192 (packed has no erasure marker)",
                        None,
                    );
                }
                lost += 1;
                g192::write_erasure(8 * frame_bytes, &mut out)
            } else {
                g192::write(
                    &code[i * frame_bytes..(i + 1) * frame_bytes],
                    8 * frame_bytes,
                    o.format,
                    &mut out,
                )
            };
            if written.is_err() {
                die("write failed", None);
            }
        }
        if got < raw.len() {
            break;
        }
    }
    finish(out, out_path);
    if !o.quiet {
        eprintln!(
            "bvtool: BV{} encoded {frame} frames ({lost} erased), {} per call",
            o.codec, o.frames_per_call
        );
    }
    0
}

/*- Decode -----------------------------------------------------------------*/

fn flush_batch(
    dec: &mut Decoder,
    code: &[u8],
    frames: usize,
    frame_len: usize,
    out: &mut impl Write,
) {
    if frames == 0 {
        return;
    }
    let mut amp = vec![0i16; frames * frame_len];
    let samples = match dec {
        Decoder::Bv16(d) => d.decode(&code[..frames * bv16::FRAME_BYTES], &mut amp),
        Decoder::Bv32(d) => d.decode(&code[..frames * bv32::FRAME_BYTES], &mut amp),
    };
    if samples != frames * frame_len {
        die("decoder returned an unexpected sample count", None);
    }
    write_samples(out, &amp, None);
}

fn cmd_decode(o: &Options, in_path: &str, out_path: &str) -> i32 {
    let mut input = open(in_path);
    let mut out = create(out_path);
    let (frame_len, frame_bytes) = frame_sizes(o.codec);
    let mut dec = if o.codec == 16 {
        Decoder::Bv16(bv16::Decoder::new())
    } else {
        Decoder::Bv32(bv32::Decoder::new())
    };
    let mut code = vec![0u8; o.frames_per_call * frame_bytes];
    let mut seed = o.seed;
    let mut frame: i64 = 0;
    let mut lost: i64 = 0;
    let mut batched = 0;
    loop {
        let slot = &mut code[batched * frame_bytes..(batched + 1) * frame_bytes];
        let got = match g192::read(slot, 8 * frame_bytes, o.format, &mut input) {
            Ok(f) => f,
            Err(_) => die("cannot read", Some(in_path)),
        };
        if got.bits <= 0 && !got.error {
            break;
        }
        frame += 1;
        if got.bits != 8 * frame_bytes as i32 && !got.error {
            eprintln!("bvtool: ignoring truncated final frame {frame}");
            break;
        }
        if got.error || frame_lost(o, frame, &mut seed) {
            // Decode what is batched, then conceal this frame
            flush_batch(&mut dec, &code, batched, frame_len, &mut out);
            batched = 0;
            write_samples(&mut out, &dec.conceal(), Some(out_path));
            lost += 1;
            continue;
        }
        batched += 1;
        if batched == o.frames_per_call {
            flush_batch(&mut dec, &code, batched, frame_len, &mut out);
            batched = 0;
        }
    }
    flush_batch(&mut dec, &code, batched, frame_len, &mut out);
    finish(out, out_path);
    if !o.quiet {
        eprintln!(
            "bvtool: BV{} decoded {frame} frames ({lost} concealed), {} per call",
            o.codec, o.frames_per_call
        );
    }
    0
}

/*- Compare ----------------------------------------------------------------*/

fn read_all(path: &str) -> Vec<u8> {
    let mut data = Vec::new();
    if open(path).read_to_end(&mut data).is_err() {
        die("cannot open", Some(path));
    }
    data
}

fn cmd_compare(o: &Options, a_path: &str, b_path: &str) -> i32 {
    let a = read_all(a_path);
    let b = read_all(b_path);
    let ok;
    if o.compare_bytes {
        let count = a.len().min(b.len());
        let mut differing = 0;
        let mut first = None;
        for i in 0..count {
            if a[i] != b[i] {
                first.get_or_insert(i);
                differing += 1;
            }
        }
        ok = a.len() == b.len() && differing == 0;
        if !o.quiet {
            println!("bytes compared: {count}");
            if a.len() != b.len() {
                println!(
                    "length: differs ({} is longer)",
                    if a.len() < b.len() { b_path } else { a_path }
                );
            }
            println!("differing bytes: {differing}");
            if let Some(f) = first {
                println!("first difference at byte {f}");
            }
            println!("result: {}", if ok { "identical" } else { "DIFFERENT" });
        }
    } else {
        let count = (a.len() / 2).min(b.len() / 2);
        let mut differing: i64 = 0;
        let mut first = None;
        let mut max_diff: i64 = 0;
        let mut max_at = None;
        let mut signal = 0.0;
        let mut noise = 0.0;
        for i in 0..count {
            let sa = i16::from_ne_bytes([a[2 * i], a[2 * i + 1]]) as i64;
            let sb = i16::from_ne_bytes([b[2 * i], b[2 * i + 1]]) as i64;
            let diff = (sa - sb).abs();
            if diff != 0 {
                first.get_or_insert(i);
                differing += 1;
                if diff > max_diff {
                    max_diff = diff;
                    max_at = Some(i);
                }
            }
            signal += sa as f64 * sa as f64;
            noise += diff as f64 * diff as f64;
        }
        // The lengths match only if both files end at the same sample,
        // with any odd trailing byte the same
        let (na, nb) = (a.len() - 2 * count, b.len() - 2 * count);
        let same_length = na.min(2) == nb.min(2) && (na == 0 || a[2 * count] == b[2 * count]);
        let snr = if noise == 0.0 {
            f64::INFINITY
        } else if signal == 0.0 {
            f64::NEG_INFINITY
        } else {
            10.0 * (signal / noise).log10()
        };
        let mut good = same_length;
        if o.max_diff >= 0 && max_diff > o.max_diff {
            good = false;
        }
        // Without any tolerance option, require bit-exact samples
        if o.max_diff < 0 && o.min_snr < 0.0 && differing != 0 {
            good = false;
        }
        // Not at least the minimum (as C's !(snr >= min): NaN fails too)
        if o.min_snr >= 0.0
            && !matches!(
                snr.partial_cmp(&o.min_snr),
                Some(Ordering::Greater | Ordering::Equal)
            )
        {
            good = false;
        }
        ok = good;
        if !o.quiet {
            println!("samples compared: {count}");
            if !same_length {
                println!("length: differs");
            }
            println!("differing samples: {differing}");
            if let Some(f) = first {
                println!("first difference at sample {f}");
            }
            match max_at {
                Some(at) => println!("max abs difference: {max_diff} (at sample {at})"),
                None => println!("max abs difference: {max_diff}"),
            }
            if snr.is_infinite() {
                println!("snr: {}", if snr > 0.0 { "inf" } else { "-inf" });
            } else {
                println!("snr: {snr:.2} dB");
            }
            let result = match (ok, differing) {
                (false, _) => "DIFFERENT",
                (true, 0) => "identical",
                (true, _) => "within tolerance",
            };
            println!("result: {result}");
        }
    }
    if ok {
        0
    } else {
        1
    }
}

/*- Main -------------------------------------------------------------------*/

const OPTS: &[Opt] = &[
    Opt {
        long: "signal",
        short: Some('S'),
        has_arg: true,
    },
    Opt {
        long: "rate",
        short: Some('r'),
        has_arg: true,
    },
    Opt {
        long: "duration",
        short: Some('d'),
        has_arg: true,
    },
    Opt {
        long: "samples",
        short: Some('n'),
        has_arg: true,
    },
    Opt {
        long: "freq",
        short: Some('f'),
        has_arg: true,
    },
    Opt {
        long: "freq2",
        short: Some('F'),
        has_arg: true,
    },
    Opt {
        long: "amplitude",
        short: Some('a'),
        has_arg: true,
    },
    Opt {
        long: "codec",
        short: Some('c'),
        has_arg: true,
    },
    Opt {
        long: "format",
        short: Some('b'),
        has_arg: true,
    },
    Opt {
        long: "frames-per-call",
        short: Some('k'),
        has_arg: true,
    },
    Opt {
        long: "caller-state",
        short: None,
        has_arg: false,
    },
    Opt {
        long: "state",
        short: None,
        has_arg: true,
    },
    Opt {
        long: "loss",
        short: Some('l'),
        has_arg: true,
    },
    Opt {
        long: "loss-every",
        short: Some('e'),
        has_arg: true,
    },
    Opt {
        long: "loss-rate",
        short: Some('p'),
        has_arg: true,
    },
    Opt {
        long: "type",
        short: Some('t'),
        has_arg: true,
    },
    Opt {
        long: "max-diff",
        short: Some('m'),
        has_arg: true,
    },
    Opt {
        long: "min-snr",
        short: Some('R'),
        has_arg: true,
    },
    Opt {
        long: "seed",
        short: Some('s'),
        has_arg: true,
    },
    Opt {
        long: "quiet",
        short: Some('q'),
        has_arg: false,
    },
    Opt {
        long: "help",
        short: Some('h'),
        has_arg: false,
    },
];

fn run(args: &[String]) -> i32 {
    if args.len() < 2 {
        usage(&mut io::stderr());
        return 2;
    }
    if args[1] == "-h" || args[1] == "--help" {
        usage(&mut io::stdout());
        return 0;
    }
    let cmd = args[1].as_str();
    let mut o = Options {
        signal: Signal::Sine,
        rate: 0,
        duration: 1.0,
        samples: -1,
        freq: 440.0,
        freq2: 3000.0,
        amplitude: 8000.0,
        codec: 16,
        format: Format::G192,
        frames_per_call: 1,
        loss_list: Vec::new(),
        loss_every: 0,
        loss_rate: 0.0,
        seed: 1,
        quiet: false,
        compare_bytes: false,
        max_diff: -1,
        min_snr: -1.0,
    };
    let (items, operands) = getopt::parse(&args[2..], OPTS);
    for item in items {
        let (k, arg) = match item {
            Item::Opt(k, arg) => (k, arg.unwrap_or_default()),
            Item::Error(msg) => {
                eprintln!("bvtool: {msg}");
                usage(&mut io::stderr());
                return 2;
            }
        };
        let a = arg.as_str();
        match OPTS[k].long {
            "signal" => {
                o.signal = match SIGNALS.iter().position(|&s| s == a) {
                    Some(0) => Signal::Silence,
                    Some(1) => Signal::Sine,
                    Some(2) => Signal::Sweep,
                    Some(3) => Signal::Noise,
                    Some(4) => Signal::Square,
                    Some(5) => Signal::Impulses,
                    Some(_) => Signal::Voiced,
                    None => die("unknown --signal", Some(a)),
                }
            }
            "rate" => {
                o.rate = parse_long(a, "bad --rate") as i32 as i64;
                if o.rate <= 0 {
                    die("bad --rate", Some(a));
                }
            }
            "duration" => {
                o.duration = parse_double(a, "bad --duration");
                if o.duration < 0.0 {
                    die("bad --duration", Some(a));
                }
            }
            "samples" => {
                o.samples = parse_long(a, "bad --samples");
                if o.samples < 0 {
                    die("bad --samples", Some(a));
                }
            }
            "freq" => o.freq = parse_double(a, "bad --freq"),
            "freq2" => o.freq2 = parse_double(a, "bad --freq2"),
            "amplitude" => {
                o.amplitude = parse_double(a, "bad --amplitude");
                if !(0.0..=32767.0).contains(&o.amplitude) {
                    die("bad --amplitude", Some(a));
                }
            }
            "codec" => {
                o.codec = parse_long(a, "bad --codec") as i32 as i64;
                if o.codec != 16 && o.codec != 32 {
                    die("--codec must be 16 or 32", Some(a));
                }
            }
            "format" => {
                o.format = match a {
                    "g192" => Format::G192,
                    "packed" => Format::Packed,
                    _ => die("--format must be g192 or packed", Some(a)),
                }
            }
            "frames-per-call" => {
                let k = parse_long(a, "bad --frames-per-call") as i32 as i64;
                if !(1..=MAX_FRAMES_PER_CALL).contains(&k) {
                    die("--frames-per-call out of range", Some(a));
                }
                o.frames_per_call = k as usize;
            }
            "caller-state" => {}
            "state" => {
                if !matches!(a, "alloc" | "new" | "caller") {
                    die("--state must be alloc, new or caller", Some(a));
                }
            }
            "loss" => o.loss_list = parse_loss_list(a),
            "loss-every" => {
                o.loss_every = parse_long(a, "bad --loss-every") as i32 as i64;
                if o.loss_every < 1 {
                    die("bad --loss-every", Some(a));
                }
            }
            "loss-rate" => {
                o.loss_rate = parse_double(a, "bad --loss-rate");
                if !(0.0..=1.0).contains(&o.loss_rate) {
                    die("bad --loss-rate", Some(a));
                }
            }
            "type" => {
                o.compare_bytes = match a {
                    "pcm" => false,
                    "bytes" => true,
                    _ => die("--type must be pcm or bytes", Some(a)),
                }
            }
            "max-diff" => {
                o.max_diff = parse_long(a, "bad --max-diff");
                if !(0..=65535).contains(&o.max_diff) {
                    die("bad --max-diff", Some(a));
                }
            }
            "min-snr" => {
                o.min_snr = parse_double(a, "bad --min-snr");
                if o.min_snr < 0.0 {
                    die("bad --min-snr", Some(a));
                }
            }
            "seed" => o.seed = parse_long(a, "bad --seed") as u32,
            "quiet" => o.quiet = true,
            _ => {
                usage(&mut io::stdout());
                return 0;
            }
        }
    }
    if o.rate == 0 {
        o.rate = if o.codec == 32 { 16000 } else { 8000 };
    }
    match (cmd, operands.as_slice()) {
        ("gen", [out]) => cmd_gen(&o, out),
        ("encode", [input, out]) => cmd_encode(&o, input, out),
        ("decode", [input, out]) => cmd_decode(&o, input, out),
        ("compare", [a, b]) => {
            if o.compare_bytes && (o.max_diff >= 0 || o.min_snr >= 0.0) {
                die("--max-diff and --min-snr apply to --type pcm only", None);
            }
            cmd_compare(&o, a, b)
        }
        _ => {
            usage(&mut io::stderr());
            2
        }
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let status = run(&args);
    let _ = io::stdout().flush();
    exit(status);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strtol_reads_like_c() {
        assert_eq!(strtol("42"), (42, 2, false));
        assert_eq!(strtol(" +7,"), (7, 3, false));
        assert_eq!(strtol("-3-"), (-3, 2, false));
        assert_eq!(strtol("x"), (0, 0, false));
        assert_eq!(strtol("-"), (0, 0, false));
        assert_eq!(strtol("99999999999999999999"), (i64::MAX, 20, true));
    }

    #[test]
    fn loss_lists() {
        assert_eq!(
            parse_loss_list("1,5,20-24,101"),
            [(1, 1), (5, 5), (20, 24), (101, 101)]
        );
        assert_eq!(parse_loss_list("3,"), [(3, 3)]);
        assert_eq!(parse_loss_list("2-+4"), [(2, 4)]);
    }

    #[test]
    fn frame_loss_choices() {
        let mut o = run_options();
        o.loss_list = parse_loss_list("2,4-5");
        o.loss_every = 3;
        let mut seed = 1;
        let lost: Vec<i64> = (1..=10).filter(|&f| frame_lost(&o, f, &mut seed)).collect();
        assert_eq!(lost, [2, 3, 4, 5, 6, 9]);
    }

    fn run_options() -> Options {
        Options {
            signal: Signal::Sine,
            rate: 8000,
            duration: 1.0,
            samples: -1,
            freq: 440.0,
            freq2: 3000.0,
            amplitude: 8000.0,
            codec: 16,
            format: Format::G192,
            frames_per_call: 1,
            loss_list: Vec::new(),
            loss_every: 0,
            loss_rate: 0.0,
            seed: 1,
            quiet: true,
            compare_bytes: false,
            max_diff: -1,
            min_snr: -1.0,
        }
    }
}
