// broadvoice - a library for the BroadVoice 16 and 32 codecs
//
// test_faults.c3 - error handling paths that valid input cannot trigger
//
// This program is free software; you can redistribute it and/or modify
// it under the terms of the GNU Lesser General Public License version 2.1,
// as published by the Free Software Foundation.
//
// This program is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
// GNU Lesser General Public License for more details.
//
// You should have received a copy of the GNU Lesser General Public
// License along with this program; if not, write to the Free Software
// Foundation, Inc., 675 Mass Ave, Cambridge, MA 02139, USA.

// - Allocation failure: the test program defines malloc(), which the
//   library's calls resolve to. It forwards to glibc unless armed to fail.
// - Numerical fallbacks: the DSP routines are called directly with
//   degenerate input. The tests of the codec-specific ones are part of the
//   codec's module, where its private functions are visible.

// ---- Allocation failure -----------------------------------------------------

module bvtest::alloc_faults;
import broadvoice, broadvoice::bv16, broadvoice::bv32;

extern fn void* libc_malloc(usz size) @cname("__libc_malloc");

int fail_mallocs;

fn void* hooked_malloc(usz size) @export("malloc")
{
    if (fail_mallocs > 0)
    {
        fail_mallocs--;
        return null;
    }
    return libc_malloc(size);
}

<*
 Run #call with the next malloc() failing, and check that it did call it.
