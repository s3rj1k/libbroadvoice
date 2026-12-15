// broadvoice - a library for the BroadVoice 16 and 32 codecs
//
// test_capi.c3 - the C ABI layer (capi.c3) over the C3 API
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

// The C functions are called here as C3 functions. The C test suite
// (tests/) exercises the same functions from C, through the libraries.
module bvtest::capi_tests;
import broadvoice, broadvoice::bv16, broadvoice::bv32;
import bvtest;

fn void bv16_init_on_caller_storage() @test
{
    bv16::Encoder e;
    bv16::Decoder d;
    test::@check(bv16::bv16_encode_init(&e) == &e);
    test::@check(bv16::bv16_decode_init(&d) == &d);
    test::eq(bv16::bv16_encode_release(&e), 0);
    test::eq(bv16::bv16_decode_release(&d), 0);
}

fn void bv32_init_on_caller_storage() @test
{
    bv32::Encoder e;
    bv32::Decoder d;
    test::@check(bv32::bv32_encode_init(&e) == &e);
    test::@check(bv32::bv32_decode_init(&d) == &d);
    test::eq(bv32::bv32_encode_release(&e), 0);
    test::eq(bv32::bv32_decode_release(&d), 0);
}

fn void init_null_and_new_allocate() @test
{
    bv16::Encoder* e16 = bv16::bv16_encode_init(null);
    bv16::Decoder* d16 = bv16::bv16_decode_init(null);
    bv32::Encoder* e32 = bv32::bv32_encode_new();
    bv32::Decoder* d32 = bv32::bv32_decode_new();
    test::@check(e16 != null && d16 != null && e32 != null && d32 != null);
    test::eq(bv16::bv16_encode_free(e16), 0);
    test::eq(bv16::bv16_decode_free(d16), 0);
    test::eq(bv32::bv32_encode_free(e32), 0);
    test::eq(bv32::bv32_decode_free(d32), 0);
}

// Encoding and decoding through the C functions must equal the C3 methods
fn void bv16_c_calls_match_methods() @test
{
    const FRAMES = 20;
    short[FRAMES * bv16::FRSZ] amp;
    short[FRAMES * bv16::FRSZ] out_c;
    short[FRAMES * bv16::FRSZ] out_c3;
    char[FRAMES * bv16::BYTES_PER_FRAME] code_c;
    char[FRAMES * bv16::BYTES_PER_FRAME] code_c3;
    short[bv16::FRSZ] plc_c;
    short[bv16::FRSZ] plc_c3;
    bvtest::make_signal(&amp, 8000);

    bv16::Encoder e;
    bv16::Decoder d;
    test::@check(bv16::bv16_encode(bv16::bv16_encode_init(&e), &code_c, &amp, amp.len) == code_c.len);
    test::@check(bv16::bv16_decode(bv16::bv16_decode_init(&d), &out_c, &code_c, code_c.len) == out_c.len);
    test::@check(bv16::bv16_fillin(&d, &plc_c, plc_c.len) == plc_c.len);

    test::eq(e.init().encode(&code_c3, &amp), (usz)code_c3.len);
    test::eq(d.init().decode(&out_c3, &code_c3), (usz)out_c3.len);
    test::eq(d.fillin(&plc_c3), (usz)plc_c3.len);

    test::@check(code_c == code_c3, "bv16_encode() differs from Encoder.encode()");
    test::@check(out_c == out_c3, "bv16_decode() differs from Decoder.decode()");
    test::@check(plc_c == plc_c3, "bv16_fillin() differs from Decoder.fillin()");
}

fn void bv32_c_calls_match_methods() @test
{
    const FRAMES = 20;
    short[FRAMES * bv32::FRSZ] amp;
    short[FRAMES * bv32::FRSZ] out_c;
    short[FRAMES * bv32::FRSZ] out_c3;
    char[FRAMES * bv32::BYTES_PER_FRAME] code_c;
    char[FRAMES * bv32::BYTES_PER_FRAME] code_c3;
    short[bv32::FRSZ] plc_c;
    short[bv32::FRSZ] plc_c3;
    bvtest::make_signal(&amp, 16000);

    bv32::Encoder e;
    bv32::Decoder d;
    test::@check(bv32::bv32_encode(bv32::bv32_encode_init(&e), &code_c, &amp, amp.len) == code_c.len);
    test::@check(bv32::bv32_decode(bv32::bv32_decode_init(&d), &out_c, &code_c, code_c.len) == out_c.len);
    test::@check(bv32::bv32_fillin(&d, &plc_c, plc_c.len) == plc_c.len);

    test::eq(e.init().encode(&code_c3, &amp), (usz)code_c3.len);
    test::eq(d.init().decode(&out_c3, &code_c3), (usz)out_c3.len);
    test::eq(d.fillin(&plc_c3), (usz)plc_c3.len);

    test::@check(code_c == code_c3, "bv32_encode() differs from Encoder.encode()");
    test::@check(out_c == out_c3, "bv32_decode() differs from Decoder.decode()");
    test::@check(plc_c == plc_c3, "bv32_fillin() differs from Decoder.fillin()");
}

fn void bitstream_init_null_returns_null() @test
{
    test::@check(broadvoice::c_bitstream_init(null) == null);
}

fn void bitstream_c_calls_match_methods() @test
{
    char[8] buf_c;
    char[8] buf_c3;
    BitstreamState s_c;
    BitstreamState s_c3;
    broadvoice::c_bitstream_init(&s_c);
    s_c3.init();
    broadvoice::c_bitstream_put(&s_c, &buf_c, 0x5, 3);
    broadvoice::c_bitstream_put(&s_c, &buf_c, 0x12345, 20);
    broadvoice::c_bitstream_flush(&s_c, &buf_c);
    s_c3.put(&buf_c3, 0x5, 3);
    s_c3.put(&buf_c3, 0x12345, 20);
    s_c3.flush(&buf_c3);
    test::@check(buf_c == buf_c3);
    test::eq(s_c.pos, s_c3.pos);

    broadvoice::c_bitstream_init(&s_c);
    test::eq(broadvoice::c_bitstream_get(&s_c, &buf_c, 3), 0x5u);
    test::eq(broadvoice::c_bitstream_get(&s_c, &buf_c, 20), 0x12345u);
}

fn void bv32_bitpack_matches_method() @test
{
    bv32::BitStream bs;
    foreach (i, &q : bs.qvidx) *q = (short)(i * 3 % 64);
    bs.gidx = { 7, 30 };
    char[bv32::BYTES_PER_FRAME] packed_c;
    char[bv32::BYTES_PER_FRAME] packed_c3;
    test::eq(bv32::c_bitpack(&packed_c, &bs), (int)bv32::BYTES_PER_FRAME);
    test::eq(bs.pack(&packed_c3), bv32::BYTES_PER_FRAME);
    test::@check(packed_c == packed_c3);
}
