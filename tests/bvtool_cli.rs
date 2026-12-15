//! Consistency tests driven through bvtool (they were tests/bvtool_tests.sh).
//! All data is generated at test time. The checks compare runs that differ
//! only in a public setting which must not change the result:
//!
//! - frames passed per library call
//! - G.192 vs packed bitstream format
//! - frame loss requested on decode vs G.192 erasure frames in the stream
//! - repeat runs (determinism)
//!
//! plus output sizes, `bvtool compare` (the exact and tolerant file
//! comparison) and the Broadcom reference vectors when they are present
//! (`BROADVOICE_TEST_DATA_DIR` or `TEST_DATA_DIR`, as for tests/vectors.rs).

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

const BVTOOL: &str = env!("CARGO_BIN_EXE_bvtool");

/// A scratch directory, removed when dropped
struct Work(PathBuf);

impl Work {
    fn new(name: &str) -> Work {
        let dir = std::env::temp_dir().join(format!("bvtool_cli.{}.{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        Work(dir)
    }

    fn path(&self, name: &str) -> String {
        self.0.join(name).to_str().unwrap().to_owned()
    }
}

impl Drop for Work {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// bvtool's exit status with `args` (and -q)
fn status(args: &[&str]) -> i32 {
    Command::new(BVTOOL)
        .args(args)
        .arg("-q")
        .stderr(Stdio::null())
        .status()
        .unwrap()
        .code()
        .unwrap_or(-1)
}

/// Run bvtool with `args`, which must succeed
fn run(args: &[&str]) {
    assert_eq!(status(args), 0, "bvtool {}", args.join(" "));
}

fn len(path: &str) -> u64 {
    std::fs::metadata(path).unwrap().len()
}

/// The failed checks of a test, reported together at its end
#[derive(Default)]
struct Checks(Vec<String>);

impl Checks {
    fn same(&mut self, a: &str, b: &str, what: &str) {
        if std::fs::read(a).unwrap() != std::fs::read(b).unwrap() {
            self.0.push(format!("{what} ({a} vs {b} differ)"));
        }
    }

    fn size_is(&mut self, path: &str, want: usize, what: &str) {
        let got = len(path);
        if got != want as u64 {
            self.0
                .push(format!("{what} ({path} is {got} bytes, expected {want})"));
        }
    }

    fn status(&mut self, want: i32, what: &str, args: &[&str]) {
        let got = status(args);
        if got != want {
            self.0
                .push(format!("{what} (exit status {got}, expected {want})"));
        }
    }

    fn assert_none(self) {
        assert!(self.0.is_empty(), "failed:\n{}", self.0.join("\n"));
    }
}

#[test]
fn invalid_options_are_rejected() {
    let w = Work::new("invalid");
    assert_ne!(
        status(&["encode", "--codec", "24", "/dev/null", &w.path("x")]),
        0
    );
}

#[test]
fn compare_matches_exactly_or_within_a_tolerance() {
    let w = Work::new("compare");
    let (a, b, short) = (w.path("a.raw"), w.path("b.raw"), w.path("short.raw"));
    let a_copy = w.path("a_copy.raw");
    run(&[
        "gen",
        "--signal",
        "sine",
        "--amplitude",
        "8000",
        "--samples",
        "8000",
        &a,
    ]);
    run(&[
        "gen",
        "--signal",
        "sine",
        "--amplitude",
        "8001",
        "--samples",
        "8000",
        &b,
    ]);
    run(&[
        "gen",
        "--signal",
        "sine",
        "--amplitude",
        "8000",
        "--samples",
        "7999",
        &short,
    ]);
    std::fs::copy(&a, &a_copy).unwrap();
    let (two, three) = (w.path("two.bin"), w.path("three.bin"));
    std::fs::write(&two, b"ab").unwrap();
    std::fs::write(&three, b"abc").unwrap();
    let missing = w.path("missing.raw");

    let mut c = Checks::default();
    c.status(0, "identical PCM matches", &["compare", &a, &a_copy]);
    c.status(1, "different PCM fails by default", &["compare", &a, &b]);
    c.status(
        0,
        "--max-diff 2 accepts a 1 LSB amplitude change",
        &["compare", "--max-diff", "2", &a, &b],
    );
    c.status(
        1,
        "--max-diff 0 rejects it",
        &["compare", "--max-diff", "0", &a, &b],
    );
    c.status(
        0,
        "--min-snr 60 accepts it",
        &["compare", "--min-snr", "60", &a, &b],
    );
    c.status(
        1,
        "--min-snr 100 rejects it",
        &["compare", "--min-snr", "100", &a, &b],
    );
    c.status(
        1,
        "length mismatch fails even with tolerance",
        &["compare", "--max-diff", "65535", &a, &short],
    );
    c.status(
        1,
        "an odd trailing byte makes PCM lengths differ",
        &["compare", "--max-diff", "65535", &two, &three],
    );
    c.status(
        1,
        "an odd trailing byte makes byte lengths differ",
        &["compare", "--type", "bytes", &two, &three],
    );
    c.status(
        0,
        "identical bytes match",
        &["compare", "--type", "bytes", &a, &a_copy],
    );
    c.status(
        1,
        "different bytes fail",
        &["compare", "--type", "bytes", &a, &b],
    );
    c.status(
        2,
        "tolerance with --type bytes is an error",
        &["compare", "--type", "bytes", "--max-diff", "1", &a, &b],
    );
    c.status(2, "missing file is an error", &["compare", &a, &missing]);
    c.assert_none();
}

/// The frame length in samples and bytes of BV`codec`
fn frame(codec: &str) -> (usize, usize) {
    if codec == "16" { (40, 10) } else { (80, 20) }
}

const SIGNALS: [&str; 7] = [
    "silence", "sine", "sweep", "noise", "square", "impulses", "voiced",
];
const LOSSES: [&[&str]; 3] = [
    &["--loss", "1,5,20-24,101"],
    &["--loss-every", "6"],
    &["--loss-rate", "0.2", "--seed", "7"],
];

/// The settings that must not change the result, for each signal
fn settings_do_not_change_the_result(codec: &str) {
    let (frame_len, frame_bytes) = frame(codec);
    // Deliberately not a multiple of any batch size below
    let frames = 101;
    let samples = frames * frame_len;
    let w = Work::new(&format!("bv{codec}"));
    let mut c = Checks::default();
    let cd = ["--codec", codec];
    for signal in SIGNALS {
        let p = |what: &str| w.path(&format!("{signal}.{what}"));
        let what = |check: &str| format!("BV{codec} {signal}: {check}");
        let input = p("raw");
        let n = samples.to_string();
        run(&[
            &["gen"][..],
            &cd,
            &[
                "--signal",
                signal,
                "--samples",
                &n,
                "--freq",
                "150",
                "--freq2",
                "2500",
                "--amplitude",
                "20000",
                &input,
            ],
        ]
        .concat());
        c.size_is(&input, samples * 2, &what("generated length"));

        // Reference: one frame per call, library-allocated state, G.192
        let (ref_bit, ref_out) = (p("ref.bit"), p("ref.out"));
        run(&[&["encode"][..], &cd, &[&input, &ref_bit]].concat());
        run(&[&["decode"][..], &cd, &[&ref_bit, &ref_out]].concat());
        c.size_is(
            &ref_bit,
            frames * (2 + 8 * frame_bytes) * 2,
            &what("G.192 bitstream length"),
        );
        c.size_is(&ref_out, samples * 2, &what("decoded length"));

        // Determinism
        let (again_bit, again_out) = (p("again.bit"), p("again.out"));
        run(&[&["encode"][..], &cd, &[&input, &again_bit]].concat());
        c.same(&ref_bit, &again_bit, &what("encoding is repeatable"));
        run(&[&["decode"][..], &cd, &[&again_bit, &again_out]].concat());
        c.status(
            0,
            &what("decoding is repeatable (bvtool compare)"),
            &["compare", &ref_out, &again_out],
        );

        // Frames per call must not matter
        for k in ["2", "7", "64"] {
            let (bit, out) = (p(&format!("k{k}.bit")), p(&format!("k{k}.out")));
            run(&[
                &["encode"][..],
                &cd,
                &["--frames-per-call", k, &input, &bit],
            ]
            .concat());
            c.same(
                &ref_bit,
                &bit,
                &what(&format!("encode with {k} frames per call")),
            );
            run(&[
                &["decode"][..],
                &cd,
                &["--frames-per-call", k, &ref_bit, &out],
            ]
            .concat());
            c.same(
                &ref_out,
                &out,
                &what(&format!("decode with {k} frames per call")),
            );
        }

        // Packed and G.192 carry the same bits
        let (packed, packed_out) = (p("packed"), p("packed.out"));
        run(&[
            &["encode"][..],
            &cd,
            &["--format", "packed", &input, &packed],
        ]
        .concat());
        c.size_is(
            &packed,
            frames * frame_bytes,
            &what("packed bitstream length"),
        );
        run(&[
            &["decode"][..],
            &cd,
            &["--format", "packed", &packed, &packed_out],
        ]
        .concat());
        c.same(&ref_out, &packed_out, &what("packed decodes like G.192"));

        // Frame loss: concealment requested on decode must equal erasure
        // frames in the stream, for every way of choosing lost frames
        for (i, loss) in LOSSES.iter().enumerate() {
            let desc = loss.join(" ");
            let bit = p(&format!("loss{i}.bit"));
            let (erased, lost, lost7) = (
                p(&format!("loss{i}.erased.out")),
                p(&format!("loss{i}.lost.out")),
                p(&format!("loss{i}.lost7.out")),
            );
            run(&[&["encode"][..], &cd, loss, &[&input, &bit]].concat());
            run(&[&["decode"][..], &cd, &[&bit, &erased]].concat());
            run(&[&["decode"][..], &cd, loss, &[&ref_bit, &lost]].concat());
            c.same(
                &erased,
                &lost,
                &what(&format!("{desc} as erasures vs on decode")),
            );
            c.size_is(&lost, samples * 2, &what(&format!("{desc} keeps length")));
            run(&[
                &["decode"][..],
                &cd,
                &["--frames-per-call", "7"],
                loss,
                &[&ref_bit, &lost7],
            ]
            .concat());
            c.same(
                &lost,
                &lost7,
                &what(&format!("{desc} with 7 frames per call")),
            );
        }
    }

    // A partial final frame is padded to a whole frame
    let (partial, packed) = (w.path("partial.raw"), w.path("partial.packed"));
    let n = (frame_len * 3 + 1).to_string();
    run(&[
        &["gen"][..],
        &cd,
        &["--signal", "sine", "--samples", &n, &partial],
    ]
    .concat());
    run(&[
        &["encode"][..],
        &cd,
        &["--format", "packed", &partial, &packed],
    ]
    .concat());
    c.size_is(
        &packed,
        4 * frame_bytes,
        &format!("BV{codec}: partial final frame is padded"),
    );
    c.assert_none();
}

#[test]
fn bv16_settings_do_not_change_the_result() {
    settings_do_not_change_the_result("16");
}

#[test]
fn bv32_settings_do_not_change_the_result() {
    settings_do_not_change_the_result("32");
}

fn data_dir() -> Option<PathBuf> {
    let dir = ["BROADVOICE_TEST_DATA_DIR", "TEST_DATA_DIR"]
        .iter()
        .find_map(|v| std::env::var_os(v).filter(|d| !d.is_empty()))
        .map(PathBuf::from)?;
    dir.join("bv16/tv.raw").exists().then_some(dir)
}

/// The Broadcom reference vectors through bvtool, when present
fn reference_vectors(codec: &str) {
    let Some(dir) = data_dir() else {
        eprintln!("skip: BV{codec} reference vectors not found (run \"make fetch-test-data\")");
        return;
    };
    let v = |name: &str| -> String {
        let p: &Path = &dir.join(format!("bv{codec}"));
        p.join(name.replace("CODEC", codec))
            .to_str()
            .unwrap()
            .to_owned()
    };
    let w = Work::new(&format!("tv{codec}"));
    let (bit, out, bfe) = (w.path("tv.bit"), w.path("tv.out"), w.path("tv.bfe.out"));
    let cd = ["--codec", codec];
    let mut c = Checks::default();
    run(&[&["encode"][..], &cd, &[&v("tv.raw"), &bit]].concat());
    c.same(
        &v("tv.bvCODEC.ref"),
        &bit,
        "encodes the reference vector bit-exactly",
    );
    run(&[&["decode"][..], &cd, &[&v("tv.bvCODEC.ref"), &out]].concat());
    c.same(
        &v("tv.bvCODEC.ref.raw"),
        &out,
        "decodes the reference vector bit-exactly",
    );
    run(&[&["decode"][..], &cd, &[&v("tv.bfe10.bvCODEC"), &bfe]].concat());
    c.same(
        &v("tv.bvCODEC.bfe10.ref.raw"),
        &bfe,
        "decodes the reference vector with erasures bit-exactly",
    );
    c.assert_none();
}

#[test]
fn bv16_reference_vectors() {
    reference_vectors("16");
}

#[test]
fn bv32_reference_vectors() {
    reference_vectors("32");
}
