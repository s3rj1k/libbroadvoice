/*
 * broadvoice - a library for the BroadVoice 16 and 32 codecs
 *
 * test_faults.c - Criterion fault injection tests
 *
 * This program is free software; you can redistribute it and/or modify
 * it under the terms of the GNU Lesser General Public License version 2.1,
 * as published by the Free Software Foundation.
 *
 * This program is distributed in the hope that it will be useful,
 * but WITHOUT ANY WARRANTY; without even the implied warranty of
 * MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
 * GNU Lesser General Public License for more details.
 *
 * You should have received a copy of the GNU Lesser General Public
 * License along with this program; if not, write to the Free Software
 * Foundation, Inc., 675 Mass Ave, Cambridge, MA 02139, USA.
 */

/*! \file */

/*
 * These tests reach error handling paths that valid input cannot trigger,
 * without modifying the library:
 *
 *  - Allocation failure: this binary defines its own malloc(), which takes
 *    precedence over the C library's for calls made from libbroadvoice too.
 *    It normally forwards to glibc, but can be armed to fail. Criterion runs
 *    every test in its own process, so arming it cannot leak between tests.
 *
 *  - Numerical fallbacks: the library's internal DSP routines are visible
 *    symbols, so they are called directly with degenerate input.
 */

#if defined(HAVE_CONFIG_H)
#include "config.h"
#endif

#include <errno.h>
#include <inttypes.h>
#include <math.h>
#include <stdlib.h>
#include <string.h>

#include <criterion/criterion.h>

#define BROADVOICE_EXPOSE_INTERNAL_STRUCTURES
#include <broadvoice.h>

#include "typedef.h"
#include "bvcommon.h"

/*- Allocation failure -----------------------------------------------------*/

#if defined(__GLIBC__)
#define HAVE_MALLOC_HOOK 1

extern void *__libc_malloc(size_t size);

static int fail_mallocs = 0;

void *malloc(size_t size)
{
    if (fail_mallocs > 0)
    {
        fail_mallocs--;
        errno = ENOMEM;
        return NULL;
    }
    return __libc_malloc(size);
}
#endif

static void need_malloc_hook(void)
{
#if !defined(HAVE_MALLOC_HOOK)
    cr_skip_test("malloc fault injection needs glibc");
#endif
}

static void fail_next_malloc(void)
{
#if defined(HAVE_MALLOC_HOOK)
    fail_mallocs = 1;
#endif
}

static int malloc_was_called(void)
{
#if defined(HAVE_MALLOC_HOOK)
    return fail_mallocs == 0;
#else
    return 0;
#endif
}

Test(faults, bv16_encode_init_out_of_memory)
{
    need_malloc_hook();
    fail_next_malloc();
    cr_assert_null(bv16_encode_init(NULL));
    cr_assert(malloc_was_called(), "allocation did not go through the malloc hook");
}

Test(faults, bv16_decode_init_out_of_memory)
{
    need_malloc_hook();
    fail_next_malloc();
    cr_assert_null(bv16_decode_init(NULL));
    cr_assert(malloc_was_called(), "allocation did not go through the malloc hook");
}

Test(faults, bv32_encode_init_out_of_memory)
{
    need_malloc_hook();
    fail_next_malloc();
    cr_assert_null(bv32_encode_init(NULL));
    cr_assert(malloc_was_called(), "allocation did not go through the malloc hook");
}

Test(faults, bv32_decode_init_out_of_memory)
{
    need_malloc_hook();
    fail_next_malloc();
    cr_assert_null(bv32_decode_init(NULL));
    cr_assert(malloc_was_called(), "allocation did not go through the malloc hook");
}

Test(faults, new_out_of_memory)
{
    need_malloc_hook();
    fail_next_malloc();
    cr_assert_null(bv16_encode_new());
    fail_next_malloc();
    cr_assert_null(bv16_decode_new());
    fail_next_malloc();
    cr_assert_null(bv32_encode_new());
    fail_next_malloc();
    cr_assert_null(bv32_decode_new());
    cr_assert(malloc_was_called(), "allocation did not go through the malloc hook");
}

/*- Levinson-Durbin recursion ----------------------------------------------*/

/* An ill-conditioned autocorrelation must leave the previous frame's
   coefficients in place rather than produce an unstable filter. */
