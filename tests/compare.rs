//! Equivalence with the C library (it was tools/compare.sh): a set of
//! signals and codec settings run through bvtool, and every output file
//! hashed (the generated signals, the encoded bitstreams and the decoded
//! audio). The hashes must equal those in tools/reference.sha256, recorded
//! with the C library on amd64 and arm64, so the output stays
//! byte-identical to it.
//!
//! With the Broadcom reference vectors (`BROADVOICE_TEST_DATA_DIR` or
//! `TEST_DATA_DIR`, as for tests/vectors.rs) they are run too; without them
//! the vector cases of the reference are skipped.
//!
//! With `BROADVOICE_COMPARE_RECORD=FILE`, the hashes are written to FILE
//! in the reference's format instead of being checked.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

const BVTOOL: &str = env!("CARGO_BIN_EXE_bvtool");
const REFERENCE: &str = include_str!("../tools/reference.sha256");

/// SHA-256 (FIPS 180-4) of `data`, in hex
fn sha256(data: &[u8]) -> String {
    const K: [u32; 64] = [
        0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4,
        0xab1c5ed5, 0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe,
        0x9bdc06a7, 0xc19bf174, 0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f,
        0x4a7484aa, 0x5cb0a9dc, 0x76f988da, 0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7,
        0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967, 0x27b70a85, 0x2e1b2138, 0x4d2c6dfc,
        0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85, 0xa2bfe8a1, 0xa81a664b,
        0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070, 0x19a4c116,
        0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
        0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7,
        0xc67178f2,
    ];
    let mut h: [u32; 8] = [
        0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab,
        0x5be0cd19,
    ];
    // The message, a 1 bit, zeros to 56 bytes mod 64, the bit length
    let mut m = data.to_vec();
    m.push(0x80);
    while m.len() % 64 != 56 {
        m.push(0);
    }
    m.extend((data.len() as u64 * 8).to_be_bytes());
    for block in m.chunks_exact(64) {
        let mut w = [0u32; 64];
        for (w, b) in w.iter_mut().zip(block.chunks_exact(4)) {
            *w = u32::from_be_bytes([b[0], b[1], b[2], b[3]]);
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16]
                .wrapping_add(s0)
                .wrapping_add(w[i - 7])
                .wrapping_add(s1);
        }
        let [mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut hh] = h;
        for i in 0..64 {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ (!e & g);
            let t1 = hh
                .wrapping_add(s1)
                .wrapping_add(ch)
                .wrapping_add(K[i])
                .wrapping_add(w[i]);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let t2 = s0.wrapping_add(maj);
            hh = g;
            g = f;
            f = e;
            e = d.wrapping_add(t1);
            d = c;
            c = b;
            b = a;
            a = t1.wrapping_add(t2);
        }
        for (h, v) in h.iter_mut().zip([a, b, c, d, e, f, g, hh]) {
            *h = h.wrapping_add(v);
        }
    }
    h.iter().map(|v| format!("{v:08x}")).collect()
}

#[test]
fn sha256_of_known_messages() {
    assert_eq!(
        sha256(b""),
        "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
    );
    assert_eq!(
        sha256(b"abc"),
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    );
    // Two blocks
    assert_eq!(
        sha256(b"abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq"),
        "248d6a61d20638b8e5c026930c3e6039a33ce45964ff2167f6ecedd419db06c1"
    );
}

/// The cases of one group, run in its own directory: each runs bvtool,
/// writing the output file named after the case, which is hashed
struct Group {
    dir: PathBuf,
    hashes: Vec<(String, String)>,
    failures: Vec<String>,
}

