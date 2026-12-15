#!/bin/sh
#
# compare.sh C_BVTOOL C3_BVTOOL [TEST_DATA_DIR]
#
# Run the same signals and codec settings through bvtool linked against the
# C library and against the C3 library, and require byte-identical encoded
# bitstreams and decoded audio for every case.
#
C=$1
C3=$2
VECTORS=$3
WORK=$(mktemp -d "${TMPDIR:-/tmp}/bv_compare.XXXXXX") || exit 2
trap 'rm -rf "$WORK"' EXIT INT TERM

cases=0
diffs=0

same()
{
    cases=$((cases + 1))
    if ! cmp -s "$1" "$2"; then
        echo "DIFFERENT: $3"
        diffs=$((diffs + 1))
    fi
}

both()
{
    # both NAME ARGS... : run each bvtool with ARGS, output paths get suffixes
    name=$1
    shift
    "$C" "$@" "$WORK/$name.c" -q || { echo "C bvtool failed: $*"; diffs=$((diffs + 1)); return; }
    "$C3" "$@" "$WORK/$name.c3" -q || { echo "C3 bvtool failed: $*"; diffs=$((diffs + 1)); return; }
    same "$WORK/$name.c" "$WORK/$name.c3" "$name"
}

for codec in 16 32; do
    for signal in silence sine sweep noise square impulses voiced; do
        in="$WORK/$codec.$signal.raw"
        "$C" gen -q --codec $codec --signal $signal --duration 2 --freq 150 --freq2 2500 --amplitude 20000 "$in"
        both "bv$codec.$signal.gen" gen --codec $codec --signal $signal --duration 2 --freq 150 --freq2 2500 --amplitude 20000 --seed 5
        for k in 1 7; do
            for fmt in g192 packed; do
                for state in alloc new caller; do
                    tag="bv$codec.$signal.k$k.$fmt.$state"
                    both "$tag.enc" encode --codec $codec --frames-per-call $k --format $fmt --state $state "$in"
                    both "$tag.dec" decode --codec $codec --frames-per-call $k --format $fmt --state $state "$WORK/$tag.enc.c"
                done
            done
        done
        for loss in "--loss 1,5,20-24,101" "--loss-every 6" "--loss-rate 0.2 --seed 7"; do
            tag="bv$codec.$signal.loss$(echo "$loss" | tr -c 'a-z0-9' '_')"
            both "$tag.enc" encode --codec $codec $loss "$in"
            both "$tag.dec" decode --codec $codec "$WORK/$tag.enc.c"
            both "$tag.plc" decode --codec $codec $loss "$WORK/bv$codec.$signal.k1.g192.alloc.enc.c"
        done
    done
    if [ -n "$VECTORS" ] && [ -f "$VECTORS/bv$codec/tv.raw" ]; then
        V="$VECTORS/bv$codec"
        both "vector$codec.enc" encode --codec $codec "$V/tv.raw"
        both "vector$codec.dec" decode --codec $codec "$V/tv.bv$codec.ref"
        both "vector$codec.bfe" decode --codec $codec "$V/tv.bfe10.bv$codec"
    fi
done

echo "compare: $cases cases, $diffs different"
[ $diffs -eq 0 ]
