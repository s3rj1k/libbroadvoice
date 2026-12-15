#!/bin/sh
#
# compare.sh record BVTOOL [TEST_DATA_DIR] > reference.sha256
# compare.sh check BVTOOL REFERENCE [TEST_DATA_DIR]
#
# Run a set of signals and codec settings through BVTOOL and hash every
# output file: the generated signals, the encoded bitstreams and the decoded
# audio. "record" prints the hashes; "check" requires them to equal those in
# REFERENCE, so the output stays byte-identical to the library that recorded
# it (tools/reference.sha256: the C library, which the C3 library replaced).
#
# With TEST_DATA_DIR, the Broadcom reference vectors are run too; without
# it, "check" skips the vector cases of REFERENCE.
#
usage()
{
    echo "usage: compare.sh record BVTOOL [TEST_DATA_DIR]" >&2
    echo "       compare.sh check BVTOOL REFERENCE [TEST_DATA_DIR]" >&2
    exit 2
}

MODE=$1
TOOL=$2
case "$MODE" in
    record) [ $# -ge 2 ] || usage; VECTORS=$3 ;;
    check) [ $# -ge 3 ] || usage; REFERENCE=$3; VECTORS=$4 ;;
    *) usage ;;
esac
[ -n "$VECTORS" ] && [ ! -f "$VECTORS/bv16/tv.raw" ] && VECTORS=

WORK=$(mktemp -d "${TMPDIR:-/tmp}/bv_compare.XXXXXX") || exit 2
trap 'rm -rf "$WORK"' EXIT INT TERM
HASHES="$WORK/hashes"
: > "$HASHES"
failures=0

run()
{
    # run NAME ARGS... : run bvtool with ARGS, writing $WORK/NAME, and hash it
    name=$1
    shift
    if ! "$TOOL" "$@" "$WORK/$name" -q; then
        echo "bvtool failed: $*" >&2
        failures=$((failures + 1))
        return
    fi
    echo "$(sha256sum < "$WORK/$name" | cut -d' ' -f1)  $name" >> "$HASHES"
}

for codec in 16 32; do
    for signal in silence sine sweep noise square impulses voiced; do
        gen="bv$codec.$signal.gen"
        run "$gen" gen --codec $codec --signal $signal --duration 2 --freq 150 --freq2 2500 --amplitude 20000 --seed 5
        in="$WORK/$gen"
        for k in 1 7; do
            for fmt in g192 packed; do
                for state in alloc new caller; do
                    tag="bv$codec.$signal.k$k.$fmt.$state"
                    run "$tag.enc" encode --codec $codec --frames-per-call $k --format $fmt --state $state "$in"
                    run "$tag.dec" decode --codec $codec --frames-per-call $k --format $fmt --state $state "$WORK/$tag.enc"
                done
            done
        done
        for loss in "--loss 1,5,20-24,101" "--loss-every 6" "--loss-rate 0.2 --seed 7"; do
            tag="bv$codec.$signal.loss$(echo "$loss" | tr -c 'a-z0-9' '_')"
            run "$tag.enc" encode --codec $codec $loss "$in"
            run "$tag.dec" decode --codec $codec "$WORK/$tag.enc"
            run "$tag.plc" decode --codec $codec $loss "$WORK/bv$codec.$signal.k1.g192.alloc.enc"
        done
    done
    if [ -n "$VECTORS" ]; then
        V="$VECTORS/bv$codec"
        run "vector$codec.enc" encode --codec $codec "$V/tv.raw"
        run "vector$codec.dec" decode --codec $codec "$V/tv.bv$codec.ref"
        run "vector$codec.bfe" decode --codec $codec "$V/tv.bfe10.bv$codec"
    fi
done

if [ "$MODE" = record ]; then
    cat "$HASHES"
    [ $failures -eq 0 ]
    exit
fi

# check: every case of REFERENCE, and nothing else, with the same hash
expected="$WORK/expected"
if [ -n "$VECTORS" ]; then
    cp "$REFERENCE" "$expected"
else
    grep -v '  vector' "$REFERENCE" > "$expected"
    echo "compare: no reference vectors, skipping the vector cases" >&2
fi
diffs=$(sort -k2 "$expected" | join -1 2 -2 2 -a 1 -a 2 -e missing -o 0,1.1,2.1 - "$(sort -k2 "$HASHES" > "$WORK/actual"; echo "$WORK/actual")" \
    | awk '$2 != $3 { print "DIFFERENT: " $1 ($2 == "missing" ? " (not in the reference)" : $3 == "missing" ? " (not produced)" : ""); n++ } END { exit n > 0 }')
status=$?
[ -n "$diffs" ] && echo "$diffs"
echo "compare: $(wc -l < "$expected") cases, $(printf '%s' "$diffs" | grep -c DIFFERENT) different"
[ $status -eq 0 ] && [ $failures -eq 0 ]
