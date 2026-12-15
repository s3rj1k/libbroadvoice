#!/bin/sh
#
# broadvoice - a library for the BroadVoice 16 and 32 codecs
#
# bvtool_tests.sh - consistency tests driven through bvtool, run by
#                   "make check"
#
# All data is generated at test time. The checks compare runs that differ
# only in a public setting which must not change the result:
#
#   - frames passed per library call
#   - state from init(NULL), new() or init() on caller storage
#   - G.192 vs packed bitstream format
#   - frame loss requested on decode vs G.192 erasure frames in the stream
#   - repeat runs (determinism)
#
# It also tests "bvtool compare", the exact/tolerant file comparison used to
# check public API output when library internals change.
#
# plus sanity checks on output sizes, and the Broadcom reference vectors when
# they are present.
#
# This program is free software; you can redistribute it and/or modify
# it under the terms of the GNU General Public License version 2, as
# published by the Free Software Foundation.
#
# This program is distributed in the hope that it will be useful,
# but WITHOUT ANY WARRANTY; without even the implied warranty of
# MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
# GNU General Public License for more details.
#
# You should have received a copy of the GNU General Public License
# along with this program; if not, write to the Free Software
# Foundation, Inc., 675 Mass Ave, Cambridge, MA 02139, USA.

BVTOOL=${BVTOOL:-./bvtool}
TEST_DATA_DIR=${BROADVOICE_TEST_DATA_DIR:-${TEST_DATA_DIR:-}}

WORK=$(mktemp -d "${TMPDIR:-/tmp}/bvtool_tests.XXXXXX") || exit 99
trap 'rm -rf "$WORK"' EXIT INT TERM

failures=0
checks=0

fail()
{
    echo "FAIL: $*"
    failures=$((failures + 1))
}

run()
{
    "$BVTOOL" "$@" -q || { fail "bvtool $*"; return 1; }
}

same()
{
    checks=$((checks + 1))
    if cmp -s "$1" "$2"; then
        echo "ok: $3"
    else
        fail "$3 ($1 vs $2 differ)"
    fi
}

size_is()
{
    checks=$((checks + 1))
    actual=$(wc -c < "$1" | tr -d ' ')
    if [ "$actual" -eq "$2" ]; then
        echo "ok: $3"
    else
        fail "$3 ($1 is $actual bytes, expected $2)"
    fi
}

# Bad options must be rejected
checks=$((checks + 1))
if "$BVTOOL" encode --codec 24 /dev/null "$WORK/x" 2>/dev/null; then
    fail "invalid --codec was accepted"
else
    echo "ok: invalid options are rejected"
fi

# expect STATUS DESCRIPTION -- bvtool ARGS...: check bvtool's exit status
expect()
{
    want=$1
    desc=$2
    shift 3
    checks=$((checks + 1))
    "$BVTOOL" "$@" -q
    got=$?
    if [ $got -eq $want ]; then
        echo "ok: $desc"
    else
        fail "$desc (exit status $got, expected $want)"
    fi
}

# compare: exact and tolerant matching of PCM and bytes
C="$WORK/compare"
mkdir -p "$C"
run gen --signal sine --amplitude 8000 --samples 8000 "$C/a.raw"
run gen --signal sine --amplitude 8001 --samples 8000 "$C/b.raw"
run gen --signal sine --amplitude 8000 --samples 7999 "$C/short.raw"
cp "$C/a.raw" "$C/a_copy.raw"
expect 0 "compare: identical PCM matches" -- compare "$C/a.raw" "$C/a_copy.raw"
expect 1 "compare: different PCM fails by default" -- compare "$C/a.raw" "$C/b.raw"
expect 0 "compare: --max-diff 2 accepts a 1 LSB amplitude change" -- compare --max-diff 2 "$C/a.raw" "$C/b.raw"
expect 1 "compare: --max-diff 0 rejects it" -- compare --max-diff 0 "$C/a.raw" "$C/b.raw"
expect 0 "compare: --min-snr 60 accepts it" -- compare --min-snr 60 "$C/a.raw" "$C/b.raw"
expect 1 "compare: --min-snr 100 rejects it" -- compare --min-snr 100 "$C/a.raw" "$C/b.raw"
expect 1 "compare: length mismatch fails even with tolerance" -- compare --max-diff 65535 "$C/a.raw" "$C/short.raw"
printf 'ab' > "$C/two.bin"
printf 'abc' > "$C/three.bin"
expect 1 "compare: an odd trailing byte makes PCM lengths differ" -- compare --max-diff 65535 "$C/two.bin" "$C/three.bin"
expect 1 "compare: an odd trailing byte makes byte lengths differ" -- compare --type bytes "$C/two.bin" "$C/three.bin"
expect 0 "compare: identical bytes match" -- compare --type bytes "$C/a.raw" "$C/a_copy.raw"
expect 1 "compare: different bytes fail" -- compare --type bytes "$C/a.raw" "$C/b.raw"
expect 2 "compare: tolerance with --type bytes is an error" -- compare --type bytes --max-diff 1 "$C/a.raw" "$C/b.raw"
expect 2 "compare: missing file is an error" -- compare "$C/a.raw" "$C/missing.raw"

