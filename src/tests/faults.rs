//! Ported from the C library's tests/test_faults.c: the guards against
//! ill-conditioned input, corrupted state and hostile bitstreams. (Its
//! allocation failure tests are C API tests: tests/abi_test.c.)

use crate::bitpack32::{bitpack, Bv32BitStream};
use crate::floating::bv16::{bv16gaindec, bv16gainquan, bv16lspquan};
use crate::floating::bv32::bv32decoder::Bv32DecodeState;
use crate::floating::bv32::{bv32gaindec, bv32gainquan, bv32lspquan};
use crate::floating::common::a2lsp::a2lsp;
use crate::floating::common::bvcommon::{DLSPMIN, LPCO, LSPMAX, LSPMIN};
use crate::floating::common::levdur::levinson;
use crate::floating::common::stblchck::stblchck;
use crate::floating::common::stblzlsp::stblz_lsp;
use crate::floating::common::typedef::Float;
use core::f64::consts::PI;

fn close(a: Float, b: Float, eps: Float) -> bool {
    (a - b).abs() <= eps
}

/*- Levinson-Durbin recursion ----------------------------------------------*/

/// An ill-conditioned autocorrelation must leave the previous frame's
/// coefficients in place rather than produce an unstable filter
fn check_levinson_keeps_old(r: &[Float; LPCO + 1]) {
    let old: [Float; LPCO + 1] =
        core::array::from_fn(|i| if i == 0 { 1.0 } else { 0.1 * i as Float });
    let (mut a, mut old_a) = ([-99.0; LPCO + 1], old);
    levinson(r, &mut a, &mut old_a);
    for i in 0..=LPCO {
        assert!(
            close(a[i], old[i], 1e-12),
            "a[{i}] = {}, expected the previous {}",
            a[i],
            old[i]
        );
        assert!(close(old_a[i], old[i], 1e-12), "old_a[{i}] was modified");
    }
}

fn autocorrelation(head: &[Float]) -> [Float; LPCO + 1] {
    let mut r = [0.0; LPCO + 1];
    r[..head.len()].copy_from_slice(head);
    r
}

#[test]
fn levinson_zero_energy() {
    check_levinson_keeps_old(&[0.0; LPCO + 1]);
}

#[test]
fn levinson_ill_conditioned_first_order() {
    // |r[1]| > r[0] gives a reflection coefficient beyond the unit circle
    check_levinson_keeps_old(&autocorrelation(&[1.0, 2.0]));
}

#[test]
fn levinson_ill_conditioned_later_order() {
    // Fine at order 1, but not positive definite at order 2
    check_levinson_keeps_old(&autocorrelation(&[1.0, 0.0, 2.0]));
}

#[test]
fn levinson_well_conditioned_updates_old() {
    // A first order AR process
    let r: [Float; LPCO + 1] = core::array::from_fn(|i| 0.9f64.powi(i as i32));
    let (mut a, mut old_a) = ([0.0; LPCO + 1], [0.0; LPCO + 1]);
    levinson(&r, &mut a, &mut old_a);
    assert!(close(a[0], 1.0, 1e-12));
    assert!(close(a[1], -0.9, 1e-9));
    for (i, &v) in a.iter().enumerate().skip(2) {
        assert!(close(v, 0.0, 1e-9), "a[{i}] = {v}");
    }
    assert_eq!(a, old_a, "old_a should be updated on success");
}

/*- LPC to LSP conversion --------------------------------------------------*/

fn spread_lsps() -> [Float; LPCO] {
    core::array::from_fn(|i| (i + 1) as Float / (LPCO + 1) as Float)
}

fn assert_lsps_in_range(lsp: &[Float; LPCO]) {
    for (i, &v) in lsp.iter().enumerate() {
        assert!(v.is_finite() && (0.0..=1.0).contains(&v), "lsp[{i}] = {v}");
    }
}

#[test]
fn a2lsp_non_minimum_phase_keeps_old() {
    // A predictor with a root well outside the unit circle has no valid LSPs
    let pc = [1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 4.0];
    let (mut lsp, mut old_lsp) = ([-1.0; LPCO], spread_lsps());
    a2lsp(&pc, &mut lsp, &mut old_lsp);
    assert_eq!(
        lsp, old_lsp,
        "a failed conversion should fall back to the previous LSPs"
    );
}

#[test]
fn a2lsp_roots_on_unit_circle() {
    // A(z) with all its roots on the unit circle, at angles pi/12, 2pi/12,
    // 3pi/12 and 4pi/12: the sum and difference polynomials then share
    // roots. The root search must step past a shared root rather than
    // finding it twice or getting stuck on it.
    let mut pc = [0.0; LPCO + 1];
    pc[0] = 1.0;
    let mut order = 0;
    for k in 1..=LPCO / 2 {
        // Multiply by 1 - 2cos(theta)z^-1 + z^-2
        let c = -2.0 * (PI * k as Float / 12.0).cos();
        for i in (0..=order + 2).rev() {
            let mut v = if i <= order { pc[i] } else { 0.0 };
            if i >= 1 && i - 1 <= order {
                v += c * pc[i - 1];
            }
            if i >= 2 {
                v += pc[i - 2];
            }
            pc[i] = v;
        }
        order += 2;
    }
    let (mut lsp, mut old_lsp) = ([0.0; LPCO], spread_lsps());
    a2lsp(&pc, &mut lsp, &mut old_lsp);
    assert_lsps_in_range(&lsp);
}

