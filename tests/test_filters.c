/*
 * broadvoice - a library for the BroadVoice 16 and 32 codecs
 *
 * test_filters.c - Criterion tests for the all-pole and all-zero filters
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
 * apfilter() computes y[n] = x[n] - sum_{i=1..m} a[i]*y[n-i]   (1/A(z))
 * azfilter() computes y[n] = sum_{i=0..m} a[i]*x[n-i]          (A(z))
 *
 * Both carry state between calls in mem[]. Within the codec they are always
 * called with update = 1; update = 0 filters without advancing the state.
 */

#if defined(HAVE_CONFIG_H)
#include "config.h"
#endif

#include <inttypes.h>
#include <math.h>
#include <string.h>

#include <criterion/criterion.h>

#include "typedef.h"
#include "bvcommon.h"

void apfilter(const Float *a, int m, Float *x, Float *y, int lg, Float *mem, int16_t update);
void azfilter(const Float *a, int m, Float *x, Float *y, int lg, Float *mem, int16_t update);

#define ORDER   LPCO
#define LEN     120     /* three 40 sample chunks; within the filters' limit */
#define CHUNK   40

/* A stable 8th order filter: poles at radius 0.8 */
static void make_coeffs(Float *a)
{
    static const Float c[ORDER + 1] = {1.0, -0.8, 0.32, -0.1, 0.05, -0.02, 0.01, -0.005, 0.002};

    memcpy(a, c, sizeof(c));
}

static void make_input(Float *x, int len)
{
    uint32_t seed = 777;
    int n;

    for (n = 0;  n < len;  n++)
    {
        seed = seed*1664525U + 1013904223U;
        x[n] = (Float) ((int32_t) (seed >> 16) - 32768);
    }
}

static void reference_allpole(const Float *a, const Float *x, Float *y, int len)
{
    int n;
    int i;

    for (n = 0;  n < len;  n++)
    {
        y[n] = x[n];
        for (i = 1;  i <= ORDER  &&  i <= n;  i++)
            y[n] -= a[i]*y[n - i];
    }
}

static void reference_allzero(const Float *a, const Float *x, Float *y, int len)
{
    int n;
    int i;

    for (n = 0;  n < len;  n++)
    {
        y[n] = 0.0;
        for (i = 0;  i <= ORDER  &&  i <= n;  i++)
            y[n] += a[i]*x[n - i];
    }
}

static void assert_close(const Float *got, const Float *want, int len, const char *what)
{
    int n;

    for (n = 0;  n < len;  n++)
    {
        cr_assert(fabs(got[n] - want[n]) <= 1e-9*(1.0 + fabs(want[n])),
                  "%s: sample %d is %.12g, expected %.12g", what, n, got[n], want[n]);
    }
}

Test(filters, allpole_matches_reference)
{
    Float a[ORDER + 1];
    Float x[LEN];
    Float y[LEN];
    Float want[LEN];
    Float mem[ORDER] = {0.0};

    make_coeffs(a);
    make_input(x, LEN);
    reference_allpole(a, x, want, LEN);
    apfilter(a, ORDER, x, y, LEN, mem, 1);
    assert_close(y, want, LEN, "apfilter");
}

Test(filters, allzero_matches_reference)
{
    Float a[ORDER + 1];
    Float x[LEN];
    Float y[LEN];
    Float want[LEN];
    Float mem[ORDER] = {0.0};

    make_coeffs(a);
    make_input(x, LEN);
    reference_allzero(a, x, want, LEN);
    azfilter(a, ORDER, x, y, LEN, mem, 1);
    assert_close(y, want, LEN, "azfilter");
}

/* Filtering in chunks, carrying the memory, must equal filtering in one go */
Test(filters, chunked_matches_one_shot)
{
    Float a[ORDER + 1];
    Float x[LEN];
    Float y_ap[LEN];
    Float y_az[LEN];
    Float want_ap[LEN];
    Float want_az[LEN];
    Float mem_ap[ORDER] = {0.0};
    Float mem_az[ORDER] = {0.0};
    int n;

    make_coeffs(a);
    make_input(x, LEN);
    reference_allpole(a, x, want_ap, LEN);
    reference_allzero(a, x, want_az, LEN);
    for (n = 0;  n < LEN;  n += CHUNK)
    {
        apfilter(a, ORDER, &x[n], &y_ap[n], CHUNK, mem_ap, 1);
        azfilter(a, ORDER, &x[n], &y_az[n], CHUNK, mem_az, 1);
    }
    assert_close(y_ap, want_ap, LEN, "chunked apfilter");
    assert_close(y_az, want_az, LEN, "chunked azfilter");
}

/* update = 0 must give the same output but leave the memory untouched, so
   filtering the same chunk again gives the same result. */
Test(filters, no_update_preserves_memory)
{
    Float a[ORDER + 1];
    Float x[LEN];
    Float y1[CHUNK];
    Float y2[CHUNK];
    Float mem_ap[ORDER] = {0.0};
    Float mem_az[ORDER] = {0.0};
    Float saved_ap[ORDER];
    Float saved_az[ORDER];

    make_coeffs(a);
    make_input(x, LEN);
    /* Prime the memories with a first chunk */
    apfilter(a, ORDER, x, y1, CHUNK, mem_ap, 1);
    azfilter(a, ORDER, x, y1, CHUNK, mem_az, 1);
    memcpy(saved_ap, mem_ap, sizeof(saved_ap));
    memcpy(saved_az, mem_az, sizeof(saved_az));

    apfilter(a, ORDER, &x[CHUNK], y1, CHUNK, mem_ap, 0);
    cr_assert_arr_eq(mem_ap, saved_ap, sizeof(saved_ap), "apfilter changed its memory with update = 0");
    apfilter(a, ORDER, &x[CHUNK], y2, CHUNK, mem_ap, 1);
    assert_close(y1, y2, CHUNK, "apfilter update = 0 vs 1");

    azfilter(a, ORDER, &x[CHUNK], y1, CHUNK, mem_az, 0);
    cr_assert_arr_eq(mem_az, saved_az, sizeof(saved_az), "azfilter changed its memory with update = 0");
    azfilter(a, ORDER, &x[CHUNK], y2, CHUNK, mem_az, 1);
    assert_close(y1, y2, CHUNK, "azfilter update = 0 vs 1");
}
/* Filtering zero samples must leave the filter memory as it was */
Test(filters, zero_length_keeps_memory)
{
    Float a[ORDER + 1];
    Float x[1] = {0.0};
    Float y[1] = {0.0};
    Float mem_ap[ORDER];
    Float mem_az[ORDER];
    Float saved[ORDER];
    int i;

    make_coeffs(a);
    for (i = 0;  i < ORDER;  i++)
        saved[i] = mem_ap[i] = mem_az[i] = (Float) (i + 1);
    apfilter(a, ORDER, x, y, 0, mem_ap, 1);
    cr_assert_arr_eq(mem_ap, saved, sizeof(saved), "apfilter changed its memory when filtering 0 samples");
    azfilter(a, ORDER, x, y, 0, mem_az, 1);
    cr_assert_arr_eq(mem_az, saved, sizeof(saved), "azfilter changed its memory when filtering 0 samples");
}
/*- End of file ------------------------------------------------------------*/
