// broadvoice - a library for the BroadVoice 16 and 32 codecs
//
// test_tables.c3 - decoder safeguards that need altered codebooks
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

// Some decoder safeguards cannot be triggered by any bitstream, because the
// codebooks never contain values that need them. The pitch tap codebooks
// are mutable globals (the C test suite replaces them by symbol
// interposition), so these tests alter an entry and restore the table
// afterwards.
//
// The decoder halves the three taps of an entry and clamps their sum
// ("bss") to [0, 1] before using it to track periodicity. Real codebook
// entries sum to at most about 0.98 after halving; entry 0 is made to sum
// to 1.5.

module broadvoice::bv16;

fn void pitch_taps_above_unity_are_clamped() @test
{
    Float[PPCBSZ * 9] saved = bv16_pp9cb;
    defer bv16_pp9cb = saved;
    bv16_pp9cb[:3] = 1.0;

    Decoder d;
    d.init();
    char[BYTES_PER_FRAME] code;         // all-zero frames select tap entry 0
    short[FRSZ] amp;
    for (int i = 0; i < 50; i++) test::eq(d.decode(&amp, &code), (usz)FRSZ);
    test::@check(d.per <= 1.0, "periodicity %f exceeds 1: tap sum was not clamped", d.per);
    test::@check(d.per > 0.99, "periodicity %f should converge to the clamped value 1", d.per);
}

module broadvoice::bv32;

fn void pitch_taps_above_unity_are_clamped() @test
{
    Float[PPCBSZ * 9] saved = bv32_pp9cb;
    defer bv32_pp9cb = saved;
    bv32_pp9cb[:3] = 1.0;

    Decoder d;
    d.init();
    char[BYTES_PER_FRAME] code;
    short[FRSZ] amp;
    for (int i = 0; i < 50; i++) test::eq(d.decode(&amp, &code), (usz)FRSZ);
    test::@check(d.per <= 1.0, "periodicity %f exceeds 1: tap sum was not clamped", d.per);
    test::@check(d.per > 0.99, "periodicity %f should converge to the clamped value 1", d.per);
}
