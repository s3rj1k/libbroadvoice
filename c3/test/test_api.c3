// broadvoice - a library for the BroadVoice 16 and 32 codecs
//
// test_api.c3 - API, behaviour and robustness tests with synthetic signals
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

// Each test runs for both codecs.
module bvtest;
import std::io, std::math;
import broadvoice::bv16, broadvoice::bv32;

// ---- API ------------------------------------------------------------------

fn void init_on_caller_storage() @test
{
    bv16::Encoder e16;
    bv16::Decoder d16;
    bv32::Encoder e32;
    bv32::Decoder d32;
    test::@check(e16.init() == &e16);
    test::@check(d16.init() == &d16);
    test::@check(e32.init() == &e32);
    test::@check(d32.init() == &d32);
}

fn void new_and_free() @test
{
    foreach (kind : CodecKind::values)
    {
        Codec c;
        c.open(kind)!!;
        c.close();
    }
}

fn void encode_output_size() @test
{
    const FRAMES = 4;
    foreach (kind : CodecKind::values)
    {
        short[FRAMES * MAX_FRAME_LEN] amp;
        char[FRAMES * MAX_FRAME_BYTES] code;
        Codec c;
        c.open(kind)!!;
        defer c.close();
        usz len = FRAMES * kind.frame_len;
        make_signal(amp[:len], kind.sample_rate);
        test::eq(c.encode(&code, amp[:kind.frame_len]), kind.frame_bytes);
        test::eq(c.encode(&code, amp[:len]), FRAMES * kind.frame_bytes);
    }
}

fn void decode_output_size() @test
{
    const FRAMES = 4;
    foreach (kind : CodecKind::values)
    {
        short[FRAMES * MAX_FRAME_LEN] amp;
        char[FRAMES * MAX_FRAME_BYTES] code;
        Codec c;
        c.open(kind)!!;
        defer c.close();
        test::eq(c.decode(&amp, code[:kind.frame_bytes]), kind.frame_len);
        test::eq(c.decode(&amp, code[:FRAMES * kind.frame_bytes]), FRAMES * kind.frame_len);
    }
}

fn void fillin_produces_one_frame() @test
{
    foreach (kind : CodecKind::values)
    {
        short[MAX_FRAME_LEN] amp;
        Codec c;
        c.open(kind)!!;
        defer c.close();
        test::eq(c.fillin(&amp), kind.frame_len);
    }
}

<*
 Code a signal with a codec whose states come from `source`; the results go
 to code and out. Returns the number of bytes of code.
*>
fn usz round_trip(CodecKind kind, StateSource source, short[] amp, char[] code, short[] out)
{
    Codec c;
    c.open(kind, source)!!;
    defer c.close();
    usz n = c.encode(code, amp);
    test::eq(c.decode(out, code[:n]), (usz)amp.len);
    return n;
}

// However a state is obtained, it must behave the same
fn void state_sources_match() @test
{
    const FRAMES = 20;
    foreach (kind : CodecKind::values)
    {
        usz len = FRAMES * kind.frame_len;
        short[] amp = tsamples(len);
        make_signal(amp, kind.sample_rate);
        char[] code_new = tbytes(FRAMES * kind.frame_bytes);
        short[] out_new = tsamples(len);
        usz n = round_trip(kind, NEW, amp, code_new, out_new);
        foreach (source : (StateSource[]){ ALLOC, CALLER })
        {
            char[] code = tbytes(FRAMES * kind.frame_bytes);
            short[] out = tsamples(len);
            test::eq(round_trip(kind, source, amp, code, out), n);
            test::@check(same(code, code_new), "%s: %s and NEW states encode differently", kind, source);
            test::@check(same(out, out_new), "%s: %s and NEW states decode differently", kind, source);
        }
    }
}

// ---- Behaviour --------------------------------------------------------------

