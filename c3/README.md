# libbroadvoice in C3

The BroadVoice 16/32 codec library, written in [C3](https://c3-lang.org).
It was ported from the original C library, which it replaces: it exports the
same public C API and ABI, uses the same struct layouts and the same public
headers (`src/broadvoice.h.in`, `src/broadvoice/`), and produces
byte-identical output. C programs build and link against it as before.

Supported: 64-bit Linux (amd64, arm64). c3c has no 32-bit ARM target.

## Requirements

- `c3c` **0.8.7** exactly (C3 is pre-1.0 and changes between releases).
  On amd64, get `c3-linux-static.tar.gz` from
  https://github.com/c3lang/c3c/releases/tag/v0.8.7. There is no Linux
  arm64 release: `tools/build-c3c.sh` builds it from source on Debian
  bookworm or trixie with Debian's LLVM 19 (the package build uses it on
  both architectures). Put `c3c` on `PATH`, or pass `C3C=/path/to/c3c`.
- A C compiler (c3c links with it, and for the C ABI test).
- The Broadcom reference vectors for the conformance tests:
  `make -C c3 fetch-test-data`. Without them those tests are skipped.

## Usage

```sh
make -C c3              # build/release/libbroadvoice.{a,so}, build/include/
make -C c3 install      # PREFIX=/usr/local; also LIBDIR, INCLUDEDIR, DESTDIR
make -C c3 check        # C and C3 test suites against the release build
make -C c3 check-safe   # ...against the safe build (bounds checks on)
make -C c3 tools        # build/release/c3/: bvtool and the manual CLIs
make -C c3 compare      # output must match the C library's (reference.sha256)
make -C c3 abi          # the .so must export exactly exports.txt, and the
                        # public and private C headers must match the library
```

`make install` installs what the C library's install did:
`libbroadvoice.so.0.0.1` with the SONAME `libbroadvoice.so.0` and its
symlinks, `libbroadvoice.a`, the public headers and `broadvoice.pc`.
`broadvoice.h` is generated from `src/broadvoice.h.in` as `configure` did
on 64-bit Linux, and `broadvoice/version.h` takes its date from
`SOURCE_DATE_EPOCH` when set. The version numbers are set in the Makefile.

The Debian packages (`debian/`) build with this Makefile; the Dockerfiles in
`.github/docker` run `tools/build-c3c.sh` first.

## Layout

| Directory     | Module             | Ported from (C library)               |
|---------------|--------------------|---------------------------------------|
| `src/common/` | `broadvoice`       | `src/floating/common/`, `bitstream.c` |
| `src/bv16/`   | `broadvoice::bv16` | `src/floating/bv16/`, `bitpack16.c`   |
| `src/bv32/`   | `broadvoice::bv32` | `src/floating/bv32/`, `bitpack32.c`   |

Files keep the names of the C files they come from (see the git history for
the C library). `*_h.c3` files hold the constants and structs of the C
headers; `bvcommon_h.c3` also declares the libc/libm functions used, which
are called directly so results stay bit-exact. Each codec's `common.c3`
aliases the shared names so they can be used unqualified.

## C3 API and C shim

The library is written as C3, and a thin C layer on top keeps the C ABI:

- Each codec module has `Encoder`, `Decoder` and `BitStream` structs with
  methods: `Encoder.init()`, `Encoder.encode(out, amp)`, `Encoder.free()`,
  `Decoder.init()`, `Decoder.decode(amp, code)`, `Decoder.fillin(amp)`,
  `BitStream.pack(out)`, `BitStream.unpack(in)`. `new_encoder()` and
  `new_decoder()` return an optional (`OUT_OF_MEMORY` fault).
- Internal functions take slices with `@require` contracts on their lengths,
  and are `@private` to their module. Tables are module constants
  (`CCCB`, `LSPECB1`, ...).
- `*/capi.c3` is the only code with C names: the 22 public functions, which
  convert pointer + length into slices and call the methods, and the
  internal functions the C library also exported (`gaindec`, `bv32_lspquan`,
  the common filters, the bitstream functions, ...), kept for ABI
  compatibility. `bv16_pp9cb` and `bv32_pp9cb` stay exported mutable
  globals, as in the C library.