static void check_levinson_keeps_old(Float *r)
{
    Float a[LPCO + 1];
    Float old_a[LPCO + 1];
    int i;

    for (i = 0;  i <= LPCO;  i++)
    {
        old_a[i] = (i == 0)  ?  1.0  :  0.1*i;
        a[i] = -99.0;
    }
    Levinson(r, a, old_a, LPCO);
    for (i = 0;  i <= LPCO;  i++)
    {
        cr_assert_float_eq(a[i], old_a[i], 1e-12, "a[%d] = %f, expected previous %f", i, a[i], old_a[i]);
        cr_assert_float_eq(old_a[i], (i == 0)  ?  1.0  :  0.1*i, 1e-12, "old_a[%d] was modified", i);
    }
}

Test(faults, levinson_zero_energy)
{
    Float r[LPCO + 1] = {0.0};

    check_levinson_keeps_old(r);
}

Test(faults, levinson_ill_conditioned_first_order)
{
    /* |r[1]| > r[0] gives a reflection coefficient beyond the unit circle */
    Float r[LPCO + 1] = {1.0, 2.0};

    check_levinson_keeps_old(r);
}

Test(faults, levinson_ill_conditioned_later_order)
{
    /* Fine at order 1, but not positive definite at order 2 */
    Float r[LPCO + 1] = {1.0, 0.0, 2.0};

    check_levinson_keeps_old(r);
}

Test(faults, levinson_well_conditioned_updates_old)
{
    Float r[LPCO + 1];
    Float a[LPCO + 1];
    Float old_a[LPCO + 1];
    int i;

    for (i = 0;  i <= LPCO;  i++)
    {
        r[i] = pow(0.9, i);         /* first order AR process */
        old_a[i] = 0.0;
    }
    Levinson(r, a, old_a, LPCO);
    cr_assert_float_eq(a[0], 1.0, 1e-12);
    cr_assert_float_eq(a[1], -0.9, 1e-9);
    for (i = 2;  i <= LPCO;  i++)
        cr_assert_float_eq(a[i], 0.0, 1e-9, "a[%d] = %f", i, a[i]);
    cr_assert_arr_eq(a, old_a, sizeof(a), "old_a should be updated on success");
}

/*- LPC to LSP conversion --------------------------------------------------*/

Test(faults, a2lsp_non_minimum_phase_keeps_old)
{
    /* A predictor with a root well outside the unit circle has no valid LSPs */
    Float pc[LPCO + 1] = {1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 4.0};
    Float lsp[LPCO];
    Float old_lsp[LPCO];
    int i;

    for (i = 0;  i < LPCO;  i++)
    {
        old_lsp[i] = (Float) (i + 1)/(LPCO + 1);
        lsp[i] = -1.0;
    }
    a2lsp(pc, lsp, old_lsp);
    cr_assert_arr_eq(lsp, old_lsp, sizeof(lsp), "failed conversion should fall back to the previous LSPs");
}

Test(faults, a2lsp_roots_on_unit_circle)
{
    /* A(z) with all its roots on the unit circle, at angles pi/12, 2pi/12,
       3pi/12 and 4pi/12: the sum and difference polynomials then share
       roots. The root search must step past a shared root rather than
       finding it twice or getting stuck on it. */
    Float pc[LPCO + 1] = {1.0};
    Float lsp[LPCO];
    Float old_lsp[LPCO];
    int order;
    int i;
    int k;

    order = 0;
    for (k = 1;  k <= LPCO/2;  k++)
    {
        /* Multiply by 1 - 2cos(theta)z^-1 + z^-2 */
        Float c = -2.0*cos(M_PI*k/12.0);

        for (i = order + 2;  i >= 0;  i--)
        {
            Float v = (i <= order)  ?  pc[i]  :  0.0;

            if (i >= 1  &&  i - 1 <= order)
                v += c*pc[i - 1];
            if (i >= 2)
                v += pc[i - 2];
            pc[i] = v;
        }
        order += 2;
    }
    for (i = 0;  i < LPCO;  i++)
        old_lsp[i] = (Float) (i + 1)/(LPCO + 1);
    a2lsp(pc, lsp, old_lsp);
    for (i = 0;  i < LPCO;  i++)
        cr_assert(isfinite(lsp[i])  &&  lsp[i] >= 0.0  &&  lsp[i] <= 1.0, "lsp[%d] = %f", i, lsp[i]);
}

