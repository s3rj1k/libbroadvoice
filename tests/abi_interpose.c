/*
 * broadvoice - a library for the BroadVoice 16 and 32 codecs
 *
 * abi_interpose.c - a C program replacing the library's exported tables
 *
 * All rights reserved.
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
 * The shared library exports its tables, and reaches them through the GOT,
 * as the C library did: a program defining a table of the same name
 * replaces the library's. This one replaces the pitch predictor tap
 * codebooks (bv16_pp9cb, bv32_pp9cb) with copies whose entry 0 is too
 * strong, and checks that the decoder clamps it. That replaces the tables
 * for the whole process, so it is a program of its own, linked with the
 * shared library.
 *
 * Usage: abi_interpose   (exit status 0 = pass)
 */

#if !defined(_GNU_SOURCE)
#define _GNU_SOURCE
#endif

#include <dlfcn.h>
#include <inttypes.h>
#include <stdio.h>
#include <string.h>

#define BROADVOICE_EXPOSE_INTERNAL_STRUCTURES
#include <broadvoice.h>

#define PPCBSZ          32      /* entries in each pitch tap codebook */
#define PP9CB_LEN       (PPCBSZ*9)

/* Replacements for the library's pitch predictor tap codebooks */
Float bv16_pp9cb[PP9CB_LEN];
Float bv32_pp9cb[PP9CB_LEN];

static int failures = 0;

static void check(int ok, const char *what)
{
    if (!ok)
    {
        failures++;
        printf("FAIL: %s\n", what);
    }
}

/* Copy the library's table into ours, then make entry 0 too strong: the
   decoder halves the three taps of an entry and clamps their sum ("bss")
   to [0, 1] before tracking periodicity with it. Real entries sum to at
   most about 0.98 after halving; entry 0 then sums to 1.5. */
static int replace(Float *table, const char *name)
{
    const Float *original;

    original = (const Float *) dlsym(RTLD_NEXT, name);
    if (original == NULL  ||  original == table)
    {
        printf("FAIL: %s is not being interposed (%s)\n", name, original  ?  "same address"  :  dlerror());
        failures++;
        return 0;
    }
    memcpy(table, original, sizeof(Float)*PP9CB_LEN);
    table[0] = 1.0;
    table[1] = 1.0;
    table[2] = 1.0;
    return 1;
}

int main(void)
{
    bv16_decode_state_t *ds16;
    bv32_decode_state_t *ds32;
    uint8_t code[20];
    int16_t amp[BV32_FRAME_LEN];
    int ok;
    int i;

    /* All-zero frames select tap entry 0 */
    memset(code, 0, sizeof(code));
    if (replace(bv16_pp9cb, "bv16_pp9cb")  &&  (ds16 = bv16_decode_init(NULL)) != NULL)
    {
        ok = 1;
        for (i = 0;  i < 50;  i++)
            ok &= bv16_decode(ds16, amp, code, 10) == BV16_FRAME_LEN;
        check(ok, "bv16_decode");
        printf("bv16: periodicity %f\n", ds16->per);
        check(ds16->per <= 1.0  &&  ds16->per > 0.99, "bv16: the tap sum is clamped to 1 (periodicity)");
        bv16_decode_free(ds16);
    }
    if (replace(bv32_pp9cb, "bv32_pp9cb")  &&  (ds32 = bv32_decode_init(NULL)) != NULL)
    {
        ok = 1;
        for (i = 0;  i < 50;  i++)
            ok &= bv32_decode(ds32, amp, code, 20) == BV32_FRAME_LEN;
        check(ok, "bv32_decode");
        printf("bv32: periodicity %f\n", ds32->per);
        check(ds32->per <= 1.0  &&  ds32->per > 0.99, "bv32: the tap sum is clamped to 1 (periodicity)");
        bv32_decode_free(ds32);
    }
    printf("abi_interpose: %s\n", (failures == 0)  ?  "ok"  :  "FAILED");
    return (failures == 0)  ?  0  :  1;
}

/*- End of file ------------------------------------------------------------*/
