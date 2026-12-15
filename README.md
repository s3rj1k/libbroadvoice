# broadvoice - a library for the BroadVoice 16 and 32 codecs

The BroadVoice 16 speech codec is a 16kbps codec for narrowband (3.5kHz) speech.

The BroadVoice 32 speech codec is a 32kbps codec for wideband (7kHz) speech.

These codecs were developed by Broadcom, and are currently deployed in some popular
VoIP phones. Broadcom have provided reference source code, under the LGPL 2.1
licence. However, this code is not in a suitable form for easy integration with
VoIP applications, and has a number of portability issues.

This library is based on the Broadcom reference code, but has been heavily modified
so that it builds into a proper library, with a clean usable interface, on a
range of platforms.

Steve Underwood <steveu@coppice.org>

## C3

The library is now written in [C3](https://c3-lang.org). It was ported from
the original C library, which it replaces: it exports the same public C API
and ABI, uses the same struct layouts, installs the same C headers (now
generated from the C3 sources), and produces byte-identical output. C
programs build and link against it as before.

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
  `make fetch-test-data`. Without them those tests are skipped.

## Building

```sh
make                # build/release/libbroadvoice.{a,so}, build/include/
make install        # PREFIX=/usr/local; also LIBDIR, INCLUDEDIR, DESTDIR
make check          # the tests against the release build
make check-safe     # ...against the safe build (bounds checks on)
make tools          # build/release/bin/: bvtool and the manual CLIs
make compare        # output must match the C library's (reference.sha256)
make abi            # the .so must export exactly exports.txt, and the
                    # generated C headers must match the library
make fetch-test-data  # download the Broadcom reference vectors
```

`make install` installs what the C library's install did:
`libbroadvoice.so.0.0.1` with the SONAME `libbroadvoice.so.0` and its
symlinks, `libbroadvoice.a`, the C headers and `broadvoice.pc`. The headers
are generated (see "C headers"); `broadvoice/version.h` takes its date from
`SOURCE_DATE_EPOCH` when set. The version numbers are set in the Makefile.

## Debian packages

CI builds the .deb packages with the Dockerfiles in `.github/docker`, one
per Debian release and architecture: `debian/{trixie,bookworm}/{amd64,arm64v8}`.
Each one builds c3c from source (`tools/build-c3c.sh`), runs the tests and
leaves only the packages in its final image. To build them the same way,
from the top of the tree:

```sh
docker buildx build --platform linux/amd64 \
    -f .github/docker/debian/trixie/amd64/Dockerfile \
    --output type=local,dest=out .
```

For arm64v8 use `--platform linux/arm64` with its Dockerfile.

The packages (`libbroadvoice1`, `libbroadvoice-dev`) and the `.changes`
file end up in `out/`. Pass `--build-arg BUILD_NUMBER=... --build-arg
GIT_SHA=...` to set the version suffix (default 42 and 0000000000).
Building arm64 on an amd64 host needs QEMU emulation (binfmt) and is much
slower.

## Layout

| Path            | Contents                                                  |
|-----------------|-----------------------------------------------------------|
| `src/`          | the library (C3)                                          |
| `tests/`        | the C3 tests and tools, `bvtool_tests.sh`, `test_capi.c`  |
| `tools/`        | header generator and checks, `compare.sh`, `build-c3c.sh` |
| `exports.txt`   | the C symbols the shared library exports                  |
| `debian/`       | Debian packaging (builds with the Makefile)               |
| `test-data/`    | where `make fetch-test-data` puts the reference vectors   |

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
- `src/*/capi.c3` is the only code with C names: the 22 public functions,
  which convert pointer + length into slices and call the methods, and the
  internal functions the C library also exported (`gaindec`, `bv32_lspquan`,
  the common filters, the bitstream functions, ...), kept for ABI
  compatibility. `bv16_pp9cb` and `bv32_pp9cb` stay exported mutable
  globals, as in the C library.
- `exports.txt` lists these C names, those of the C library. The shared
  library is linked with a version script made from it, so it exports
  nothing else; `make abi` checks that.

## C headers

All the installed C headers are written by `tools/gen_headers.c3`, which
`make headers` builds with the library sources, into `build/include/`:

| Header                            | Contents                                         |
|-----------------------------------|--------------------------------------------------|
| `broadvoice.h`                    | what C programs include: system headers and the two below |
| `broadvoice/broadvoice.h`         | the public API, with the state structs opaque    |
| `broadvoice/private/broadvoice.h` | the state structs, for C callers that allocate them (`BROADVOICE_EXPOSE_INTERNAL_STRUCTURES`) |
| `broadvoice/bounds.h`             | the bounds and nullability annotation macros     |
| `broadvoice/version.h`            | the build date and time                          |

The API and struct headers come from compile-time reflection of the C3
declarations, so they cannot drift from the library: the prototypes from
the functions' signatures and `@export` names, the structs from their
members, sizes and offsets. Only the lists of functions, structs and macros
to declare are written in the generator, with the fixed text of the other
headers.

What C3 does not express is given by `@tag` attributes on the declarations,
which change no code:

| On        | Tag                          | Gives                                   |
|-----------|------------------------------|-----------------------------------------|
| struct    | `c_struct`, `c_typedef`      | C struct tag and typedef name           |
| member    | `c_name`                     | C name, if not the C3 one (`e` is `E`)  |
| member    | `c_len`                      | array length as macros (`LPCO*BV16_LSPPORDER`) |
| function  | `c_doc`                      | doc comment                             |
| function  | `c_returns_owned`, `c_returns_nullable` | `BV_OWNED`, `BV_NULLABLE` on the result |
| parameter | `c_const`                    | `const` pointee                         |
| parameter | `c_owned`, `c_nullable`, `c_counted_by` | `BV_OWNED`, `BV_NULLABLE`, `BV_COUNTED_BY(n)` |

For example, in `src/bv16/capi.c3`:

```c3
fn int bv16_encode(Encoder* s,
                   char* out @tag("c_counted_by", "len/4"),
                   short* amp @tag("c_const", true) @tag("c_counted_by", "len"),
                   int len) @export("bv16_encode")
```

becomes

```c
BV_DECLARE(int) bv16_encode(bv16_encode_state_t *s,
                            uint8_t *BV_COUNTED_BY(len/4) out,
                            const int16_t *BV_COUNTED_BY(len) amp,
                            int len);
```

`make abi` checks the generated headers:

- `tools/header_check.c` includes the public header and the header c3c
  itself generates for the library, so the compiler rejects any public
  function whose types differ from the C3 export (`const` is stripped first:
  C3 has no const pointees). The public header must declare exactly the
  public API of `exports.txt`.
- `gen_headers check` writes `_Static_assert`s that the C compiler lays out
  the private header's structs with the C3 sizes and offsets, and that each
  `c_len` expression equals the array's length, so a wrong tag fails.

`src/*/layout.c3` holds the original C library's layout as compile-time
checks in C3 (generated from its headers when it existed), so a struct
change that would break C callers fails to compile.

## Tests

`make check` runs, from `tests/`:

- `test_capi.c`, the only C test: the proof that the C ABI works. It is
  built from the generated headers and linked against the shared library,
  as C users are, and calls all 22 public functions. For BV16 and BV32 it
  encodes and decodes a fixed signal (four frames per call, then a
  concealed frame) with the state from `init(NULL)`, `*_new()` and
  `init()` on storage allocated with the private header's struct, and
  requires the same output from all three, with the hashes the original C
  library gave. It needs no test framework and no test data.
- The C3 unit tests (`test_*.c3`), built with the library sources.
- `bvtool_tests.sh` with the C3 `bvtool` (`bvtool.c3`).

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