Test(faults, a2lsp_root_interpolation_zero_interval)
{
    /* After bisecting an interval, a2lsp interpolates the root linearly from
       the values at both ends, dividing by their difference. If both ends are
       exactly zero it must not divide by zero.

       This predictor was found by search: its first LSP polynomial evaluates
       to exactly 0.0, in IEEE double arithmetic without fused multiply-add, at
       grid[1] and at grid[1] + (grid[0] - grid[1])/16, which are the two ends
       of the final bisection interval. With other floating point behaviour
       the test still runs, but may not reach that guard. */
    Float pc[LPCO + 1] =
    {
        0x1p+0, -0x1.7cce2054335ep+1, 0x1.fe699cbcd2d28p+2, -0x1.fc00621fe3022p+3, 0x1.3c094e216bp+3,
        0.0, 0.0, 0.0, 0.0
    };
    Float lsp[LPCO];
    Float old_lsp[LPCO];
    int i;

    for (i = 0;  i < LPCO;  i++)
        old_lsp[i] = (Float) (i + 1)/(LPCO + 1);
    a2lsp(pc, lsp, old_lsp);
    for (i = 0;  i < LPCO;  i++)
        cr_assert(isfinite(lsp[i])  &&  lsp[i] >= 0.0  &&  lsp[i] <= 1.0, "lsp[%d] = %f", i, lsp[i]);
}

/*- LSP stability ----------------------------------------------------------*/

Test(faults, stblchck_rejects_bad_vectors)
{
    Float negative_start[3] = {-0.1, 0.2, 0.3};
    Float out_of_order[3] = {0.1, 0.3, 0.2};
    Float ordered[3] = {0.1, 0.2, 0.3};

    cr_assert_eq(stblchck(negative_start, 3), 0);
    cr_assert_eq(stblchck(out_of_order, 3), 0);
    cr_assert_eq(stblchck(ordered, 3), 1);
}

static void check_lsp_valid(const Float *lsp)
{
    int i;

    cr_assert_geq(lsp[0], LSPMIN - 1e-12, "lsp[0] = %f below minimum", lsp[0]);
    cr_assert_leq(lsp[LPCO - 1], LSPMAX + 1e-12, "lsp[%d] = %f above maximum", LPCO - 1, lsp[LPCO - 1]);
    for (i = 1;  i < LPCO;  i++)
        cr_assert_geq(lsp[i] - lsp[i - 1], DLSPMIN - 1e-12, "lsp[%d]/lsp[%d] spacing too small", i - 1, i);
}

Test(faults, stblz_lsp_all_near_nyquist)
{
    Float lsp[LPCO];
    int i;

    for (i = 0;  i < LPCO;  i++)
        lsp[i] = 0.999;
    stblz_lsp(lsp, LPCO);
    check_lsp_valid(lsp);
}

Test(faults, stblz_lsp_all_near_zero)
{
    Float lsp[LPCO];
    int i;

    for (i = 0;  i < LPCO;  i++)
        lsp[i] = 0.0;
    stblz_lsp(lsp, LPCO);
    check_lsp_valid(lsp);
}

Test(faults, stblz_lsp_reversed)
{
    Float lsp[LPCO];
    int i;

    for (i = 0;  i < LPCO;  i++)
        lsp[i] = 0.9 - 0.1*i;
    stblz_lsp(lsp, LPCO);
    check_lsp_valid(lsp);
}

/*- Gain decoding ----------------------------------------------------------*/

/* Internal gain decoders; prototypes from the private bv16/bv32 headers. */
Float gaindec(Float *lgq, int16_t gidx, Float *lgpm, Float *prevlg, Float level,
              int16_t *nggalgc, Float *lg_el);
Float gaindec_fe(Float lgq_last, Float *lgpm);
Float bv32_gaindec(Float *lgq, int16_t gidx, Float *lgpm, Float *prevlg, Float level,
                   int16_t *nclglim, int16_t lctimer);

#define MAX_LGPORDER    16

/* Previous gains far outside the limit table must be clamped to its edges. */
static const Float extreme_prevlg[][3] =
{
    /* prevlg[0], prevlg[1], level */
    { 200.0, -200.0, -200.0},
    {-200.0,  200.0,  200.0},
};