fn void encode_is_deterministic() @test
{
    const FRAMES = 50;
    foreach (kind : CodecKind::values)
    {
        usz len = FRAMES * kind.frame_len;
        short[] amp = tsamples(len);
        char[] code1 = tbytes(FRAMES * kind.frame_bytes);
        char[] code2 = tbytes(FRAMES * kind.frame_bytes);
        make_signal(amp, kind.sample_rate);
        Codec c1;
        Codec c2;
        c1.open(kind)!!;
        defer c1.close();
        c2.open(kind)!!;
        defer c2.close();
        test::eq(c1.encode(code1, amp), c2.encode(code2, amp));
        test::@check(same(code1, code2), "%s: two fresh encoders produced different bitstreams", kind);
    }
}

fn void multi_frame_matches_single_frame() @test
{
    const FRAMES = 50;
    foreach (kind : CodecKind::values)
    {
        usz flen = kind.frame_len;
        usz fbytes = kind.frame_bytes;
        short[] amp = tsamples(FRAMES * flen);
        short[] out1 = tsamples(FRAMES * flen);
        short[] out2 = tsamples(FRAMES * flen);
        char[] code1 = tbytes(FRAMES * fbytes);
        char[] code2 = tbytes(FRAMES * fbytes);
        make_signal(amp, kind.sample_rate);
        Codec c1;
        Codec c2;
        c1.open(kind)!!;
        defer c1.close();
        c2.open(kind)!!;
        defer c2.close();

        test::eq(c1.encode(code1, amp), FRAMES * fbytes);
        for (usz i = 0; i < FRAMES; i++)
        {
            test::eq(c2.encode(code2[i * fbytes:fbytes], amp[i * flen:flen]), fbytes);
        }
        test::@check(same(code1, code2), "%s: batched and per-frame encoding differ", kind);

        test::eq(c1.decode(out1, code1), FRAMES * flen);
        for (usz i = 0; i < FRAMES; i++)
        {
            test::eq(c2.decode(out2[i * flen:flen], code1[i * fbytes:fbytes]), flen);
        }
        test::@check(same(out1, out2), "%s: batched and per-frame decoding differ", kind);
    }
}

fn void silence_round_trip_stays_quiet() @test
{
    const FRAMES = 50;
    foreach (kind : CodecKind::values)
    {
        usz len = FRAMES * kind.frame_len;
        short[] amp = tsamples(len);
        short[] out = tsamples(len);
        char[] code = tbytes(FRAMES * kind.frame_bytes);
        round_trip(kind, NEW, amp, code, out);
        test::@check(rms(out) < 50.0, "%s: decoded silence is too loud (rms %f)", kind, rms(out));
    }
}

fn void signal_round_trip_preserves_level() @test
{
    const FRAMES = 100;
    const SKIP = 10;
    foreach (kind : CodecKind::values)
    {
        usz len = FRAMES * kind.frame_len;
        usz skip = SKIP * kind.frame_len;
        short[] amp = tsamples(len);
        short[] out = tsamples(len);
        char[] code = tbytes(FRAMES * kind.frame_bytes);
        make_signal(amp, kind.sample_rate);
        round_trip(kind, NEW, amp, code, out);

        // Ignore the start-up transient, then check the level survived coding
        double in_rms = rms(amp[skip..]);
        double out_rms = rms(out[skip..]);
        double ratio = out_rms / in_rms;
        test::@check(ratio > 0.5 && ratio < 2.0, "%s: output level drifted: in rms %f, out rms %f",
                     kind, in_rms, out_rms);
    }
}

// ---- Robustness -------------------------------------------------------------