*>
macro @failing_malloc(#call)
{
    fail_mallocs = 1;
    var result = #call;
    test::@check(fail_mallocs == 0, "allocation did not go through the malloc hook");
    fail_mallocs = 0;
    return result;
}

fn void new_out_of_memory() @test
{
    test::@check(@catch(@failing_malloc(bv16::new_encoder())) == broadvoice::OUT_OF_MEMORY);
    test::@check(@catch(@failing_malloc(bv16::new_decoder())) == broadvoice::OUT_OF_MEMORY);
    test::@check(@catch(@failing_malloc(bv32::new_encoder())) == broadvoice::OUT_OF_MEMORY);
    test::@check(@catch(@failing_malloc(bv32::new_decoder())) == broadvoice::OUT_OF_MEMORY);
}

// The C API: init(NULL) and new() return NULL
fn void capi_out_of_memory() @test
{
    test::@check(@failing_malloc(bv16::bv16_encode_init(null)) == null);
    test::@check(@failing_malloc(bv16::bv16_decode_init(null)) == null);
    test::@check(@failing_malloc(bv32::bv32_encode_init(null)) == null);
    test::@check(@failing_malloc(bv32::bv32_decode_init(null)) == null);
    test::@check(@failing_malloc(bv16::bv16_encode_new()) == null);
    test::@check(@failing_malloc(bv16::bv16_decode_new()) == null);
    test::@check(@failing_malloc(bv32::bv32_encode_new()) == null);
    test::@check(@failing_malloc(bv32::bv32_decode_new()) == null);
}

// ---- Shared DSP routines ----------------------------------------------------

module broadvoice;
import std::math;

// An ill-conditioned autocorrelation must leave the previous frame's
// coefficients in place rather than produce an unstable filter.
fn void check_levinson_keeps_old(Float[] r) @local
{
    Float[LPCO + 1] a;
    Float[LPCO + 1] old_a;
    Float[LPCO + 1] before;
    foreach (i, &v : before) *v = i == 0 ? 1.0 : 0.1 * i;
    old_a = before;
    a[..] = -99.0;
    levinson(r, &a, &old_a);
    test::@check(a == before, "a should fall back to the previous coefficients");
    test::@check(old_a == before, "the previous coefficients were modified");
}

fn void levinson_zero_energy() @test
{
    Float[LPCO + 1] r;
    check_levinson_keeps_old(&r);
}

fn void levinson_ill_conditioned_first_order() @test
{
    // |r[1]| > r[0] gives a reflection coefficient beyond the unit circle
    Float[LPCO + 1] r = { [0] = 1.0, [1] = 2.0 };
    check_levinson_keeps_old(&r);
}

fn void levinson_ill_conditioned_later_order() @test
{
    // Fine at order 1, but not positive definite at order 2
    Float[LPCO + 1] r = { [0] = 1.0, [2] = 2.0 };
    check_levinson_keeps_old(&r);
}

fn void levinson_well_conditioned_updates_old() @test
{
    Float[LPCO + 1] r;
    Float[LPCO + 1] a;
    Float[LPCO + 1] old_a;
    foreach (i, &v : r) *v = math::pow(0.9, (Float)i);      // first order AR process
    levinson(&r, &a, &old_a);
    test::eq_approx(a[0], 1.0, places: 12);
    test::eq_approx(a[1], -0.9, places: 9);
    for (int i = 2; i <= LPCO; i++) test::@check(math::abs(a[i]) < 1e-9, "a[%d] = %f", i, a[i]);
    test::@check(a == old_a, "old_a should be updated on success");
}

fn Float[LPCO] spread_lsps() @local
{
    Float[LPCO] lsp;
    foreach (i, &v : lsp) *v = (Float)(i + 1) / (LPCO + 1);
    return lsp;
}

fn void check_lsps_in_range(Float[] lsp) @local
{
    foreach (i, v : lsp) test::@check(math::is_finite(v) && v >= 0.0 && v <= 1.0, "lsp[%d] = %f", i, v);
}

fn void a2lsp_non_minimum_phase_keeps_old() @test
{
    // A predictor with a root well outside the unit circle has no valid LSPs
    Float[LPCO + 1] pc = { 1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 4.0 };
    Float[LPCO] lsp;
    Float[LPCO] old_lsp = spread_lsps();
    lsp[..] = -1.0;
    a2lsp(&pc, &lsp, &old_lsp);
    test::@check(lsp == old_lsp, "failed conversion should fall back to the previous LSPs");
}

fn void a2lsp_roots_on_unit_circle() @test
{
    // A(z) with all its roots on the unit circle, at angles pi/12, 2pi/12,
    // 3pi/12 and 4pi/12: the sum and difference polynomials then share
    // roots. The root search must step past a shared root rather than
    // finding it twice or getting stuck on it.
    Float[LPCO + 1] pc = { [0] = 1.0 };
    int order = 0;
    for (int k = 1; k <= LPCO / 2; k++)
    {
        // Multiply by 1 - 2cos(theta)z^-1 + z^-2
        Float c = -2.0 * math::cos(math::PI * k / 12.0);
        for (int i = order + 2; i >= 0; i--)
        {
            Float v = i <= order ? pc[i] : 0.0;
            if (i >= 1 && i - 1 <= order) v += c * pc[i - 1];
            if (i >= 2) v += pc[i - 2];
            pc[i] = v;
        }
        order += 2;
    }
    Float[LPCO] lsp;
    Float[LPCO] old_lsp = spread_lsps();
    a2lsp(&pc, &lsp, &old_lsp);
    check_lsps_in_range(&lsp);
}

fn void a2lsp_root_interpolation_zero_interval() @test
{
    // After bisecting an interval, a2lsp interpolates the root linearly from
    // the values at both ends, dividing by their difference. If both ends are
    // exactly zero it must not divide by zero.
    //
    // This predictor was found by search: its first LSP polynomial evaluates
    // to exactly 0.0, in IEEE double arithmetic without fused multiply-add, at
    // GRID[1] and at GRID[1] + (GRID[0] - GRID[1])/16, which are the two ends
    // of the final bisection interval. With other floating point behaviour
    // the test still runs, but may not reach that guard.
    Float[LPCO + 1] pc = {
        0x1p+0, -0x1.7cce2054335ep+1, 0x1.fe699cbcd2d28p+2, -0x1.fc00621fe3022p+3, 0x1.3c094e216bp+3,
        0.0, 0.0, 0.0, 0.0
    };
    Float[LPCO] lsp;
    Float[LPCO] old_lsp = spread_lsps();
    a2lsp(&pc, &lsp, &old_lsp);
    check_lsps_in_range(&lsp);
}

fn void stblchck_rejects_bad_vectors() @test
{
    Float[3] negative_start = { -0.1, 0.2, 0.3 };
    Float[3] out_of_order = { 0.1, 0.3, 0.2 };
    Float[3] ordered = { 0.1, 0.2, 0.3 };
    test::eq(stblchck(&negative_start), false);
    test::eq(stblchck(&out_of_order), false);
    test::eq(stblchck(&ordered), true);
}

fn void check_lsp_valid(Float[] lsp) @local
{
    test::@check(lsp[0] >= LSPMIN - 1e-12, "lsp[0] = %f below minimum", lsp[0]);
    test::@check(lsp[^1] <= LSPMAX + 1e-12, "lsp[%d] = %f above maximum", lsp.len - 1, lsp[^1]);
    for (int i = 1; i < lsp.len; i++)
    {
        test::@check(lsp[i] - lsp[i - 1] >= DLSPMIN - 1e-12, "lsp[%d]/lsp[%d] spacing too small", i - 1, i);
    }
}

fn void stblz_lsp_all_near_nyquist() @test
{
    Float[LPCO] lsp;
    lsp[..] = 0.999;
    stblz_lsp(&lsp);
    check_lsp_valid(&lsp);
}

fn void stblz_lsp_all_near_zero() @test
{
    Float[LPCO] lsp;
    stblz_lsp(&lsp);
    check_lsp_valid(&lsp);
}

fn void stblz_lsp_reversed() @test
{
    Float[LPCO] lsp;
    foreach (i, &v : lsp) *v = 0.9 - 0.1 * i;
    stblz_lsp(&lsp);
    check_lsp_valid(&lsp);
}

// ---- BV16 -------------------------------------------------------------------

module broadvoice::bv16;
import std::math;
import bvtest::faults_support;

fn void gaindec_extreme_history() @test
{
    foreach (j, h : faults_support::EXTREME_HISTORY)
    {
        for (int gidx = 0; gidx < 16; gidx++)
        {
            Float[LGPORDER] lgpm;
            Float[2] prevlg = { h[0], h[1] };
            Float lgq;
            Float lg_el;
            short nggalgc;
            Float gain = gaindec(&lgq, gidx, &lgpm, &prevlg, h[2], &nggalgc, &lg_el);
            test::@check(math::is_finite(gain) && gain >= 0.0, "case %d gidx %d: gain %f", j, gidx, gain);
            test::@check(prevlg[1] == h[0], "history not shifted");
            test::@check(prevlg[0] == lgq, "history not updated");
        }
    }
}

fn void gaindec_fe_updates_predictor() @test
{
    Float[LGPORDER] lgpm;
    foreach (i, &v : lgpm) *v = 0.5 * i;
    Float[LGPORDER] before = lgpm;
    test::eq(gaindec_fe(7.0, &lgpm), 7.0);
    // The memory of the 8th order log-gain predictor shifts by one
    for (int i = 1; i < LGPORDER; i++) test::@check(lgpm[i] == before[i - 1], "lgpm[%d] not shifted", i);
    test::@check(math::is_finite(lgpm[0]));
}

// Extreme gain history must be clamped to the edges of the limit table, and
// the chosen index must stay inside the gain codebook.
fn void gainquan_extreme_history() @test
{
    foreach (j, h : faults_support::EXTREME_HISTORY)
    {
        foreach (k, lg : faults_support::EXTREME_LOG_GAINS)
        {
            Float[LGPORDER] lgpm;
            Float[2] prevlg = { h[0], h[1] };
            Float gainq;
            int idx = gainquan(&gainq, lg, &lgpm, &prevlg, h[2]);
            test::@check(idx >= 0 && idx < 16, "case %d/%d: index %d out of range", j, k, idx);
            test::@check(math::is_finite(gainq), "case %d/%d: gain not finite", j, k);
        }
    }
}

// A corrupted predictor state leaves no stable codevector to choose. The
// quantizer must fall back to a fixed index instead of failing.
fn void lspquan_no_stable_codevector() @test
{
    Float[LPCO] lsp = faults_support::ordered_lsps();
    Float[LPCO] lspq;
    Float[LPCO * LSPPORDER] lsppm;
    lsppm[..] = -100.0;
    short[2] lspidx = { -1, -1 };
    lspquan(&lspq, &lspidx, &lsp, &lsppm);
    foreach (i, idx : lspidx) test::@check(idx >= 0, "lspidx[%d] = %d", i, idx);
    foreach (i, v : lspq) test::@check(math::is_finite(v), "lspq[%d] not finite", i);
}

// ---- BV32 -------------------------------------------------------------------

module broadvoice::bv32;
import std::math;
import bvtest::faults_support;

fn void gaindec_extreme_history() @test
{
    foreach (j, h : faults_support::EXTREME_HISTORY)
    {
        for (int gidx = 0; gidx < 32; gidx++)
        {
            Float[LGPORDER] lgpm;
            Float[2] prevlg = { h[0], h[1] };
            Float lgq;
            short nclglim;
            Float gain = gaindec(&lgq, gidx, &lgpm, &prevlg, h[2], &nclglim, 0);
            test::@check(math::is_finite(gain) && gain >= 0.0, "case %d gidx %d: gain %f", j, gidx, gain);
        }
    }

    // Keep hitting the gain change limit: the counter must saturate
    Float[LGPORDER] lgpm;
    Float[2] prevlg;
    Float lgq;
    short nclglim;
    short last;
    for (int frame = 0; frame < 200; frame++)
    {
        prevlg = { -30.0, -30.0 };
        gaindec(&lgq, 31, &lgpm, &prevlg, -30.0, &nclglim, 0);
        test::@check(nclglim >= last, "limit counter went backwards");
        last = nclglim;
    }
    test::@check(nclglim > 0, "gain change limit was never hit");
    test::@check(nclglim <= NCLGLIM_TRAPPED, "limit counter did not saturate");
}

fn void gainquan_extreme_history() @test
{
    foreach (j, h : faults_support::EXTREME_HISTORY)
    {
        foreach (k, lg : faults_support::EXTREME_LOG_GAINS)
        {
            Float[LGPORDER] lgpm;
            Float[2] prevlg = { h[0], h[1] };
            Float gainq;
            int idx = gainquan(&gainq, lg, &lgpm, &prevlg, h[2]);
            test::@check(idx >= 0 && idx < 32, "case %d/%d: index %d out of range", j, k, idx);
            test::@check(math::is_finite(gainq), "case %d/%d: gain not finite", j, k);
        }
    }
}

fn void lspquan_no_stable_codevector() @test
{
    Float[LPCO] lsp = faults_support::ordered_lsps();
    Float[LPCO] lspq;
    Float[LPCO * LSPPORDER] lsppm;
    lsppm[..] = -100.0;
    short[3] lspidx = { -1, -1, -1 };
    lspquan(&lspq, &lspidx, &lsp, &lsppm);
    foreach (i, idx : lspidx) test::@check(idx >= 0, "lspidx[%d] = %d", i, idx);
    foreach (i, v : lspq) test::@check(math::is_finite(v), "lspq[%d] not finite", i);
}

// A stream that keeps demanding a gain jump the decoder refuses gets the
// gain limiter "trapped". The decoder must detect that and suspend the
// limiter for a while so the level can converge.
fn void decoder_gain_limiter_trapped() @test
{
    Decoder d;
    d.init();
    BitStream bs;
    char[BYTES_PER_FRAME] frame;
    short[FRSZ] amp;
    bool trapped;
    for (int i = 0; i < 200; i++)
    {
        // A few quiet frames, then maximum gain from then on
        bs.gidx[..] = i < 10 ? 0 : 31;
        test::eq(bs.pack(&frame), BYTES_PER_FRAME);
        test::eq(d.decode(&amp, &frame), (usz)FRSZ);
        if (d.lctimer > 0) trapped = true;
    }
    test::@check(trapped, "gain limiter never reported a trapped state");
}

// ---- Shared by the BV16 and BV32 sections -----------------------------------

module bvtest::faults_support;
import broadvoice;

// Previous gains far outside the limit table must be clamped to its edges:
// prevlg[0], prevlg[1], level
const Float[3][*] EXTREME_HISTORY = { { 200.0, -200.0, -200.0 }, { -200.0, 200.0, 200.0 } };
const Float[*] EXTREME_LOG_GAINS = { -100.0, 0.0, 100.0 };

<*
 Ordered LSPs (so the quantizer's weights stay finite).
*>
fn Float[broadvoice::LPCO] ordered_lsps()
{
    Float[broadvoice::LPCO] lsp;
    foreach (i, &v : lsp) *v = 0.05 + 0.1 * i;
    return lsp;
}
