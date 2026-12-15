# broadvoice - a library for the BroadVoice 16 and 32 codecs

The BroadVoice 16 speech codec is a 16kbps codec for narrowband (3.5kHz)
speech. The BroadVoice 32 speech codec is a 32kbps codec for wideband
(7kHz) speech.

These codecs were developed by Broadcom, and are deployed in some popular
VoIP phones. Broadcom provided reference source code, under the LGPL 2.1
licence. Steve Underwood <steveu@coppice.org> turned it into a C library
with a clean, usable interface, on a range of platforms.

This library is that C library ported to Rust. It builds into a
`libbroadvoice.so`/`.a` with the same C API (the same public functions and
struct layouts, the same SONAME `libbroadvoice.so.0`), the same
C headers (generated from the Rust code, the same as the C library's
hand-written ones) and `broadvoice.pc`, and its output is
byte-identical to the C library's. The C library's tests were ported to
Rust, with C tests of the C API kept. Rust programs can use it through a
safe Rust API.

## How it was made

The C library is in the git history (the last commit with it is
`00df0be`: the C sources in `src/`, the Rust crate in `rust/`). `src/`
started as the output of [c2rust](https://github.com/immunant/c2rust)
0.22.1 for every C file of the library (`rust/tools/transpile.sh` there), one Rust
module per C file: `unsafe` code on raw pointers, with each exported C
function a `#[no_mangle] pub unsafe extern "C" fn` and each table a
`#[no_mangle] pub static` under its C name. The changes made to c2rust's
output:

- `src/lib.rs` is c2rust's crate root without its `src` module wrapper, its
  nightly feature line (`raw_ref_op`, stable since Rust 1.82) and its
  toolchain pin: the crate builds with stable Rust.
- The tables are immutable `static`s (c2rust made them `static mut`), so
  they are read-only data as in C. They were then written out again from
  the C files (`bv16tables.c`, `bv32tables.c`, `cmtables.c`), with the C
  rows, columns, comments and literals (c2rust had put one value per line,
  each with an `f64` suffix), and every table's bytes in the library are
  the same as before.
- The C test suite was first kept as it was. Its tests of the library
  were then ported to Rust (into the unit tests of the modules they test,
  and `tests/codec.rs`), and `bvtool` too (`src/bin/bvtool/`, with the same
  options, messages and output): what is left in C tests the C API
  (`tests/abi_test.c`). The manual test programs
  (`broadvoice_tests`, `bv16_tests`, `bv32_tests`) went with the C build;
  `bvtool` covers what they did.

Every module except the tables was then rewritten by hand into safe Rust,
one batch at a time with all the checks below passing after each:

- Each routine is a safe function on slices (`apfilter`, `levinson`,
  `BitstreamState::put`, `lspquan`, ...), with Rust unit tests, in the
  module of its C file.
- The modules were then laid out as Rust modules: the C library's
  `src/floating/bv16/bv16lspquan.c` is `src/bv16/lspquan.rs`, a private
  module of the public `bv16` module (`bv16cnst.h` is `consts.rs`,
  `bv16tables.c` `tables.rs`, `bitpack16.c` `bitpack.rs`), the same for
  BV32, and the shared code is in `src/common/`. The C `Float` type is
  `f64`, and the tables have Rust names (`bv16_lspecb1` is
  `bv16::tables::LSPECB1`).
- Where the C library had the same code for both codecs with their own
  constants (pitch refinement, pitch tap quantization and decoding, gain
  quantization), it is one generic function in `src/common/`, over a
  `Codec` trait the two codecs implement with their constants and tables
  (`src/common/codec.rs`), compiled once per codec.
- The codec states are `#[repr(C)]` types with the C structs' layout
  (checked against `offsetof()` on the C header in their tests, since C
  programs can read the fields), and the codec loops are their safe methods:
  `Bv16EncodeState::encode`, `Bv16DecodeState::decode` and `fillin`, and the
  same for BV32.
- Each public C function is a small `unsafe extern "C"` wrapper under its
  C name, which turns the C pointers and lengths into slices (`src/ffi.rs`)
  and calls the safe code. `unsafe` is left only in these wrappers, the
  slice helpers of `src/ffi.rs`, the libm calls (`src/math.rs`) and the
  C library's allocator (`src/c/`).
- The library prints nothing: the C library printed two warnings on stdout
  (when `a2lsp` falls back to the previous LSPs, and when the BV16 LSP
  quantizer finds no stable codevector); the fallbacks are kept.
- The crate is `no_std` (with `alloc`): the C library does not carry
  Rust's standard library. The libm functions are called directly
  (`src/math.rs`; Rust's standard library calls the same ones), and
  `src/c/` builds the crate into the C library, adding a panic handler
  (`abort()`), the allocator of the Rust API (libc `malloc`) and a hidden
  stub of the unwinding personality routine the precompiled `core` names.
  The C library needs only libc and libm, as before.
- The states are allocated with libc `malloc` and freed with `free`, as in
  C, so they mix with C callers and the C suite's allocation fault
  injection still applies.
- The arithmetic is the C code's, operation by operation (including its
  single precision steps), so the output stays byte-identical.
- The tables keep the C files' layout, read-only data.
- Only the public API is exported. The C library also exported its
  internal functions (`Levinson`, `a2lsp`, `bv32_bitpack`, ...) and its
  tables, 100 symbols no program should use: they are internal, so a
  program can no longer replace a table (interposition) or call them. The
  SONAME is the same.

Where C had undefined behaviour, the Rust code is defined:

- `bv16_encode`/`bv32_encode` and `bv16_decode`/`bv32_decode` only process
  whole frames; for a trailing partial frame C read and wrote beyond the
  caller's buffers.
- The decoder states' `bq_last` and `atplc[0]`, which the C `*_decode_init`
  left as they were, start at zero (concealing a frame before any frame was
  decoded read them).
- Out of range float to integer conversions saturate (the gain table
  index), and an index outside a table stops the program (`abort()`)
  instead of reading beyond it.

## Usage

```sh
make            # build/release/libbroadvoice.{so,a}, build/include/,
                # build/release/bvtool
make test       # the Rust tests
make test-debug # ...in the debug build (overflow checks on)
make check      # the C API tests, against the release build
make check-debug  # ...against the debug build
make compare    # output must be byte-identical to the C library's
make abi        # the .so must export exactly the C library's symbols,
                # and make header-check
make header-check  # the generated C headers must match the library
make install    # as the C library's (DESTDIR, prefix, libdir, ...)
make fetch-test-data  # the Broadcom reference vectors (into test-data/)
```

It needs cargo (Rust 1.85 or later) and a C compiler. `tools/Dockerfile`
has them:

```sh
docker build -t bv-rust -f tools/Dockerfile tools
docker run --rm -v "$PWD":/src -w /src bv-rust make check
```

## Packages

The Debian packages (`debian/`, built by CI with the Dockerfiles in
`.github/docker`): `debian/rules` runs `make`, `make check test` and
`make install`. The packages have the same files as with the C library: `libbroadvoice.so.0.0.1` (SONAME
`libbroadvoice.so.0`) in `libbroadvoice1`; the headers, `broadvoice.pc`
and the `.so` link in `libbroadvoice-dev`. `broadvoice.h` has the same
per-architecture defines as the C library's configure wrote (32-bit ARM gets
`BROADVOICE_USE_FIXED_POINT` and `BROADVOICE_MISALIGNED_ACCESS_FAILS`).

