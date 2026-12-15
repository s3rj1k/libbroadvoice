// broadvoice - a library for the BroadVoice 16 and 32 codecs
//
// broadvoice_tests.c3 - encode or decode a file, 4 frames per call, timed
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

// The C3 version of tests/broadvoice_tests.c, for manual use:
//
//   broadvoice_tests <E/D> <P(packed)/I(ITU)> <bit rate> <input-file> <output-file>
//
// The time spent in the codec is reported in nanoseconds (the C version
// counts TSC cycles).
module broadvoice_tests;
import std::io, std::time, libc;
import bvtest, g192;

const usz FRAMES_PER_CALL = 4;

struct Control
{
    bool encode;
    g192::Format format;
    CodecKind kind;
    String source_file;
    String dest_file;
}

fn void fail(String msg, int status) @noreturn
{
    io::printn(msg);
    libc::exit(status);
}

fn void encode_test(Control* control)
{
    short[FRAMES_PER_CALL * bvtest::MAX_FRAME_LEN] amp;
    char[FRAMES_PER_CALL * bvtest::MAX_FRAME_BYTES] code;
    File? in = file::open(control.source_file, "rb");
    if (catch in) fail(string::tformat("Error opening %s.", control.source_file), 1);
    File? out = file::open(control.dest_file, "wb");
    if (catch out) fail(string::tformat("Error opening %s.", control.dest_file), 1);
    Codec c;
    if (catch c.open(control.kind, CALLER)) fail("Failed to initialise the encoder.", 2);
    usz flen = c.frame_len();
    usz fbytes = c.frame_bytes();

    usz frame_cnt = 0;
    NanoDuration total;
    while (true)
    {
        usz samples = bvtest::read_samples(&in, amp[:FRAMES_PER_CALL * flen]) ?? 0;
        if (samples == 0) break;
        // Pad a fractional frame out to a full one with silence
        usz frames = (samples + flen - 1) / flen;
        amp[samples:frames * flen - samples] = 0;
        Clock start = clock::now();
        usz bytes = c.encode(code[:frames * fbytes], amp[:frames * flen]);
        total += start.to_now();
        frame_cnt += frames;
        for (usz i = 0; i < frames; i++)
        {
            g192::write(&out, code[i * fbytes:fbytes], (int)(8 * bytes / frames), control.format)!!;
        }
    }
    c.close();
    (void)in.close();
    (void)out.close();
    io::printfn("%d frames encoded", frame_cnt);
    if (frame_cnt == 0) frame_cnt = 1;
    io::printfn("%d ns. %d per frame", (long)total, (long)total / (long)frame_cnt);
}

fn void decode_test(Control* control)
{
    short[FRAMES_PER_CALL * bvtest::MAX_FRAME_LEN] amp;
    char[FRAMES_PER_CALL * bvtest::MAX_FRAME_BYTES] code;
    File? in = file::open(control.source_file, "rb");
    if (catch in) fail(string::tformat("Error opening %s.", control.source_file), 1);
    File? out = file::open(control.dest_file, "wb");
    if (catch out) fail(string::tformat("Error opening %s.", control.dest_file), 1);
    Codec c;
    if (catch c.open(control.kind, CALLER)) fail("Failed to initialise the decoder.", 2);
    usz flen = c.frame_len();
    usz fbytes = c.frame_bytes();

    usz frame_cnt = 0;
    NanoDuration total;
    bool frame_error;
    usz n = 0;
    while (true)
    {
        // Read up to FRAMES_PER_CALL frames, stopping at an erased or short one
        usz frames = 0;
        usz bytes = 0;
        for (usz i = 0; i < FRAMES_PER_CALL; i++)
        {
            int bits = g192::read(&in, code[i * fbytes:fbytes], &frame_error, (int)(8 * fbytes), control.format) ?? -1;
            n = bits > 0 ? (usz)bits / 8 : 0;
            bytes += n;
            if (n == fbytes) frames++;
            if (frame_error || n != fbytes) break;
        }
        if (frame_error || bytes >= fbytes)
        {
            usz samples = 0;
            if (frame_error)
            {
                // Decode the good frames before the erased one, then conceal it
                if (frames > 0)
                {
                    Clock start = clock::now();
                    samples = c.decode(&amp, code[:bytes - fbytes]);
                    total += start.to_now();
                }
                usz k = frames > 0 ? (frames - 1) * flen : 0;
                samples += c.fillin(amp[k:flen]);
            }
            else
            {
                Clock start = clock::now();
                samples = c.decode(&amp, code[:bytes]);
                total += start.to_now();
            }
            frame_cnt += frames;
            bvtest::write_samples(&out, amp[:samples])!!;
        }
        if (!frame_error && n != fbytes) break;
    }
    c.close();
    (void)in.close();
    (void)out.close();
    io::printfn("%d frames decoded", frame_cnt);
    if (frame_cnt == 0) frame_cnt = 1;
    io::printfn("%d ns. %d per frame", (long)total, (long)total / (long)frame_cnt);
}

fn Control parse_command_line(String[] args)
{
    Control control = { .encode = args[1].compare_to_ignore_case("e") == 0 };
    switch
    {
        case args[2].compare_to_ignore_case("p") == 0:
            control.format = PACKED;
            io::printn("Encoding format = packed bitstream");
        case args[2].compare_to_ignore_case("i") == 0:
            control.format = G192;
            io::printn("Encoding format = ITU G.192 format bitstream");
        default:
            fail("Error. Encoded format must be P for packed, or I for ITU format", 1);
    }
    int bit_rate = (int)(args[3].to_long() ?? 0);
    switch (bit_rate)
    {
        case 16000:
            control.kind = BV16;
            io::printn("Sample rate = 8000 (BroadVoice16, 3.4kHz bandwidth)");
        case 32000:
            control.kind = BV32;
            io::printn("Sample rate = 16000 (BroadVoice32, 7.1kHz bandwidth)");
        default:
            fail("Error. Sample rate must be 8000 or 16000", 1);
    }
    control.source_file = args[4];
    control.dest_file = args[5];
    io::printfn("Bit rate = %d", bit_rate);
    io::printfn("Framesize = %d samples", control.kind.frame_len);
    io::printfn("Number of bits per frame = %d bits", 8 * control.kind.frame_bytes);
    io::printn();
    io::printn();
    return control;
}

fn int main(String[] args)
{
    if (args.len < 6)
    {
        io::printfn("Usage: %s <E/D> <P(packed)/I(ITU)> <bit rate> <input-file> <output-file>\n", args[0]);
        io::printn("Sample rate: 3.5kHz  = 8000");
        io::printn("             7.1kHz  = 16000");
        io::printn();
        return 1;
    }
    Control control = parse_command_line(args);
    if (control.encode)
    {
        encode_test(&control);
    }
    else
    {
        decode_test(&control);
    }
    return 0;
}
