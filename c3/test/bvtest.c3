// broadvoice - a library for the BroadVoice 16 and 32 codecs
//
// bvtest.c3 - support for the C3 tests and tools: one handle for either
//             codec, and the test signals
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
module bvtest;
import std::io, std::math, std::os::env;
import broadvoice, broadvoice::bv16, broadvoice::bv32;

const usz MAX_FRAME_LEN = bv32::FRSZ;
const usz MAX_FRAME_BYTES = bv32::BYTES_PER_FRAME;

enum CodecKind : (int bits, usz frame_len, usz frame_bytes, int sample_rate)
{
    BV16 { 16, bv16::FRSZ, bv16::BYTES_PER_FRAME, 8000 },
    BV32 { 32, bv32::FRSZ, bv32::BYTES_PER_FRAME, 16000 },
}

// How a codec state is obtained
enum StateSource
{
    ALLOC,          // the C API's init(NULL): the library allocates
    NEW,            // new_encoder()/new_decoder()
    CALLER,         // init() on storage the caller provides
}

<*
 An encoder and a decoder of either codec. Open it in place: with
 StateSource.CALLER the states live inside the handle.
*>
struct Codec
{
    CodecKind kind;
    StateSource source;
    bv16::Encoder* enc16;
    bv16::Decoder* dec16;
    bv32::Encoder* enc32;
    bv32::Decoder* dec32;
    bv16::Encoder enc16_storage;
    bv16::Decoder dec16_storage;
    bv32::Encoder enc32_storage;
    bv32::Decoder dec32_storage;
}

fn void? Codec.open(&self, CodecKind kind, StateSource source = NEW)
{
    *self = { .kind = kind, .source = source };
    switch (kind)
    {
        case BV16:
            switch (source)
            {
                case ALLOC:
                    self.enc16 = bv16::bv16_encode_init(null);
                    self.dec16 = bv16::bv16_decode_init(null);
                case NEW:
                    self.enc16 = bv16::new_encoder()!;
                    self.dec16 = bv16::new_decoder()!;
                case CALLER:
                    self.enc16 = self.enc16_storage.init();
                    self.dec16 = self.dec16_storage.init();
            }
            if (self.enc16 == null || self.dec16 == null) return broadvoice::OUT_OF_MEMORY~;
        case BV32:
            switch (source)
            {
                case ALLOC:
                    self.enc32 = bv32::bv32_encode_init(null);
                    self.dec32 = bv32::bv32_decode_init(null);
                case NEW:
                    self.enc32 = bv32::new_encoder()!;
                    self.dec32 = bv32::new_decoder()!;
                case CALLER:
                    self.enc32 = self.enc32_storage.init();
                    self.dec32 = self.dec32_storage.init();
            }
            if (self.enc32 == null || self.dec32 == null) return broadvoice::OUT_OF_MEMORY~;
    }
}

fn void Codec.close(&self)
{
    switch (self.source)
    {
        case ALLOC:
            switch (self.kind)
            {
                case BV16:
                    bv16::bv16_encode_free(self.enc16);
                    bv16::bv16_decode_free(self.dec16);
                case BV32:
                    bv32::bv32_encode_free(self.enc32);
                    bv32::bv32_decode_free(self.dec32);
            }
        case NEW:
            switch (self.kind)
            {
                case BV16:
                    self.enc16.free();
                    self.dec16.free();
                case BV32:
                    self.enc32.free();
                    self.dec32.free();
            }
        case CALLER:
            break;
    }
}

fn usz Codec.frame_len(&self) @inline => self.kind.frame_len;
fn usz Codec.frame_bytes(&self) @inline => self.kind.frame_bytes;

<*
 Encode whole frames; returns the number of bytes written.
*>
fn usz Codec.encode(&self, char[] out, short[] amp)
{
    switch (self.kind)
    {
        case BV16: return self.enc16.encode(out, amp);
        case BV32: return self.enc32.encode(out, amp);
    }
}

<*
 Decode whole frames; returns the number of samples written.
*>
fn usz Codec.decode(&self, short[] amp, char[] code)
{
    switch (self.kind)
    {
        case BV16: return self.dec16.decode(amp, code);
        case BV32: return self.dec32.decode(amp, code);
    }
}

<*
 Conceal one lost frame; returns the number of samples written.