// Encode and decode signals that drive the codec to its limits. Every frame
// must still come out at the right size, and decoding must be repeatable.
fn void extreme_signals() @test
{
    const FRAMES = 200;
    foreach (kind : CodecKind::values)
    {
        foreach (signal : ExtremeSignal::values)
        {
            usz len = FRAMES * kind.frame_len;
            short[] amp = tsamples(len);
            short[] out1 = tsamples(len);
            short[] out2 = tsamples(len);
            char[] code = tbytes(FRAMES * kind.frame_bytes);
            make_extreme_signal(amp, signal, kind.frame_len);
            Codec c1;
            Codec c2;
            c1.open(kind)!!;
            defer c1.close();
            c2.open(kind)!!;
            defer c2.close();
            usz n = c1.encode(code, amp);
            test::eq(n, FRAMES * kind.frame_bytes);
            test::eq(c1.decode(out1, code), len);
            test::eq(c2.decode(out2, code), len);
            test::@check(same(out1, out2), "%s %s: decoding the same bitstream twice differs", kind, signal);
        }
    }
}

fn void voiced_pitch_sweep() @test
{
    const FRAMES = 800;
    // A wide sweep exercises the pitch-multiple checks; one below the
    // coder's pitch range exercises pitch lag clamping
    double[2][*] sweeps = { { 70.0, 400.0 }, { 55.0, 65.0 } };
    foreach (kind : CodecKind::values)
    {
        foreach (f0 : sweeps)
        {
            usz len = FRAMES * kind.frame_len;
            short[] amp = tsamples(len);
            short[] out = tsamples(len);
            char[] code = tbytes(FRAMES * kind.frame_bytes);
            make_voiced_sweep(amp, kind.sample_rate, f0[0], f0[1]);
            test::eq(round_trip(kind, NEW, amp, code, out), FRAMES * kind.frame_bytes);
            test::@check(rms(out) > 0.1 * rms(amp), "%s %s-%s Hz: voiced signal mostly lost in coding",
                         kind, f0[0], f0[1]);
        }
    }
}

// Feed the decoder random bits, interleaved with lost frames, as a corrupted
// or hostile stream would. It must keep producing whole frames.
fn void random_bitstream_decode() @test
{
    const FRAMES = 2000;
    foreach (kind : CodecKind::values)
    {
        char[MAX_FRAME_BYTES] code;
        short[MAX_FRAME_LEN] amp;
        Codec c;
        c.open(kind)!!;
        defer c.close();
        uint seed = 42;
        for (int i = 0; i < FRAMES; i++)
        {
            foreach (&b : code[:kind.frame_bytes])
            {
                seed = seed * 1664525 + 1013904223;
                *b = (char)(seed >> 24);
            }
            usz n = i % 11 == 5 ? c.fillin(&amp) : c.decode(&amp, code[:kind.frame_bytes]);
            test::@check(n == kind.frame_len, "%s: frame %d gave %d samples", kind, i, n);
        }
    }
}

// Lose a long run of frames after loud speech: concealment must fade the
// output out rather than repeat it forever, then decoding must resume.
fn void long_frame_loss_fades_out() @test
{
    const GOOD = 50;
    const LOST = 60;
    foreach (kind : CodecKind::values)
    {
        usz flen = kind.frame_len;
        short[] amp = tsamples(GOOD * flen);
        short[] out = tsamples(GOOD * flen);
        short[] plc = tsamples(LOST * flen);
        char[] code = tbytes(GOOD * kind.frame_bytes);
        make_extreme_signal(amp, SQUARE, flen);
        Codec c;
        c.open(kind)!!;
        defer c.close();
        usz n = c.encode(code, amp);
        test::eq(c.decode(out, code[:n]), GOOD * flen);
        for (usz i = 0; i < LOST; i++) test::eq(c.fillin(plc[i * flen:flen]), flen);
        double first = rms(plc[:flen]);
        double last = rms(plc[(LOST - 1) * flen:flen]);
        test::@check(first > 0.0, "%s: concealment of a loud signal should not start silent", kind);
        test::@check(last < first / 10.0, "%s: concealment did not fade out (first rms %f, last rms %f)",
                     kind, first, last);

        // Good frames are accepted again after the loss
        test::eq(c.decode(out, code[:n]), GOOD * flen);
    }
}
