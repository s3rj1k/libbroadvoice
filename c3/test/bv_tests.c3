// broadvoice - a library for the BroadVoice 16 and 32 codecs
//
// bv_tests.c3 - the reference encoder/decoder command line of one codec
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

// The C3 version of tests/bv16_tests.c and tests/bv32_tests.c: built as
// bv16_tests, or as bv32_tests with -D BV32.
//
//   bv16_tests enc|dec input output [bad_frame_file]
//
// The optional bad frame file lists 1-based frame numbers to conceal on
// decode, in increasing order.
module bv_tests;
import std::io, libc;
import bvtest, g192;

const CodecKind KIND = $feature(BV32) ??? CodecKind.BV32 : CodecKind.BV16;

fn void usage(String name) @noreturn
{
    io::eprintfn("usage: %s enc|dec input output", name);
    io::eprintfn("\nFormat for speech_file:\n    Binary file of %d kHz sampled 16-bit PCM data.", KIND.sample_rate / 1000);
    io::eprintfn("\nFormat for bitstream_file per frame: ITU-T G.192 format\n"
                 "                       One (2-byte) synchronization word [0x6B21],\n"
                 "                       One (2-byte) size word,\n"
                 "                       160 words (2-byte) containing 160 bits.\n");
    libc::exit(1);
}

fn void fail(String msg, String path, int status) @noreturn
{
    io::eprintfn("error: %s %s", msg, path);
    libc::exit(status);
}

<*
 The frame numbers in a bad frame file: whitespace separated integers, up to
 the first token that is not one.
*>
fn int[] read_bad_frames(String path)
{
    char[]? text = file::load_temp(path);
    if (catch text) fail("can't read", path, 3);
    int[] frames = mem::temp_array(int, (sz)text.len / 2 + 1);
    usz count = 0;
    usz i = 0;
    while (true)
    {
        while (i < text.len && is_space(text[i])) i++;
        usz start = i;
        while (i < text.len && !is_space(text[i])) i++;
        if (i == start) break;
        int? v = ((String)text[start:i - start]).to_int();
        if (catch v) break;
        frames[count++] = v;
    }
    return frames[:count];
}

fn bool is_space(char c) => c == ' ' || (c >= '\t' && c <= '\r');

fn int main(String[] args)
{
    if (args.len != 4 && args.len != 5) usage(args[0]);
    bool enc;
    switch (args[1])
    {
        case "enc": enc = true;
        case "dec": enc = false;
        default: usage(args[0]);
    }
    File? in = file::open(args[2], "rb");
    if (catch in) fail("can't read", args[2], 2);
    File? out = file::open(args[3], "wb");
    if (catch out) fail("can't write to", args[3], 3);
    int[] bad_frames;
    if (args.len == 5) bad_frames = read_bad_frames(args[4]);

    io::eprintfn(" BroadVoice%d %s V1.0 with ITU-T G.192", KIND.bits, enc ? "Encoder" : "Decoder");
    if (enc)
    {
        io::eprintfn(" Input speech file     : %s", args[2]);
        io::eprintfn(" Output bit-stream file: %s", args[3]);
    }
    else
    {
        io::eprintfn(" Input bit-stream file : %s", args[2]);
        io::eprintfn(" Output speech file    : %s", args[3]);
    }

    Codec c;
    c.open(KIND)!!;
    short[bvtest::MAX_FRAME_LEN] x;
    char[bvtest::MAX_FRAME_BYTES] code;
    short[] frame_amp = x[:KIND.frame_len];
    char[] frame_code = code[:KIND.frame_bytes];
    int bits = (int)(8 * KIND.frame_bytes);
    int frame = 0;
    while (true)
    {
        frame++;
        if (enc)
        {
            usz n = bvtest::read_samples(&in, frame_amp) ?? 0;
            if (n == 0) break;
            frame_amp[n..] = 0;
            usz len = c.encode(frame_code, frame_amp);
            g192::write(&out, frame_code, (int)(8 * len), G192)!!;
        }
        else
        {
            bool bfi;
            int n = g192::read(&in, frame_code, &bfi, bits, G192) ?? -1;
            if (n <= 0) break;
            if (bad_frames.len > 0 && frame == bad_frames[0])
            {
                bad_frames = bad_frames[1..];
                bfi = true;
            }
            usz len = bfi ? c.fillin(frame_amp) : c.decode(frame_amp, frame_code);
            bvtest::write_samples(&out, frame_amp[:len])!!;
        }
    }
    c.close();
    io::eprintfn("\r %d %d-sample frames processed.", --frame, KIND.frame_len);
    (void)in.close();
    (void)out.close();
    io::eprintfn("\n");
    return 0;
}