*>
fn usz Codec.fillin(&self, short[] amp)
{
    switch (self.kind)
    {
        case BV16: return self.dec16.fillin(amp);
        case BV32: return self.dec32.fillin(amp);
    }
}

// ---- Test signals ---------------------------------------------------------

<*
 A deterministic, speech-ish test signal: two tones plus some noise.
*>
fn void make_signal(short[] amp, int sample_rate)
{
    uint seed = 12345;
    foreach (i, &a : amp)
    {
        double t = (double)i / sample_rate;
        seed = seed * 1103515245 + 12345;
        double v = 6000.0 * math::sin(2.0 * math::PI * 300.0 * t)
                 + 3000.0 * math::sin(2.0 * math::PI * 1100.0 * t)
                 + (double)((int)(seed >> 16) % 500);
        *a = (short)v;
    }
}

fn double rms(short[] amp)
{
    double sum = 0.0;
    foreach (a : amp) sum += (double)a * a;
    return math::sqrt(sum / amp.len);
}

enum ExtremeSignal
{
    SQUARE,         // full scale square wave
    NOISE,          // full scale white noise
    IMPULSES,       // isolated full scale clicks in silence
    BURSTS,         // alternating silence and full scale noise
    RAMP,           // slow fade in from silence to full scale
}

fn void make_extreme_signal(short[] amp, ExtremeSignal kind, usz flen)
{
    uint seed = 987654321;
    foreach (i, &a : amp)
    {
        seed = seed * 1664525 + 1013904223;
        switch (kind)
        {
            case SQUARE: *a = (i / 20) % 2 == 1 ? short::max : short::min;
            case NOISE: *a = (short)(seed >> 16);
            case IMPULSES: *a = (usz)i % (7 * flen) == 3 ? short::max : 0;
            case BURSTS: *a = ((usz)i / (15 * flen)) % 2 == 1 ? (short)(seed >> 16) : 0;
            case RAMP: *a = (short)((double)i / amp.len * 32767.0 * math::sin(2.0 * math::PI * i / 37.0));
        }
    }
}

<*
 A voiced, speech-like signal: a glottal pulse train with a sweeping pitch,
 shaped by a single formant resonance.
*>
fn void make_voiced_sweep(short[] amp, int sample_rate, double f0_start, double f0_end)
{
    double phase = 0.0;
    double y1 = 0.0;
    double y2 = 0.0;
    foreach (i, &a : amp)
    {
        phase += (f0_start + (f0_end - f0_start) * i / amp.len) / sample_rate;
        double y = 1.6 * y1 - 0.8 * y2;
        if (phase >= 1.0)
        {
            phase -= 1.0;
            y += 20000.0;
        }
        y2 = y1;
        y1 = y;
        *a = (short)math::clamp(y, -32768.0, 32767.0);
    }
}

// ---- Files ----------------------------------------------------------------

const String DEFAULT_TEST_DATA_DIR = "../test-data/broadcom/floating";

<*
 Path of a Broadcom reference vector, in the temporary allocator. The
 directory comes from BROADVOICE_TEST_DATA_DIR.
*>
fn String vector_path(String name)
{
    String dir = env::tget_var("BROADVOICE_TEST_DATA_DIR") ?? DEFAULT_TEST_DATA_DIR;
    if (dir == "") dir = DEFAULT_TEST_DATA_DIR;
    return string::tformat("%s/%s", dir, name);
}

<*
 Read 16-bit samples; returns how many whole samples were read (an odd
 trailing byte is consumed but not counted, like fread() of int16_t).
*>
fn usz? read_samples(File* f, short[] amp)
{
    char[] bytes = ((char*)amp.ptr)[:amp.len * short::size];
    usz total = 0;
    while (total < bytes.len)
    {
        usz n = (usz)f.read(bytes[total..])!;
        if (n == 0) break;
        total += n;
    }
    return total / short::size;
}

fn void? write_samples(File* f, short[] amp)
{
    f.write(((char*)amp.ptr)[:amp.len * short::size])!;
}

// ---- Buffers ----------------------------------------------------------------

<*
 n zeroed samples / bytes in the temporary allocator (reset after each test).
*>
macro short[] tsamples(usz n) => mem::temp_array(short, (sz)n);
macro char[] tbytes(usz n) => mem::temp_array(char, (sz)n);

<*
 Do two slices hold the same elements?
*>
macro bool same(a, b) => a.len == b.len && mem::equals(a, b);
