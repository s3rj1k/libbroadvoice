//! Ported from the C library's tests/test_filters.c: the all-pole and
//! all-zero filters against a direct reference.

use crate::floating::common::allpole::apfilter;
use crate::floating::common::allzero::azfilter;
use crate::floating::common::bvcommon::LPCO;
use crate::floating::common::typedef::Float;

const ORDER: usize = LPCO;
/// Three 40 sample chunks; within the filters' limit
const LEN: usize = 120;
const CHUNK: usize = 40;

/// A stable 8th order filter: poles at radius 0.8
const A: [Float; ORDER + 1] = [1.0, -0.8, 0.32, -0.1, 0.05, -0.02, 0.01, -0.005, 0.002];

fn input() -> Vec<Float> {
    let mut seed: u32 = 777;
    (0..LEN)
        .map(|_| {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            ((seed >> 16) as i32 - 32768) as Float
        })
        .collect()
}

fn reference_allpole(x: &[Float]) -> Vec<Float> {
    let mut y = vec![0.0; x.len()];
    for n in 0..x.len() {
        y[n] = x[n];
        for i in 1..=ORDER.min(n) {
            y[n] -= A[i] * y[n - i];
        }
    }
    y
}

fn reference_allzero(x: &[Float]) -> Vec<Float> {
    (0..x.len())
        .map(|n| (0..=ORDER.min(n)).map(|i| A[i] * x[n - i]).sum())
        .collect()
}

fn assert_close(got: &[Float], want: &[Float], what: &str) {
    for (n, (g, w)) in got.iter().zip(want).enumerate() {
        assert!(
            (g - w).abs() <= 1e-9 * (1.0 + w.abs()),
            "{what}: sample {n} is {g}, expected {w}"
        );
    }
}

#[test]
fn allpole_matches_reference() {
    let x = input();
    let (mut y, mut mem) = (vec![0.0; LEN], [0.0; ORDER]);
    apfilter(&A, &x, &mut y, &mut mem, true);
    assert_close(&y, &reference_allpole(&x), "apfilter");
}

#[test]
fn allzero_matches_reference() {
    let x = input();
    let (mut y, mut mem) = (vec![0.0; LEN], [0.0; ORDER]);
    azfilter(&A, &x, &mut y, &mut mem, true);
    assert_close(&y, &reference_allzero(&x), "azfilter");
}

/// Filtering in chunks, carrying the memory, must equal filtering in one go
#[test]
fn chunked_matches_one_shot() {
    let x = input();
    let (mut y_ap, mut y_az) = (vec![0.0; LEN], vec![0.0; LEN]);
    let (mut mem_ap, mut mem_az) = ([0.0; ORDER], [0.0; ORDER]);
    for n in (0..LEN).step_by(CHUNK) {
        apfilter(
            &A,
            &x[n..n + CHUNK],
            &mut y_ap[n..n + CHUNK],
            &mut mem_ap,
            true,
        );
        azfilter(
            &A,
            &x[n..n + CHUNK],
            &mut y_az[n..n + CHUNK],
            &mut mem_az,
            true,
        );
    }
    assert_close(&y_ap, &reference_allpole(&x), "chunked apfilter");
    assert_close(&y_az, &reference_allzero(&x), "chunked azfilter");
}

/// Without update the output is the same but the memory is untouched, so
/// filtering the same chunk again gives the same result
#[test]
fn no_update_preserves_memory() {
    let x = input();
    let (mut y1, mut y2) = ([0.0; CHUNK], [0.0; CHUNK]);
    let (mut mem_ap, mut mem_az) = ([0.0; ORDER], [0.0; ORDER]);
    // Prime the memories with a first chunk
    apfilter(&A, &x[..CHUNK], &mut y1, &mut mem_ap, true);
    azfilter(&A, &x[..CHUNK], &mut y1, &mut mem_az, true);
    let (saved_ap, saved_az) = (mem_ap, mem_az);
    let next = &x[CHUNK..2 * CHUNK];

    apfilter(&A, next, &mut y1, &mut mem_ap, false);
    assert_eq!(
        mem_ap, saved_ap,
        "apfilter changed its memory without update"
    );
    apfilter(&A, next, &mut y2, &mut mem_ap, true);
    assert_close(&y1, &y2, "apfilter without and with update");

    azfilter(&A, next, &mut y1, &mut mem_az, false);
    assert_eq!(
        mem_az, saved_az,
        "azfilter changed its memory without update"
    );
    azfilter(&A, next, &mut y2, &mut mem_az, true);
    assert_close(&y1, &y2, "azfilter without and with update");
}

/// Filtering zero samples must leave the filter memory as it was
#[test]
fn zero_length_keeps_memory() {
    let saved: [Float; ORDER] = core::array::from_fn(|i| (i + 1) as Float);
    let (mut mem_ap, mut mem_az) = (saved, saved);
    apfilter(&A, &[], &mut [], &mut mem_ap, true);
    assert_eq!(
        mem_ap, saved,
        "apfilter changed its memory when filtering 0 samples"
    );
    azfilter(&A, &[], &mut [], &mut mem_az, true);
    assert_eq!(
        mem_az, saved,
        "azfilter changed its memory when filtering 0 samples"
    );
}