- The toolchain is Debian's: `rustc`/`cargo` on trixie (1.85),
  `rustc-web`/`cargo-web` on bookworm (its `rustc` is 1.63). The crate
  has no dependencies, so cargo builds offline.
- The library is 190-215 KB stripped on amd64 (depending on the Rust
  version), against the C library's 100 KB: Rust inlines more at
  `opt-level = 3`. The package dependencies are the C library's
  (`libc6 (>= 2.29)`).

Building them as CI does (trixie on amd64 here):

```sh
docker buildx build --platform linux/amd64 \
    -f .github/docker/debian/trixie/amd64/Dockerfile --output type=local,dest=OUT .
```

## C headers

All the installed C headers are generated from the Rust code by
`gen_headers` (`src/bin/gen_headers.rs`, `src/cheader/`), which `make
headers` runs into `build/include/`:

| Header                            | Contents                                         |
|-----------------------------------|--------------------------------------------------|
| `broadvoice.h`                    | what C programs include: system headers and the two below; per-architecture defines |
| `broadvoice/broadvoice.h`         | the public API, with the state structs opaque    |
| `broadvoice/private/broadvoice.h` | the state structs and their macros (`BROADVOICE_EXPOSE_INTERNAL_STRUCTURES`) |
| `broadvoice/bounds.h`             | the bounds and nullability annotation macros     |
| `broadvoice/version.h`            | the build date and time (`SOURCE_DATE_EPOCH`)    |

The types come from the Rust compiler, so the headers cannot drift from
the library:

- A prototype's types are those of the `extern "C"` wrapper it declares:
  the wrapper is cast to a function pointer type with inferred types
  (`c_encode as unsafe extern "C" fn(_, _, _, _) -> _`), and a trait maps
  each Rust type to C (`i16` to `int16_t`, `*const i16` to
  `const int16_t *`, `*mut Bv16EncodeState` to `bv16_encode_state_t *`).