impl Group {
    fn new(name: &str) -> Group {
        let dir = std::env::temp_dir().join(format!("bv_compare.{}.{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        Group {
            dir,
            hashes: Vec::new(),
            failures: Vec::new(),
        }
    }

    fn path(&self, name: &str) -> String {
        self.dir.join(name).to_str().unwrap().to_owned()
    }

    fn run(&mut self, name: &str, args: &[&str]) {
        let out = self.path(name);
        let ok = Command::new(BVTOOL)
            .args(args)
            .arg(&out)
            .arg("-q")
            .stderr(Stdio::null())
            .status()
            .unwrap()
            .success();
        if ok {
            let data = std::fs::read(&out).unwrap();
            self.hashes.push((name.to_owned(), sha256(&data)));
        } else {
            self.failures
                .push(format!("bvtool failed: {}", args.join(" ")));
        }
    }
}

impl Drop for Group {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

const SIGNALS: [&str; 7] = [
    "silence", "sine", "sweep", "noise", "square", "impulses", "voiced",
];
/// The losses, with the tags of compare.sh (`tr -c 'a-z0-9' '_'` of the
/// options and a newline)
const LOSSES: [(&str, &[&str]); 3] = [
    ("__loss_1_5_20_24_101_", &["--loss", "1,5,20-24,101"]),
    ("__loss_every_6_", &["--loss-every", "6"]),
    (
        "__loss_rate_0_2___seed_7_",
        &["--loss-rate", "0.2", "--seed", "7"],
    ),
];

/// The cases of a codec and a signal
fn signal_cases(codec: &str, signal: &str) -> Group {
    let mut g = Group::new(&format!("bv{codec}.{signal}"));
    let cd = ["--codec", codec];
    let gen_name = format!("bv{codec}.{signal}.gen");
    #[rustfmt::skip]
    let gen_args = ["--signal", signal, "--duration", "2", "--freq", "150", "--freq2", "2500",
        "--amplitude", "20000", "--seed", "5"];
    g.run(&gen_name, &[&["gen"][..], &cd, &gen_args].concat());
    let input = g.path(&gen_name);
    for k in ["1", "7"] {
        for fmt in ["g192", "packed"] {
            for state in ["alloc", "new", "caller"] {
                let tag = format!("bv{codec}.{signal}.k{k}.{fmt}.{state}");
                let enc = format!("{tag}.enc");
                let opts = ["--frames-per-call", k, "--format", fmt, "--state", state];
                g.run(&enc, &[&["encode"][..], &cd, &opts, &[&input]].concat());
                let enc = g.path(&enc);
                g.run(
                    &format!("{tag}.dec"),
                    &[&["decode"][..], &cd, &opts, &[&enc]].concat(),
                );
            }
        }
    }
    let reference = g.path(&format!("bv{codec}.{signal}.k1.g192.alloc.enc"));
    for (tag, loss) in LOSSES {
        let tag = format!("bv{codec}.{signal}.loss{tag}");
        let enc = format!("{tag}.enc");
        g.run(&enc, &[&["encode"][..], &cd, loss, &[&input]].concat());
        let enc = g.path(&enc);
        g.run(
            &format!("{tag}.dec"),
            &[&["decode"][..], &cd, &[&enc]].concat(),
        );
        g.run(
            &format!("{tag}.plc"),
            &[&["decode"][..], &cd, loss, &[&reference]].concat(),
        );
    }
    g
}

/// The Broadcom reference vectors of a codec
fn vector_cases(codec: &str, dir: &Path) -> Group {
    let mut g = Group::new(&format!("vector{codec}"));
    let v = |name: String| {
        dir.join(format!("bv{codec}"))
            .join(name)
            .to_str()
            .unwrap()
            .to_owned()
    };
    let cd = ["--codec", codec];
    let raw = v("tv.raw".into());
    let bits = v(format!("tv.bv{codec}.ref"));
    let bfe = v(format!("tv.bfe10.bv{codec}"));
    g.run(
        &format!("vector{codec}.enc"),
        &[&["encode"][..], &cd, &[&raw]].concat(),
    );
    g.run(
        &format!("vector{codec}.dec"),
        &[&["decode"][..], &cd, &[&bits]].concat(),
    );
    g.run(
        &format!("vector{codec}.bfe"),
        &[&["decode"][..], &cd, &[&bfe]].concat(),
    );
    g
}

fn data_dir() -> Option<PathBuf> {
    let dir = ["BROADVOICE_TEST_DATA_DIR", "TEST_DATA_DIR"]
        .iter()
        .find_map(|v| std::env::var_os(v).filter(|d| !d.is_empty()))
        .map(PathBuf::from)?;
    dir.join("bv16/tv.raw").exists().then_some(dir)
}

#[test]
fn output_equals_the_c_library() {
    let vectors = data_dir();
    // The groups in parallel
    let groups: Vec<Group> = std::thread::scope(|s| {
        let mut jobs = Vec::new();
        for codec in ["16", "32"] {
            for signal in SIGNALS {
                jobs.push(s.spawn(move || signal_cases(codec, signal)));
            }
            if let Some(dir) = &vectors {
                jobs.push(s.spawn(move || vector_cases(codec, dir)));
            }
        }
        jobs.into_iter().map(|j| j.join().unwrap()).collect()
    });
    let failures: Vec<&String> = groups.iter().flat_map(|g| &g.failures).collect();
    assert!(failures.is_empty(), "{failures:#?}");
    let actual: BTreeMap<&str, &str> = groups
        .iter()
        .flat_map(|g| &g.hashes)
        .map(|(n, h)| (n.as_str(), h.as_str()))
        .collect();

    if let Some(file) = std::env::var_os("BROADVOICE_COMPARE_RECORD") {
        let text: String = actual.iter().map(|(n, h)| format!("{h}  {n}\n")).collect();
        std::fs::write(&file, text).unwrap();
        eprintln!(
            "compare: {} hashes written to {}",
            actual.len(),
            Path::new(&file).display()
        );
        return;
    }

    // Every case of the reference, and nothing else, with the same hash
    let mut expected: BTreeMap<&str, &str> = BTreeMap::new();
    for line in REFERENCE.lines() {
        let (hash, name) = line.split_once("  ").expect("a reference line");
        if vectors.is_some() || !name.starts_with("vector") {
            expected.insert(name, hash);
        }
    }
    if vectors.is_none() {
        eprintln!("compare: no reference vectors, skipping the vector cases");
    }
    let mut different = Vec::new();
    for (name, hash) in &expected {
        match actual.get(name) {
            None => different.push(format!("{name} (not produced)")),
            Some(h) if h != hash => different.push(name.to_string()),
            Some(_) => {}
        }
    }
    for name in actual.keys().filter(|n| !expected.contains_key(*n)) {
        different.push(format!("{name} (not in the reference)"));
    }
    eprintln!(
        "compare: {} cases, {} different",
        expected.len(),
        different.len()
    );
    assert!(different.is_empty(), "different: {different:#?}");
}