for codec in 16 32; do
    if [ $codec = 16 ]; then frame_len=40; frame_bytes=10; else frame_len=80; frame_bytes=20; fi
    frames=101          # deliberately not a multiple of any batch size below
    samples=$((frames * frame_len))
    W="$WORK/bv$codec"
    mkdir -p "$W"

    for signal in silence sine sweep noise square impulses voiced; do
        in="$W/$signal.raw"
        run gen --codec $codec --signal $signal --samples $samples --freq 150 --freq2 2500 --amplitude 20000 "$in" || continue
        size_is "$in" $((samples * 2)) "BV$codec $signal: generated length"

        # Reference: one frame per call, library-allocated state, G.192
        run encode --codec $codec "$in" "$W/$signal.ref.bit" || continue
        run decode --codec $codec "$W/$signal.ref.bit" "$W/$signal.ref.out" || continue
        size_is "$W/$signal.ref.bit" $((frames * (2 + 8 * frame_bytes) * 2)) "BV$codec $signal: G.192 bitstream length"
        size_is "$W/$signal.ref.out" $((samples * 2)) "BV$codec $signal: decoded length"

        # Determinism
        run encode --codec $codec "$in" "$W/$signal.again.bit"
        same "$W/$signal.ref.bit" "$W/$signal.again.bit" "BV$codec $signal: encoding is repeatable"
        run decode --codec $codec "$W/$signal.again.bit" "$W/$signal.again.out"
        expect 0 "BV$codec $signal: decoding is repeatable (bvtool compare)" -- compare "$W/$signal.ref.out" "$W/$signal.again.out"

        # Frames per call must not matter
        for k in 2 7 64; do
            run encode --codec $codec --frames-per-call $k "$in" "$W/$signal.k$k.bit"
            same "$W/$signal.ref.bit" "$W/$signal.k$k.bit" "BV$codec $signal: encode with $k frames per call"
            run decode --codec $codec --frames-per-call $k "$W/$signal.ref.bit" "$W/$signal.k$k.out"
            same "$W/$signal.ref.out" "$W/$signal.k$k.out" "BV$codec $signal: decode with $k frames per call"
        done

        # How the state is obtained must not matter
        for state in caller new; do
            run encode --codec $codec --state $state "$in" "$W/$signal.$state.bit"
            same "$W/$signal.ref.bit" "$W/$signal.$state.bit" "BV$codec $signal: encode with --state $state"
            run decode --codec $codec --state $state "$W/$signal.ref.bit" "$W/$signal.$state.out"
            same "$W/$signal.ref.out" "$W/$signal.$state.out" "BV$codec $signal: decode with --state $state"
        done

        # Packed and G.192 carry the same bits
        run encode --codec $codec --format packed "$in" "$W/$signal.packed"
        size_is "$W/$signal.packed" $((frames * frame_bytes)) "BV$codec $signal: packed bitstream length"
        run decode --codec $codec --format packed "$W/$signal.packed" "$W/$signal.packed.out"
        same "$W/$signal.ref.out" "$W/$signal.packed.out" "BV$codec $signal: packed decodes like G.192"

        # Frame loss: concealment requested on decode must equal erasure
        # frames in the stream, for every way of choosing lost frames
        for loss in "--loss 1,5,20-24,101" "--loss-every 6" "--loss-rate 0.2 --seed 7"; do
            tag=$(echo "$loss" | tr -c 'a-z0-9' '_')
            run encode --codec $codec $loss "$in" "$W/$signal.$tag.bit"
            run decode --codec $codec "$W/$signal.$tag.bit" "$W/$signal.$tag.erased.out"
            run decode --codec $codec $loss "$W/$signal.ref.bit" "$W/$signal.$tag.lost.out"
            same "$W/$signal.$tag.erased.out" "$W/$signal.$tag.lost.out" "BV$codec $signal: $loss as erasures vs on decode"
            size_is "$W/$signal.$tag.lost.out" $((samples * 2)) "BV$codec $signal: $loss keeps length"
            run decode --codec $codec --frames-per-call 7 $loss "$W/$signal.ref.bit" "$W/$signal.$tag.lost7.out"
            same "$W/$signal.$tag.lost.out" "$W/$signal.$tag.lost7.out" "BV$codec $signal: $loss with 7 frames per call"
        done
    done

    # A partial final frame is padded to a whole frame
    run gen --codec $codec --signal sine --samples $((frame_len * 3 + 1)) "$W/partial.raw"
    run encode --codec $codec --format packed "$W/partial.raw" "$W/partial.packed"
    size_is "$W/partial.packed" $((4 * frame_bytes)) "BV$codec: partial final frame is padded"

    # Broadcom reference vectors, if present
    if [ -n "$TEST_DATA_DIR" ] && [ -f "$TEST_DATA_DIR/bv$codec/tv.raw" ]; then
        V="$TEST_DATA_DIR/bv$codec"
        run encode --codec $codec "$V/tv.raw" "$W/tv.bit"
        same "$V/tv.bv$codec.ref" "$W/tv.bit" "BV$codec: encodes reference vector bit-exactly"
        run decode --codec $codec "$V/tv.bv$codec.ref" "$W/tv.out"
        same "$V/tv.bv$codec.ref.raw" "$W/tv.out" "BV$codec: decodes reference vector bit-exactly"
        run decode --codec $codec "$V/tv.bfe10.bv$codec" "$W/tv.bfe.out"
        same "$V/tv.bv$codec.bfe10.ref.raw" "$W/tv.bfe.out" "BV$codec: decodes reference vector with erasures bit-exactly"
    else
        echo "skip: BV$codec reference vectors not found (run \"make -C c3 fetch-test-data\")"
    fi
done

echo "$checks checks, $failures failures"
[ $failures -eq 0 ]
