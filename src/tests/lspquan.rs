//! Ported from the C library's tests/test_lspquan.c: the LSP quantizers
//! with coincident LSPs, which make some of their weights infinite.

use crate::floating::bv16::bv16lspquan;
use crate::floating::bv32::bv32lspquan;
use crate::floating::common::bvcommon::LPCO;
use crate::floating::common::typedef::Float;

const LSPPORDER_MAX: usize = 8;
const IDX_SENTINEL: i16 = -12345;

/// One adjacent pair of LSPs (`Some(k)`: lsp[k] == lsp[k + 1]), or all of
/// them (`None`), made coincident
fn coincident_lsps(bv32: bool, dup: Option<usize>) {
    // Codebook sizes from the bit allocation in bitpack16.rs/bitpack32.rs;
    // BV16 stage 2 carries a sign bit, so its index covers half the codebook
    let sizes: &[i16] = if bv32 { &[128, 32, 32] } else { &[128, 128] };
    let what = format!("BV{}, {dup:?}", if bv32 { 32 } else { 16 });
    // A normal, evenly spread LSP vector...
    let mut lsp: [Float; LPCO] = core::array::from_fn(|i| (i + 1) as Float / (LPCO + 1) as Float);
    // ...with one adjacent pair (or everything) made coincident
    match dup {
        None => lsp = [0.5; LPCO],
        Some(k) => lsp[k + 1] = lsp[k],
    }
    let mut lsppm = [0.0; LPCO * LSPPORDER_MAX];
    let mut lspq = [0.0; LPCO];
    // A sentinel exposes an index that was never written
    let mut lspidx = [IDX_SENTINEL; 3];
    if bv32 {
        bv32lspquan::lspquan(&mut lspq, &mut lspidx, &lsp, &mut lsppm);
    } else {
        bv16lspquan::lspquan(&mut lspq, &mut lspidx, &lsp, &mut lsppm);
    }
    for (i, &size) in sizes.iter().enumerate() {
        assert_ne!(
            lspidx[i], IDX_SENTINEL,
            "{what}: stage {i} chose no codevector"
        );
        assert!(
            (0..size).contains(&lspidx[i]),
            "{what}: stage {i} index {} outside [0, {size})",
            lspidx[i]
        );
    }
    for (i, q) in lspq.iter().enumerate() {
        assert!(q.is_finite(), "{what}: quantized lsp[{i}] is not finite");
    }
}

#[test]
fn coincident_lsps_bv16() {
    for dup in (0..LPCO - 1).map(Some).chain([None]) {
        coincident_lsps(false, dup);
    }
}

#[test]
fn coincident_lsps_bv32() {
    for dup in (0..LPCO - 1).map(Some).chain([None]) {
        coincident_lsps(true, dup);
    }
}