- A struct's members are those of the `#[repr(C)]` state type: each
  member's C type and array length from the Rust field's type (read
  through an accessor), its offset from `offset_of!`.

What Rust does not express is written next to each declaration in
`src/cheader/decls.rs`: parameter names, the `BV_COUNTED_BY`,
`BV_NULLABLE` and `BV_OWNED` annotations, doc comments, array lengths as
the C macros, the macros' C expressions and comments. The fixed text (the
files' comment blocks, the `BV_DECLARE` macros, `bounds.h`) is in
`src/cheader/text.rs`.

When the generator was written, its output was required to be
byte-identical to the C library's hand-written headers (with only their
whitespace made regular); they were then removed, and the generator is
the only source. `make header-check` (part of `make abi`) requires:

- the C compiler to see the generated structs and macros as Rust has them:
  `gen_headers check` writes `_Static_assert`s of each struct's size, each
  member's offset and length, and each macro's value;
- the declared functions to be exactly those the library exports.

## Rust API

The crate's Rust API is `broadvoice::bv16` and `broadvoice::bv32`, each
with an `Encoder` and a `Decoder` (a boxed codec state) and the frame
constants; everything else is internal:

```rust
use broadvoice::bv16::{Decoder, Encoder, FRAME_LEN};

let mut encoder = Encoder::new();
let mut decoder = Decoder::new();
let packet = encoder.encode_frame(&[0i16; FRAME_LEN]); // [u8; FRAME_BYTES]
let samples = decoder.decode_frame(&packet);           // [i16; FRAME_LEN]
let concealed = decoder.conceal_frame();               // for a lost packet
```

`encode`/`decode` take whole streams of frames, and `reset` starts a new
stream. A Rust program can use the crate as a dependency (`broadvoice`,
an `rlib`, `no_std` with `alloc`); the C ABI exports are in it too but
need no `unsafe` from Rust.

## What is checked

- `make test` (and `make test-debug`): the Rust tests.
  - The unit tests of the internal modules (including the state layouts
    against the C header), including the C library's Criterion tests of
    them, each in the module it tests: the bit packer, the filters, the LSP
    quantizers, and the guards against ill-conditioned input, corrupted
    state and hostile bitstreams.
  - The codecs through the Rust API (`tests/codec.rs`): round trip
    quality and level, stream and frame calls agreeing, `reset`,
    concealment fading out over a long loss, silence; and the C tests'
    robustness tests: signals at the codecs' limits, pitch outside their
    range, random bitstreams.
  - The Broadcom reference vectors through the Rust API
    (`tests/vectors.rs`, which skips them with a note when
    `TEST_DATA_DIR` has none).
  - `bvtool`'s G.192 reader and writer and option parsing.
  - `tests/bvtool_cli.rs` (330 checks through `bvtool`, which were a shell
    script): frames per call, packed and G.192 streams, frame loss on
    encode and on decode agreeing, `bvtool compare`, the reference
    vectors.
  - `tests/compare.rs`, which `make compare` runs alone (see below).
- `make check` (and `make check-debug`): C programs, against the library.
  - `tests/abi_test.c`, linked with the shared library and with the static
    one: through the installed headers, every public function of both
    codecs; the three ways of getting a state (`init` on the caller's
    storage, `init(NULL)`, `new`) coding alike, a frame per call or many;
    allocation failure giving `NULL`; the Broadcom reference vectors coded
    bit-exactly through the C entry points.
- `make compare`: `tools/reference.sha256` holds the SHA-256 of every
  output of `tests/compare.rs` (482 cases: signals, bitstreams and decoded
  audio for each codec setting, with and without frame loss, and the
  reference vectors), recorded with the C library's `bvtool` on amd64 and
  arm64 (by the shell script this test was), against the Rust `bvtool`;
  the test hashes with its own SHA-256. Its `--state` cases repeat the
  default one: the Rust API has one kind of state (`make check` compares
  the C API's three). `BROADVOICE_COMPARE_RECORD=FILE` writes the hashes
  to FILE instead, for a deliberate change of the output.
- `make abi`: `make header-check` (see C headers: the exports must be the
  declared functions), no exported data, and the SONAME
  `libbroadvoice.so.0`. `tests/abi_test.c` links all 22 of the C
  library's public functions, so none can go missing or be renamed.

Rust does not contract floating-point operations or reorder them, and the
code keeps the C order of every operation, the C value of pi and the C
fallbacks (old coefficients when Levinson or a2lsp fail), so it computes
exactly what the C code did.
