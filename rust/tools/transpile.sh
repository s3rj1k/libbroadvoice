#!/bin/sh
#
# broadvoice - transpile the C library to Rust with c2rust
#
# transpile.sh OUTDIR
#
# Run in the toolchain image (tools/Dockerfile), from rust/:
#
#   docker build -t bv-rust -f tools/Dockerfile tools
#   docker run --rm -v "$PWD/..":/src:ro -v /tmp/out:/out bv-rust \
#       sh /src/rust/tools/transpile.sh /out
#
# It configures and builds the C library in a copy of the tree under bear,
# to record how each file is compiled (compile_commands.json), drops the
# optimization, warning and machine flags (c2rust wants them gone; they do
# not change the C semantics), and transpiles every library file into a
# Cargo crate in OUTDIR/rust. rust/src was made from that output: the
# crate root is rust/src/lib.rs without the "src" module wrapper, the
# nightly feature line (raw_ref_op, stable since Rust 1.82) and the
# toolchain pin.
#
set -e
OUT=${1:?usage: transpile.sh OUTDIR}
WORK=$(mktemp -d)
cp -a /src/. "$WORK"
cd "$WORK"
./autogen.sh >/dev/null 2>&1
./configure --quiet
bear -- make -C src -j"$(nproc)" >/dev/null
python3 - <<'PY'
import json
db = json.load(open('compile_commands.json'))
drop = lambda a: a.startswith(('-O', '-m', '-W')) or a in ('-ffast-math', '-g')
for e in db:
    e['arguments'] = [a for a in e['arguments'] if not drop(a)]
json.dump(db, open('compile_commands.json', 'w'), indent=1)
PY
c2rust transpile --emit-build-files --fail-on-error --translate-const-macros conservative \
    -o "$OUT/rust" compile_commands.json
