# libbroadvoice in Rust

The BroadVoice 16/32 codec library, being ported from C to Rust. The C
library (`../src`) stays the reference: the Rust crate builds into a
`libbroadvoice.so`/`.a` with the same C ABI, and the original C test suite
(`../tests`) runs unchanged against it.

## How it was made

`src/` started as the output of [c2rust](https://github.com/immunant/c2rust)
0.22.1 for every C file of the library (`tools/transpile.sh`), one Rust
module per C file: `unsafe` code on raw pointers, with each exported C
function a `#[no_mangle] pub unsafe extern "C" fn` and each table a
`#[no_mangle] pub static` under its C name. The changes made to c2rust's
output:

- `src/lib.rs` is c2rust's crate root without its `src` module wrapper, its
  nightly feature line (`raw_ref_op`, stable since Rust 1.82) and its
  toolchain pin: the crate builds with stable Rust.
- The tables are immutable `static`s (c2rust made them `static mut`), so
  they are read-only data as in C.

The modules are then rewritten by hand into safe Rust (see Next parts).
Rewritten so far: `bitstream`, `bitpack16` and `bitpack32`; all of
`floating/common` except the tables (`a2lsp`, `allpole`, `allzero`,
`autocor`, `levdur`, `lsp2a`, `stblchck`, `stblzlsp`, `utility`, and the
constants of `bvcommon.h` and `typedef.h`); for BV16 and BV32 `ptdec`,
`levelest`, `excdec`, `fine_pitch`, `ptquan`, `gainquan`, `gaindec`,
`lspquan`, `lspdec`, `excquan`, `coarse_pitch` and the constants of
`bv16cnst.h`/`bv32cnst.h`; and the BV16 `postfilter`. Each has a safe
function on slices (`apfilter`, `levinson`, `BitstreamState::put`, ...)
with Rust unit tests, and a small
`unsafe extern "C"` wrapper exported under the C name, which turns the C
pointers and lengths into slices (`src/ffi.rs`) and calls it. The rest is
still c2rust's output, which calls the wrappers through `extern "C"`.
The rewritten code reads the tables directly; the library still reaches
them through the GOT, so a program can replace them (`test_interpose`).

## Usage

```sh
make            # build/release/libbroadvoice.{so,a}, build/include/
make check      # the C test suite against the release build
make check-debug  # ...against the debug build (overflow checks on)
make compare    # output must be byte-identical to the C library's
make abi        # the .so must export exactly the C library's symbols
cargo test --release  # the Rust unit tests of the rewritten modules
make fetch-test-data  # the Broadcom reference vectors (into ../test-data)
```

It needs cargo (Rust 1.82 or later), a C compiler and Criterion.
`tools/Dockerfile` has them all, and c2rust:

```sh
docker build -t bv-rust -f tools/Dockerfile tools
docker run --rm -v "$PWD/..":/src -w /src/rust bv-rust make check
```

## What is checked

- `make check`: the C test suite, built from `../tests` unchanged:
  `test_broadvoice` (99 Criterion tests: API, behaviour, robustness, the
  internal functions, the Broadcom reference vectors), `test_interpose`
  (a C program replacing the exported tables) and `bvtool_tests.sh` (386
  checks through `bvtool`). The tests link the shared library, `bvtool`
  the static one.
- `make compare`: `tools/reference.sha256` holds the SHA-256 of every
  output of `tools/compare.sh` (482 cases: signals, bitstreams and decoded
  audio for each codec setting, with and without frame loss, and the
  reference vectors), recorded with the C library on amd64 and arm64.
- `make abi`: `exports.txt` lists the 122 symbols the C library's
  `libbroadvoice.so` exports (72 functions, 50 read-only tables); the Rust
  library must export exactly these, of the same kind, with the SONAME
  `libbroadvoice.so.0`.

Rust does not contract floating-point operations or reorder them, so the
transpiled code computes exactly what the C code does. The rewritten code
keeps the C order of every operation, the C value of pi and the C
fallbacks (old coefficients when Levinson or a2lsp fail), so it does too.

## Next parts

Each module is rewritten from the transpiled `unsafe` code into idiomatic
Rust (slices instead of raw pointers, safe internal APIs), keeping its
`extern "C"` entry points for the C ABI, with the tests above passing after
each step:

1. the shared routines (`floating/common`, `bitstream`: done), then the
   BV16 and BV32 internals, leaf functions first;
2. the codec states and the public API (`bv16_*`, `bv32_*`) as safe Rust
   types, with a thin C ABI layer;
3. Rust tests and a Rust API next to the C one;
4. building the packages from the crate instead of the C library.
