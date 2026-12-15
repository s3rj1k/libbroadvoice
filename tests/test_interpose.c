/*
 * broadvoice - a library for the BroadVoice 16 and 32 codecs
 *
 * test_interpose.c - Criterion tests using replaced codec tables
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
 * Some decoder safeguards cannot be triggered by any bitstream, because the
 * codebooks never contain values that need them. This program defines its
 * own copies of those codebooks; with a shared libbroadvoice, the dynamic
 * linker then resolves the library's references to these copies instead of
 * its own tables. Each copy starts as the library's original (looked up with
 * dlsym(RTLD_NEXT)) and individual entries are then altered.
 *
 * This replaces the tables for the whole process, so it lives in its own
 * test program, built only when libbroadvoice is built as a shared library.
 */

#if !defined(_GNU_SOURCE)
#define _GNU_SOURCE
#endif

#if defined(HAVE_CONFIG_H)
#include "config.h"
#endif

#include <dlfcn.h>
#include <inttypes.h>
#include <string.h>

#include <criterion/criterion.h>

#define BROADVOICE_EXPOSE_INTERNAL_STRUCTURES
#include <broadvoice.h>

/* The library's floating point type (Float in the library sources) */
typedef double Float;

#define PPCBSZ          32      /* entries in each pitch tap codebook */
#define PP9CB_LEN       (PPCBSZ*9)

/* Replacements for the library's pitch predictor tap codebooks */
Float bv16_pp9cb[PP9CB_LEN];
Float bv32_pp9cb[PP9CB_LEN];

static void load_original(Float *table, const char *name)
{
    const Float *original;

    original = (const Float *) dlsym(RTLD_NEXT, name);
    cr_assert_not_null(original, "cannot find the library's %s: %s", name, dlerror());
    cr_assert_neq(original, table, "%s is not being interposed", name);
    memcpy(table, original, sizeof(Float)*PP9CB_LEN);
}

/* The decoder halves the three taps of an entry and clamps their sum
   ("bss") to [0, 1] before using it to track periodicity. Real codebook
   entries sum to at most about 0.98 after halving; make entry 0 sum to 1.5. */
static void make_entry0_too_strong(Float *table)
{
    table[0] = 1.0;
    table[1] = 1.0;
    table[2] = 1.0;
}

Test(interpose, bv16_pitch_taps_above_unity_are_clamped)
{
    bv16_decode_state_t *ds;
    uint8_t code[10];
    int16_t amp[BV16_FRAME_LEN];
    int i;

    load_original(bv16_pp9cb, "bv16_pp9cb");
    make_entry0_too_strong(bv16_pp9cb);
    cr_assert_not_null(ds = bv16_decode_init(NULL));
    memset(code, 0, sizeof(code));      /* all-zero frames select tap entry 0 */
    for (i = 0;  i < 50;  i++)
        cr_assert_eq(bv16_decode(ds, amp, code, sizeof(code)), BV16_FRAME_LEN);
    cr_assert_leq(ds->per, 1.0, "periodicity %f exceeds 1: tap sum was not clamped", ds->per);
    cr_assert_gt(ds->per, 0.99, "periodicity %f should converge to the clamped value 1", ds->per);
    bv16_decode_free(ds);
}

Test(interpose, bv32_pitch_taps_above_unity_are_clamped)
{
    bv32_decode_state_t *ds;
    uint8_t code[20];
    int16_t amp[BV32_FRAME_LEN];
    int i;

    load_original(bv32_pp9cb, "bv32_pp9cb");
    make_entry0_too_strong(bv32_pp9cb);
    cr_assert_not_null(ds = bv32_decode_init(NULL));
    memset(code, 0, sizeof(code));      /* all-zero frames select tap entry 0 */
    for (i = 0;  i < 50;  i++)
        cr_assert_eq(bv32_decode(ds, amp, code, sizeof(code)), BV32_FRAME_LEN);
    cr_assert_leq(ds->per, 1.0, "periodicity %f exceeds 1: tap sum was not clamped", ds->per);
    cr_assert_gt(ds->per, 0.99, "periodicity %f should converge to the clamped value 1", ds->per);
    bv32_decode_free(ds);
}
/*- End of file ------------------------------------------------------------*/
