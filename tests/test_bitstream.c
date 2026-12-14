/*
 * broadvoice - a library for the BroadVoice 16 and 32 codecs
 *
 * test_bitstream.c - Criterion tests for the generic bit packing helpers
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

#if defined(HAVE_CONFIG_H)
#include "config.h"
#endif

#include <inttypes.h>
#include <stdlib.h>
#include <string.h>

#include <criterion/criterion.h>

#include "bitstream.h"

static uint32_t mask(int bits)
{
    return (bits >= 32)  ?  0xFFFFFFFFU  :  ((1U << bits) - 1);
}

Test(bitstream, init_null_returns_null)
{
    cr_assert_null(bitstream_init(NULL));
}

Test(bitstream, init_resets_state)
{
    bitstream_state_t s;

    s.bitstream = 0xDEADBEEF;
    s.residue = 5;
    s.pos = 7;
    cr_assert_eq(bitstream_init(&s), &s);
    cr_assert_eq(s.bitstream, 0);
    cr_assert_eq(s.residue, 0);
    cr_assert_eq(s.pos, 0);
}

Test(bitstream, put_is_msb_first)
{
    bitstream_state_t s;
    uint8_t buf[4];

    memset(buf, 0, sizeof(buf));
    bitstream_init(&s);
    bitstream_put(&s, buf, 0x5, 3);      /* 101 */
    bitstream_put(&s, buf, 0x1F, 5);     /* 11111 */
    bitstream_put(&s, buf, 0x3C, 8);     /* 00111100 */
    cr_assert_eq(s.pos, 2);
    cr_assert_eq(buf[0], 0xBF);
    cr_assert_eq(buf[1], 0x3C);
}

Test(bitstream, put_masks_excess_value_bits)
{
    bitstream_state_t s;
    uint8_t buf[1];

    bitstream_init(&s);
    bitstream_put(&s, buf, 0xFFFFFFF0, 4);   /* only the low 4 bits (0000) count */
    bitstream_put(&s, buf, 0xF, 4);
    cr_assert_eq(s.pos, 1);
    cr_assert_eq(buf[0], 0x0F);
}

Test(bitstream, flush_pads_partial_byte)
{
    bitstream_state_t s;
    uint8_t buf[2];

    memset(buf, 0, sizeof(buf));
    bitstream_init(&s);
    bitstream_put(&s, buf, 0x5, 3);
    cr_assert_eq(s.pos, 0);
    bitstream_flush(&s, buf);
    cr_assert_eq(s.pos, 1);
    cr_assert_eq(buf[0], 0xA0);
    cr_assert_eq(s.residue, 0);

    /* Flushing an empty stream writes nothing */
    bitstream_flush(&s, buf);
    cr_assert_eq(s.pos, 1);
}

Test(bitstream, wide_fields_round_trip)
{
    /* Includes a 31-bit field: building its mask must not shift into the sign bit */
    static const uint32_t values[] = {0x12345678U, 0xFFFFFFFFU, 0x00000001U, 0x80000000U, 0x01ABCDEFU, 0x7FFFFFFFU};
    static const int widths[] = {32, 32, 25, 32, 25, 31};
    bitstream_state_t s;
    uint8_t buf[64];
    size_t i;
    int written;

    bitstream_init(&s);
    for (i = 0;  i < sizeof(values)/sizeof(values[0]);  i++)
    {
        bitstream_put(&s, buf, 0x2, 3);             /* misalign subsequent fields */
        bitstream_put(&s, buf, values[i], widths[i]);
    }
    bitstream_flush(&s, buf);
    written = s.pos;

    bitstream_init(&s);
    for (i = 0;  i < sizeof(values)/sizeof(values[0]);  i++)
    {
        cr_assert_eq(bitstream_get(&s, buf, 3), 0x2);
        cr_assert_eq(bitstream_get(&s, buf, widths[i]), values[i] & mask(widths[i]),
                     "field %zu: %d-bit value mismatch", i, widths[i]);
    }
    cr_assert_eq(s.pos, written, "reader and writer disagree on stream length");
}

Test(bitstream, random_fields_round_trip)
{
    enum { FIELDS = 2000 };
    static uint32_t values[FIELDS];
    static int widths[FIELDS];
    static uint8_t buf[FIELDS*4 + 4];
    bitstream_state_t s;
    uint32_t seed;
    int written;
    int i;

    seed = 1;
    for (i = 0;  i < FIELDS;  i++)
    {
        seed = seed*1664525U + 1013904223U;
        widths[i] = 1 + (int) (seed >> 27);              /* 1..32 bits */
        seed = seed*1664525U + 1013904223U;
        values[i] = seed;
    }

    bitstream_init(&s);
    for (i = 0;  i < FIELDS;  i++)
        bitstream_put(&s, buf, values[i], widths[i]);
    bitstream_flush(&s, buf);
    written = s.pos;

    bitstream_init(&s);
    for (i = 0;  i < FIELDS;  i++)
    {
        cr_assert_eq(bitstream_get(&s, buf, widths[i]), values[i] & mask(widths[i]),
                     "field %d: %d-bit value mismatch", i, widths[i]);
    }
    cr_assert_eq(s.pos, written, "reader and writer disagree on stream length");
}
/*- End of file ------------------------------------------------------------*/