Test(faults, bv16_gaindec_extreme_history)
{
    size_t j;
    int gidx;

    for (j = 0;  j < sizeof(extreme_prevlg)/sizeof(extreme_prevlg[0]);  j++)
    {
        for (gidx = 0;  gidx < 16;  gidx++)
        {
            Float lgpm[MAX_LGPORDER] = {0.0};
            Float prevlg[2] = {extreme_prevlg[j][0], extreme_prevlg[j][1]};
            Float lgq;
            Float lg_el;
            Float gain;
            int16_t nggalgc = 0;

            gain = gaindec(&lgq, (int16_t) gidx, lgpm, prevlg, extreme_prevlg[j][2], &nggalgc, &lg_el);
            cr_assert(isfinite(gain)  &&  gain >= 0.0, "case %zu gidx %d: gain %f", j, gidx, gain);
            cr_assert_float_eq(prevlg[1], extreme_prevlg[j][0], 1e-12, "history not shifted");
            cr_assert_float_eq(prevlg[0], lgq, 1e-12, "history not updated");
        }
    }
}

Test(faults, bv32_gaindec_extreme_history)
{
    size_t j;
    int gidx;
    int frame;

    for (j = 0;  j < sizeof(extreme_prevlg)/sizeof(extreme_prevlg[0]);  j++)
    {
        for (gidx = 0;  gidx < 32;  gidx++)
        {
            Float lgpm[MAX_LGPORDER] = {0.0};
            Float prevlg[2] = {extreme_prevlg[j][0], extreme_prevlg[j][1]};
            Float lgq;
            Float gain;
            int16_t nclglim = 0;

            gain = bv32_gaindec(&lgq, (int16_t) gidx, lgpm, prevlg, extreme_prevlg[j][2], &nclglim, 0);
            cr_assert(isfinite(gain)  &&  gain >= 0.0, "case %zu gidx %d: gain %f", j, gidx, gain);
        }
    }

    /* Keep hitting the gain change limit: the counter must saturate */
    {
        Float lgpm[MAX_LGPORDER] = {0.0};
        Float prevlg[2] = {-30.0, -30.0};
        Float lgq;
        int16_t nclglim = 0;
        int16_t last = 0;

        for (frame = 0;  frame < 200;  frame++)
        {
            prevlg[0] = prevlg[1] = -30.0;
            bv32_gaindec(&lgq, 31, lgpm, prevlg, -30.0, &nclglim, 0);
            cr_assert_geq(nclglim, last, "limit counter went backwards");
            last = nclglim;
        }
        cr_assert_gt(nclglim, 0, "gain change limit was never hit");
        cr_assert_leq(nclglim, 50, "limit counter did not saturate");
    }
}

Test(faults, bv16_gaindec_fe_updates_predictor)
{
    Float lgpm[MAX_LGPORDER];
    Float before[MAX_LGPORDER];
    Float lgq;
    int i;

    for (i = 0;  i < MAX_LGPORDER;  i++)
        lgpm[i] = before[i] = 0.5*i;
    /* Call once: Criterion's float assertions evaluate their arguments twice */
    lgq = gaindec_fe(7.0, lgpm);
    cr_assert_float_eq(lgq, 7.0, 1e-12);
    /* BV16 uses an 8th order log-gain predictor; its memory shifts by one */
    for (i = 1;  i < 8;  i++)
        cr_assert_float_eq(lgpm[i], before[i - 1], 1e-12, "lgpm[%d] not shifted", i);
    cr_assert(isfinite(lgpm[0]));
}

/*- Gain quantization ------------------------------------------------------*/

int gainquan(Float *gainq, Float lg, Float *lgpm, Float *prevlg, Float level);
int bv32_gainquan(Float *gainq, Float lg, Float *lgpm, Float *prevlg, Float level);

/* Extreme gain history must be clamped to the edges of the limit table, and
   the chosen index must stay inside the gain codebook. */