- `exports.txt` lists these C names, those of the C library. The shared
  library is linked with a version script made from it, so it exports
  nothing else; `make abi` checks that.

The C headers stay hand-written: the public header keeps the state structs
opaque and declares only the public API, while the header c3c generates
lists every export with its struct contents. `make abi` checks both against
the header c3c generates:

- `tools/header_check.c` includes it and the public header, so the compiler
  rejects any public function whose types differ from the C3 export
  (`const` is stripped from the public header first: C3 has no const
  pointees).
- `tools/layout_check.py` asserts that the state structs of the installed
  private header (`broadvoice/private/broadvoice.h`, which C callers use to
  allocate the state) have the C3 sizes and field offsets.

`*/layout.c3` holds the same layout as compile-time checks in C3; it was
generated from the C headers when the C library existed.

## Tests

`make check` runs:

- `tests/test_capi.c`, the only C test: the proof that the C ABI works. It
  is built from the public headers and linked against the shared library,
  as C users are, and calls all 22 public functions. For BV16 and BV32 it
  encodes and decodes a fixed signal (four frames per call, then a
  concealed frame) with the state from `init(NULL)`, `*_new()` and
  `init()` on storage allocated with the private header's struct, and
  requires the same output from all three, with the hashes the original C
  library gave. It needs no test framework and no test data.
- The C3 unit tests in `test/`, built with the library sources.
- `tests/bvtool_tests.sh` with the C3 `bvtool` (`test/bvtool.c3`).

The C3 tests were ported from the C library's tests, which were removed with
it:

| C3                                     | Ported from (C tests)                    |
|----------------------------------------|------------------------------------------|
| `test_api.c3`, `test_vectors.c3`       | `test_broadvoice.c`                      |
| `test_capi.c3`                         | the C ABI shims (`capi.c3`)              |
| `test_bitstream.c3`, `test_filters.c3` | `test_bitstream.c`, `test_filters.c`     |
| `test_faults.c3`, `test_lspquan.c3`    | `test_faults.c`, `test_lspquan.c`        |
| `test_tables.c3`                       | `test_interpose.c`                       |
| `bvtool.c3`                            | `bvtool.c`                               |
| `broadvoice_tests.c3`                  | `broadvoice_tests.c`                     |
| `bv_tests.c3`                          | `bv16_tests.c`, `bv32_tests.c` (`-D BV32`) |
| `bvtest.c3`, `g192.c3`                 | shared helpers, `g192_bit_stream.c`      |

The unit tests use C3's `@test` functions and the native API. Tests of
internal functions are declared in the module they test
(`broadvoice::bv16` etc.), so they can call its `@private` functions.
`test_tables.c3` changes the exported `bv16_pp9cb`/`bv32_pp9cb` tables
directly. The vector tests read `$BROADVOICE_TEST_DATA_DIR` (set by the
Makefile) and report on stderr that they are skipped if the vectors are
missing.

The C3 `bvtool` takes the same options and writes the same files as the C
one. `broadvoice_tests` reports the time spent in the codec in nanoseconds
(the C version counted TSC cycles).

## Exactness

Output is byte-identical to the C library (`make compare`, and the Broadcom
vectors in `make check`). `tools/reference.sha256` holds the SHA-256 of
every output file of `tools/compare.sh`, recorded with the C library: the
generated signals, the bitstreams and the decoded audio of each codec
setting, with and without frame loss, and of the reference vectors. The C
library gave the same hashes on amd64 and arm64, and so does this one.

To keep it so, the arithmetic of the C code is kept: the same operations in
the same order, `double` (`Float`) throughout with the few single-precision
steps of the C code, strict IEEE math (`--fp-math=strict`), and libm rather
than C3's math module.

The standard library is not used (`--use-stdlib=no`).

`make check-safe` runs the tests against a build with C3's safe mode: slice
and array bounds and the `@require` contracts are checked at run time.