#[test]
fn a2lsp_root_interpolation_zero_interval() {
    // After bisecting an interval, a2lsp interpolates the root linearly
    // from the values at both ends, dividing by their difference. If both
    // ends are exactly zero it must not divide by zero.
    // This predictor was found by search: its first LSP polynomial
    // evaluates to exactly 0.0, in IEEE double arithmetic without fused
    // multiply-add, at grid[1] and at grid[1] + (grid[0] - grid[1])/16,
    // which are the two ends of the final bisection interval. (The C
    // test's hexadecimal literals, as bits.)
    let pc = [
        f64::from_bits(0x3FF0_0000_0000_0000), // 0x1p+0
        f64::from_bits(0xC007_CCE2_0543_35E0), // -0x1.7cce2054335ep+1
        f64::from_bits(0x401F_E699_CBCD_2D28), // 0x1.fe699cbcd2d28p+2
        f64::from_bits(0xC02F_C006_21FE_3022), // -0x1.fc00621fe3022p+3
        f64::from_bits(0x4023_C094_E216_B000), // 0x1.3c094e216bp+3
        0.0,
        0.0,
        0.0,
        0.0,
    ];
    let (mut lsp, mut old_lsp) = ([0.0; LPCO], spread_lsps());
    a2lsp(&pc, &mut lsp, &mut old_lsp);
    assert_lsps_in_range(&lsp);
}

/*- LSP stability ----------------------------------------------------------*/

#[test]
fn stblchck_rejects_bad_vectors() {
    assert!(!stblchck(&[-0.1, 0.2, 0.3]), "negative start");
    assert!(!stblchck(&[0.1, 0.3, 0.2]), "out of order");
    assert!(stblchck(&[0.1, 0.2, 0.3]));
}

fn check_lsp_valid(lsp: &[Float; LPCO]) {
    assert!(
        lsp[0] >= LSPMIN - 1e-12,
        "lsp[0] = {} below the minimum",
        lsp[0]
    );
    assert!(
        lsp[LPCO - 1] <= LSPMAX + 1e-12,
        "lsp[{}] = {} above the maximum",
        LPCO - 1,
        lsp[LPCO - 1]
    );
    for i in 1..LPCO {
        assert!(
            lsp[i] - lsp[i - 1] >= DLSPMIN - 1e-12,
            "lsp[{}]/lsp[{i}] spacing too small",
            i - 1
        );
    }
}

#[test]
fn stblz_lsp_all_near_nyquist() {
    let mut lsp = [0.999; LPCO];
    stblz_lsp(&mut lsp);
    check_lsp_valid(&lsp);
}

#[test]
fn stblz_lsp_all_near_zero() {
    let mut lsp = [0.0; LPCO];
    stblz_lsp(&mut lsp);
    check_lsp_valid(&lsp);
}

#[test]
fn stblz_lsp_reversed() {
    let mut lsp: [Float; LPCO] = core::array::from_fn(|i| 0.9 - 0.1 * i as Float);
    stblz_lsp(&mut lsp);
    check_lsp_valid(&lsp);
}

/*- Gain decoding ----------------------------------------------------------*/

const MAX_LGPORDER: usize = 16;

/// Previous gains far outside the limit table must be clamped to its
/// edges: prevlg[0], prevlg[1], level
const EXTREME_PREVLG: [[Float; 3]; 2] = [[200.0, -200.0, -200.0], [-200.0, 200.0, 200.0]];

#[test]
fn bv16_gaindec_extreme_history() {
    for (j, &[p0, p1, level]) in EXTREME_PREVLG.iter().enumerate() {
        for gidx in 0..16 {
            let mut lgpm = [0.0; MAX_LGPORDER];
            let mut prevlg = [p0, p1];
            let mut nggalgc = 0;
            let g = bv16gaindec::gaindec(gidx, &mut lgpm, &mut prevlg, level, &mut nggalgc);
            assert!(
                g.gain.is_finite() && g.gain >= 0.0,
                "case {j} gidx {gidx}: gain {}",
                g.gain
            );
            assert!(close(prevlg[1], p0, 1e-12), "history not shifted");
            assert!(close(prevlg[0], g.lgq, 1e-12), "history not updated");
        }
    }
}