Test(faults, gainquan_extreme_history)
{
    static const Float lgs[] = {-100.0, 0.0, 100.0};
    size_t j;
    size_t k;

    for (j = 0;  j < sizeof(extreme_prevlg)/sizeof(extreme_prevlg[0]);  j++)
    {
        for (k = 0;  k < sizeof(lgs)/sizeof(lgs[0]);  k++)
        {
            Float lgpm16[MAX_LGPORDER] = {0.0};
            Float lgpm32[MAX_LGPORDER] = {0.0};
            Float prevlg16[2] = {extreme_prevlg[j][0], extreme_prevlg[j][1]};
            Float prevlg32[2] = {extreme_prevlg[j][0], extreme_prevlg[j][1]};
            Float gainq;
            int idx;

            idx = gainquan(&gainq, lgs[k], lgpm16, prevlg16, extreme_prevlg[j][2]);
            cr_assert(idx >= 0  &&  idx < 16, "bv16 case %zu/%zu: index %d out of range", j, k, idx);
            cr_assert(isfinite(gainq), "bv16 case %zu/%zu: gain not finite", j, k);

            idx = bv32_gainquan(&gainq, lgs[k], lgpm32, prevlg32, extreme_prevlg[j][2]);
            cr_assert(idx >= 0  &&  idx < 32, "bv32 case %zu/%zu: index %d out of range", j, k, idx);
            cr_assert(isfinite(gainq), "bv32 case %zu/%zu: gain not finite", j, k);
        }
    }
}

/*- LSP quantization -------------------------------------------------------*/

void lspquan(Float *lspq, int16_t *lspidx, Float *lsp, Float *lsppm);
void bv32_lspquan(Float *lspq, int16_t *lspidx, Float *lsp, Float *lsppm);

/* A corrupted predictor state leaves no stable codevector to choose.
   The quantizer must fall back to a fixed index instead of failing. */
static void check_lspquan_garbage(int bv32)
{
    Float lsp[LPCO];
    Float lspq[LPCO];
    Float lsppm[LPCO*16];
    int16_t lspidx[3];
    int i;

    /* Ordered LSPs (so the weights stay finite), with a wildly wrong predictor
       memory: every candidate the quantizer can build is then unstable. */
    for (i = 0;  i < LPCO;  i++)
        lsp[i] = 0.05 + 0.1*i;
    for (i = 0;  i < (int) (sizeof(lsppm)/sizeof(lsppm[0]));  i++)
        lsppm[i] = -100.0;
    lspidx[0] = lspidx[1] = lspidx[2] = -1;
    if (bv32)
        bv32_lspquan(lspq, lspidx, lsp, lsppm);
    else
        lspquan(lspq, lspidx, lsp, lsppm);
    for (i = 0;  i < (bv32  ?  3  :  2);  i++)
        cr_assert_geq(lspidx[i], 0, "lspidx[%d] = %d", i, lspidx[i]);
    for (i = 0;  i < LPCO;  i++)
        cr_assert(isfinite(lspq[i]), "lspq[%d] not finite", i);
}

Test(faults, bv16_lspquan_no_stable_codevector)
{
    check_lspquan_garbage(0);
}

Test(faults, bv32_lspquan_no_stable_codevector)
{
    check_lspquan_garbage(1);
}

/*- Crafted BV32 bitstreams ------------------------------------------------*/

/* Mirrors the library's BV32 bit stream struct (Bv32BitStream in src/bitpack32.rs) */
struct BV32_Bit_Stream
{
    int16_t lspidx[3];
    int16_t ppidx;
    int16_t bqidx;
    int16_t gidx[2];
    int16_t qvidx[20];
};

int bv32_bitpack(uint8_t *PackedStream, struct BV32_Bit_Stream *BitStruct);

/* A stream that keeps demanding a gain jump the decoder refuses gets the
   gain limiter "trapped". The decoder must detect that and suspend the
   limiter for a while so the level can converge. */
Test(faults, bv32_decoder_gain_limiter_trapped)
{
    struct BV32_Bit_Stream bs;
    bv32_decode_state_t *ds;
    uint8_t frame[20];
    int16_t amp[BV32_FRAME_LEN];
    int trapped;
    int i;

    cr_assert_not_null(ds = bv32_decode_init(NULL));
    memset(&bs, 0, sizeof(bs));
    trapped = 0;
    for (i = 0;  i < 200;  i++)
    {
        /* A few quiet frames, then maximum gain from then on */
        bs.gidx[0] = bs.gidx[1] = (i < 10)  ?  0  :  31;
        cr_assert_eq(bv32_bitpack(frame, &bs), 20);
        cr_assert_eq(bv32_decode(ds, amp, frame, 20), BV32_FRAME_LEN);
        if (ds->lctimer > 0)
            trapped = 1;
    }
    cr_assert(trapped, "gain limiter never reported a trapped state");
    bv32_decode_free(ds);
}
/*- End of file ------------------------------------------------------------*/
