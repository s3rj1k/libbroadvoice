// broadvoice - a library for the BroadVoice 16 and 32 codecs
//
// test_vectors.c3 - G.192 bitstream files, and conformance against the
//                   Broadcom reference vectors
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

// The reference vectors are not part of the source tree: fetch them with
// "make -C c3 fetch-test-data". The directory may be set with the
// BROADVOICE_TEST_DATA_DIR environment variable. When they are missing the
// conformance tests say so and pass.
module bvtest;
import std::io, libc;
import broadvoice::bv16, broadvoice::bv32;
import g192;

fn File tmpfile()
{
    CFile f = libc::tmpfile();
    test::@check(f != null, "cannot create a temporary file");
    return file::from_handle(f);
}

// ---- G.192 bitstream files --------------------------------------------------

fn void g192_round_trip() @test
{
    const BYTES = bv32::BYTES_PER_FRAME;
    char[BYTES] in;
    char[BYTES] out;
    foreach (i, &b : in) *b = (char)(i * 37 + 11);
    File f = tmpfile();
    defer (void)f.close();
    g192::write(&f, &in, (int)(8 * BYTES), G192)!!;
    test::@check(f.cursor()!! == (long)((2 + 8 * BYTES) * short::size));
    f.seek(0)!!;
    bool err;
    test::eq(g192::read(&f, &out, &err, (int)(8 * BYTES), G192)!!, (int)(8 * BYTES));
    test::eq(err, false);
    test::@check(same(in[..], out[..]));
    test::@check(g192::read(&f, &out, &err, (int)(8 * BYTES), G192)!! == -1, "reading past the end should return -1");
}

fn void g192_packed_round_trip() @test
{
    const BYTES = bv16::BYTES_PER_FRAME;
    char[BYTES] in;
    char[BYTES] out;
    foreach (i, &b : in) *b = (char)(0xA5 ^ i);
    File f = tmpfile();
    defer (void)f.close();
    g192::write(&f, &in, (int)(8 * BYTES), PACKED)!!;
    test::@check(f.cursor()!! == (long)BYTES);
    f.seek(0)!!;
    bool err;
    test::eq(g192::read(&f, &out, &err, (int)(8 * BYTES), PACKED)!!, (int)(8 * BYTES));
    test::eq(err, false);
    test::@check(same(in[..], out[..]));
}

fn void g192_erased_frame_sets_error_flag() @test
{
    const BYTES = bv16::BYTES_PER_FRAME;
    char[BYTES] out;
    File f = tmpfile();
    defer (void)f.close();
    g192::write_erasure(&f, (int)(8 * BYTES))!!;
    f.seek(0)!!;
    bool err;
    g192::read(&f, &out, &err, (int)(8 * BYTES), G192)!!;
    test::eq(err, true);
}

fn void g192_bad_sync_word_sets_error_flag() @test
{
    const BYTES = bv16::BYTES_PER_FRAME;
    short[2] header = { 0x1234, (short)(8 * BYTES) };
    char[BYTES] out;
    File f = tmpfile();
    defer (void)f.close();
    write_samples(&f, &header)!!;
    f.seek(0)!!;
    bool err;
    test::eq(g192::read(&f, &out, &err, (int)(8 * BYTES), G192)!!, 0);
    test::eq(err, true);
}

// ---- Conformance ------------------------------------------------------------

fn void? encode_stream(Codec* c, File* in, File* out)
{
    short[MAX_FRAME_LEN] amp;
    char[MAX_FRAME_BYTES] code;
    short[] frame = amp[:c.frame_len()];
    while (true)
    {
        usz n = read_samples(in, frame)!;
        if (n == 0) break;
        frame[n..] = 0;
        usz bytes = c.encode(&code, frame);
        g192::write(out, &code, (int)(8 * bytes), G192)!;
    }
}

fn void? decode_stream(Codec* c, File* in, File* out)
{
    short[MAX_FRAME_LEN] amp;
    char[MAX_FRAME_BYTES] code;
    bool bfi;
    while (g192::read(in, &code, &bfi, (int)(8 * c.frame_bytes()), G192)! > 0)
    {
        usz n = bfi ? c.fillin(&amp) : c.decode(&amp, code[:c.frame_bytes()]);
        write_samples(out, amp[:n])!;
    }
}

<*
 Encode (or decode) a reference input and require the output to equal the
 reference output byte for byte.
*>
fn void check_vector(CodecKind kind, bool encode, String input, String reference)
{
    String in_path = vector_path(input);
    String ref_path = vector_path(reference);
    File? in = file::open(in_path, "rb");
    if (catch in)
    {
        io::eprintfn("%s: skipped, reference vectors not found (%s); run \"make -C c3 fetch-test-data\"", input, in_path);
        return;
    }
    defer (void)in.close();
    char[] expected = file::load_temp(ref_path)!!;

    File out = tmpfile();
    defer (void)out.close();
    Codec c;
    c.open(kind)!!;
    defer c.close();
    if (encode)
    {
        encode_stream(&c, &in, &out)!!;
    }
    else
    {
        decode_stream(&c, &in, &out)!!;
    }

    usz len = (usz)out.cursor()!!;
    char[] actual = tbytes(len);
    out.seek(0)!!;
    test::eq((usz)out.read(actual)!!, len);
    usz i = 0;
    while (i < len && i < expected.len && actual[i] == expected[i]) i++;
    test::@check(len == expected.len, "%s: output is %d bytes, reference %s is %d bytes",
                 input, len, reference, expected.len);
    test::@check(i == len, "%s: output differs from %s at byte offset %d", input, reference, i);
}

fn void vector_bv16_encode() @test => check_vector(BV16, true, "bv16/tv.raw", "bv16/tv.bv16.ref");
fn void vector_bv16_decode() @test => check_vector(BV16, false, "bv16/tv.bv16.ref", "bv16/tv.bv16.ref.raw");
fn void vector_bv16_decode_erasures() @test => check_vector(BV16, false, "bv16/tv.bfe10.bv16", "bv16/tv.bv16.bfe10.ref.raw");
fn void vector_bv32_encode() @test => check_vector(BV32, true, "bv32/tv.raw", "bv32/tv.bv32.ref");
fn void vector_bv32_decode() @test => check_vector(BV32, false, "bv32/tv.bv32.ref", "bv32/tv.bv32.ref.raw");
fn void vector_bv32_decode_erasures() @test => check_vector(BV32, false, "bv32/tv.bfe10.bv32", "bv32/tv.bv32.bfe10.ref.raw");