#[test]
fn bv32_gaindec_extreme_history() {
    for (j, &[p0, p1, level]) in EXTREME_PREVLG.iter().enumerate() {
        for gidx in 0..32 {
            let mut lgpm = [0.0; MAX_LGPORDER];
            let mut prevlg = [p0, p1];
            let mut nclglim = 0;
            let (gain, _) =
                bv32gaindec::gaindec(gidx, &mut lgpm, &mut prevlg, level, &mut nclglim, 0);
            assert!(
                gain.is_finite() && gain >= 0.0,
                "case {j} gidx {gidx}: gain {gain}"
            );
        }
    }
    // Keep hitting the gain change limit: the counter must saturate
    let mut lgpm = [0.0; MAX_LGPORDER];
    let (mut nclglim, mut last) = (0, 0);
    for _ in 0..200 {
        let mut prevlg = [-30.0, -30.0];
        bv32gaindec::gaindec(31, &mut lgpm, &mut prevlg, -30.0, &mut nclglim, 0);
        assert!(nclglim >= last, "limit counter went backwards");
        last = nclglim;
    }
    assert!(nclglim > 0, "the gain change limit was never hit");
    assert!(nclglim <= 50, "the limit counter did not saturate");
}

#[test]
fn bv16_gaindec_fe_updates_predictor() {
    let before: [Float; MAX_LGPORDER] = core::array::from_fn(|i| 0.5 * i as Float);
    let mut lgpm = before;
    let lgq = bv16gaindec::gaindec_fe(7.0, &mut lgpm);
    assert!(close(lgq, 7.0, 1e-12));
    // BV16 uses an 8th order log-gain predictor; its memory shifts by one
    for i in 1..8 {
        assert!(
            close(lgpm[i], before[i - 1], 1e-12),
            "lgpm[{i}] not shifted"
        );
    }
    assert!(lgpm[0].is_finite());
}

/*- Gain quantization ------------------------------------------------------*/

/// Extreme gain history must be clamped to the edges of the limit table,
/// and the chosen index must stay inside the gain codebook
#[test]
fn gainquan_extreme_history() {
    for (j, &[p0, p1, level]) in EXTREME_PREVLG.iter().enumerate() {
        for lg in [-100.0, 0.0, 100.0] {
            let (mut lgpm, mut prevlg) = ([0.0; MAX_LGPORDER], [p0, p1]);
            let (idx, gainq) = bv16gainquan::gainquan(lg, &mut lgpm, &mut prevlg, level);
            assert!(idx < 16, "bv16 case {j}/{lg}: index {idx} out of range");
            assert!(gainq.is_finite(), "bv16 case {j}/{lg}: gain not finite");
            let (mut lgpm, mut prevlg) = ([0.0; MAX_LGPORDER], [p0, p1]);
            let (idx, gainq) = bv32gainquan::gainquan(lg, &mut lgpm, &mut prevlg, level);
            assert!(idx < 32, "bv32 case {j}/{lg}: index {idx} out of range");
            assert!(gainq.is_finite(), "bv32 case {j}/{lg}: gain not finite");
        }
    }
}

/*- LSP quantization -------------------------------------------------------*/

/// A corrupted predictor state leaves no stable codevector to choose: the
/// quantizer must fall back to a fixed index instead of failing
fn check_lspquan_garbage(bv32: bool) {
    // Ordered LSPs (so the weights stay finite), with a wildly wrong
    // predictor memory: every candidate the quantizer can build is unstable
    let lsp: [Float; LPCO] = core::array::from_fn(|i| 0.05 + 0.1 * i as Float);
    let mut lsppm = [-100.0; LPCO * 16];
    let mut lspq = [0.0; LPCO];
    let mut lspidx = [-1i16; 3];
    let stages = if bv32 {
        bv32lspquan::lspquan(&mut lspq, &mut lspidx, &lsp, &mut lsppm);
        3
    } else {
        bv16lspquan::lspquan(&mut lspq, &mut lspidx, &lsp, &mut lsppm);
        2
    };
    for (i, &idx) in lspidx[..stages].iter().enumerate() {
        assert!(idx >= 0, "lspidx[{i}] = {idx}");
    }
    for (i, q) in lspq.iter().enumerate() {
        assert!(q.is_finite(), "lspq[{i}] not finite");
    }
}

#[test]
fn bv16_lspquan_no_stable_codevector() {
    check_lspquan_garbage(false);
}

#[test]
fn bv32_lspquan_no_stable_codevector() {
    check_lspquan_garbage(true);
}

/*- Crafted BV32 bitstreams ------------------------------------------------*/

/// A stream that keeps demanding a gain jump the decoder refuses gets the
/// gain limiter "trapped": the decoder must detect that and suspend the
/// limiter for a while, so the level can converge
#[test]
fn bv32_decoder_gain_limiter_trapped() {
    let mut ds = Bv32DecodeState::new();
    let mut bs = Bv32BitStream::default();
    let mut frame = [0u8; 20];
    let mut amp = [0i16; 80];
    let mut trapped = false;
    for i in 0..200 {
        // A few quiet frames, then the maximum gain from then on
        let g = if i < 10 { 0 } else { 31 };
        bs.gidx = [g, g];
        assert_eq!(bitpack(&mut frame, &bs), 20);
        assert_eq!(ds.decode(&mut amp, &frame), 80);
        trapped |= ds.lctimer > 0;
    }
    assert!(trapped, "the gain limiter never reported a trapped state");
}
