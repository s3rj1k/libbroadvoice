// broadvoice - a library for the BroadVoice 16 and 32 codecs
//
// test_bitstream.c3 - the MSB-first bit packer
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
module broadvoice;

fn uint mask(int bits) @local => bits >= 32 ? uint::max : (1u << bits) - 1;

fn void init_resets_state() @test
{
    BitstreamState s = { .bitstream = 0xDEADBEEF, .residue = 5, .pos = 7 };
    s.init();
    test::eq(s.bitstream, 0u);
    test::eq(s.residue, 0);
    test::eq(s.pos, 0);
}

fn void put_is_msb_first() @test
{
    char[4] buf;
    BitstreamState s;
    s.init();
    s.put(&buf, 0x5, 3);        // 101
    s.put(&buf, 0x1F, 5);       // 11111
    s.put(&buf, 0x3C, 8);       // 00111100
    test::eq(s.pos, 2);
    test::eq(buf[0], (char)0xBF);
    test::eq(buf[1], (char)0x3C);
}

fn void put_masks_excess_value_bits() @test
{
    char[1] buf;
    BitstreamState s;
    s.init();
    s.put(&buf, 0xFFFFFFF0, 4);     // only the low 4 bits (0000) count
    s.put(&buf, 0xF, 4);
    test::eq(s.pos, 1);
    test::eq(buf[0], (char)0x0F);
}

fn void flush_pads_partial_byte() @test
{
    char[2] buf;
    BitstreamState s;
    s.init();
    s.put(&buf, 0x5, 3);
    test::eq(s.pos, 0);
    s.flush(&buf);
    test::eq(s.pos, 1);
    test::eq(buf[0], (char)0xA0);
    test::eq(s.residue, 0);

    // Flushing an empty stream writes nothing
    s.flush(&buf);
    test::eq(s.pos, 1);
}

fn void wide_fields_round_trip() @test
{
    // Includes a 31-bit field: building its mask must not shift into the sign bit
    uint[*] values = { 0x12345678, 0xFFFFFFFF, 0x00000001, 0x80000000, 0x01ABCDEF, 0x7FFFFFFF };
    int[*] widths = { 32, 32, 25, 32, 25, 31 };
    char[64] buf;
    BitstreamState s;
    s.init();
    foreach (i, v : values)
    {
        s.put(&buf, 0x2, 3);        // misalign the next field
        s.put(&buf, v, widths[i]);
    }
    s.flush(&buf);
    int written = s.pos;

    s.init();
    foreach (i, v : values)
    {
        test::eq(s.get(&buf, 3), 0x2u);
        uint got = s.get(&buf, widths[i]);
        test::@check(got == (v & mask(widths[i])), "field %d: %d-bit value mismatch", i, widths[i]);
    }
    test::@check(s.pos == written, "reader and writer disagree on stream length");
}

fn void random_fields_round_trip() @test
{
    const FIELDS = 2000;
    uint[FIELDS] values;
    int[FIELDS] widths;
    char[FIELDS * 4 + 4] buf;
    uint seed = 1;
    for (int i = 0; i < FIELDS; i++)
    {
        seed = seed * 1664525 + 1013904223;
        widths[i] = 1 + (int)(seed >> 27);      // 1..32 bits
        seed = seed * 1664525 + 1013904223;
        values[i] = seed;
    }

    BitstreamState s;
    s.init();
    for (int i = 0; i < FIELDS; i++) s.put(&buf, values[i], widths[i]);
    s.flush(&buf);
    int written = s.pos;

    s.init();
    for (int i = 0; i < FIELDS; i++)
    {
        uint got = s.get(&buf, widths[i]);
        test::@check(got == (values[i] & mask(widths[i])), "field %d: %d-bit value mismatch", i, widths[i]);
    }
    test::@check(s.pos == written, "reader and writer disagree on stream length");
}
