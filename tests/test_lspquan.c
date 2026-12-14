/*
 * broadvoice - a library for the BroadVoice 16 and 32 codecs
 *
 * test_lspquan.c - Criterion tests for LSP quantization with coincident LSPs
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
 * The LSP quantizers weight their error by 1/(spacing between neighbouring
 * LSPs). If two adjacent input LSPs are equal the spacing is zero, so the
 * weights become infinite and every weighted distance is inf or NaN.
 *
 * A quantizer stage that then never finds a "better" codevector must still
 * return a valid codebook index. If it does not, it leaves whatever was in
 * the index variable (uninitialised stack memory in the encoder) and uses it
 * to index the codebook, reading outside the table.
 *
 * Equal adjacent LSPs are what a2lsp() produces when the LPC polynomial has
 * roots on the unit circle (see faults::a2lsp_roots_on_unit_circle).
 */

#if defined(HAVE_CONFIG_H)
#include "config.h"
#endif

#include <inttypes.h>
#include <math.h>
#include <stdio.h>
#include <string.h>

#include <criterion/criterion.h>
#include <criterion/parameterized.h>

#include "typedef.h"
#include "bvcommon.h"

/* Internal quantizers; prototypes from the private bv16/bv32 headers. */
void lspquan(Float *lspq, int16_t *lspidx, Float *lsp, Float *lsppm);
void bv32_lspquan(Float *lspq, int16_t *lspidx, Float *lsp, Float *lsppm);

#define LSPPORDER_MAX       8
#define IDX_SENTINEL        (-12345)

typedef struct
{
    int bv32;           /* 0 = BV16, 1 = BV32 */
    int dup;            /* lsp[dup] == lsp[dup + 1]; -1 means all equal */
} coincident_case_t;

static coincident_case_t cases[] =
{
    {0, 0}, {0, 1}, {0, 2}, {0, 3}, {0, 4}, {0, 5}, {0, 6}, {0, -1},
    {1, 0}, {1, 1}, {1, 2}, {1, 3}, {1, 4}, {1, 5}, {1, 6}, {1, -1},
};

ParameterizedTestParameters(lspquan, coincident_lsps)
{
    return cr_make_param_array(coincident_case_t, cases, sizeof(cases)/sizeof(cases[0]));
}

ParameterizedTest(coincident_case_t *tc, lspquan, coincident_lsps)
{
    /* Codebook sizes from the bit allocation in bitpack16.c/bitpack32.c */
    static const int bv16_sizes[] = {128, 128};
    static const int bv32_sizes[] = {128, 32, 32};
    const int *sizes;
    int nidx;
    Float lsp[LPCO];
    Float lspq[LPCO];
    Float lsppm[LPCO*LSPPORDER_MAX];
    int16_t lspidx[3];
    char what[64];
    int i;

    /* A normal, evenly spread LSP vector... */
    for (i = 0;  i < LPCO;  i++)
        lsp[i] = (Float) (i + 1)/(LPCO + 1);
    /* ...with one adjacent pair (or everything) made coincident */
    if (tc->dup < 0)
    {
        for (i = 0;  i < LPCO;  i++)
            lsp[i] = 0.5;
    }
    else
    {
        lsp[tc->dup + 1] = lsp[tc->dup];
    }
    if (tc->dup < 0)
        snprintf(what, sizeof(what), "BV%d, all LSPs equal", tc->bv32  ?  32  :  16);
    else
        snprintf(what, sizeof(what), "BV%d, lsp[%d] == lsp[%d]", tc->bv32  ?  32  :  16, tc->dup, tc->dup + 1);
    memset(lsppm, 0, sizeof(lsppm));
    /* A sentinel exposes an index that was never written */
    lspidx[0] = lspidx[1] = lspidx[2] = IDX_SENTINEL;

    if (tc->bv32)
    {
        sizes = bv32_sizes;
        nidx = 3;
        bv32_lspquan(lspq, lspidx, lsp, lsppm);
    }
    else
    {
        sizes = bv16_sizes;
        nidx = 2;
        lspquan(lspq, lspidx, lsp, lsppm);
    }

    for (i = 0;  i < nidx;  i++)
    {
        cr_expect(lspidx[i] != IDX_SENTINEL,
                  "%s: stage %d chose no codevector (index never written)", what, i);
        /* BV16 stage 2 carries a sign bit, so its index covers half the codebook */
        cr_expect(lspidx[i] >= 0  &&  lspidx[i] < sizes[i],
                  "%s: stage %d index %d outside codebook [0, %d)", what, i, lspidx[i], sizes[i]);
    }
    for (i = 0;  i < LPCO;  i++)
    {
        cr_expect(isfinite(lspq[i]), "%s: quantized lsp[%d] is not finite", what, i);
    }
}
/*- End of file ------------------------------------------------------------*/
