// broadvoice - a library for the BroadVoice 16 and 32 codecs
//
// bvtool.c3 - generate signals and encode/decode them with every public
//             codec setting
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

// Ported from the C library's tests/bvtool.c, with the same command line and
// output files; tests/bvtool_tests.sh and c3/tools/compare.sh run it.
//
// Usage:
//   bvtool gen    [options] OUTPUT.raw
//   bvtool encode [options] INPUT.raw OUTPUT.bit
//   bvtool decode [options] INPUT.bit OUTPUT.raw
//   bvtool compare [options] A B
//
// Audio files are raw 16-bit native-endian PCM: 8 kHz for BV16, 16 kHz for
// BV32. Run "bvtool --help" for all options.
module bvtool;
import std::io, std::math, libc;
import bvtest, g192;

const int MAX_FRAMES_PER_CALL = 64;

// Round to nearest, ties to even, as C's lrint() in the default rounding mode
extern fn long lrint(double x);

// ---- Options ----------------------------------------------------------------

enum Signal : (String name)
{
    SILENCE { "silence" },
    SINE { "sine" },
    SWEEP { "sweep" },
    NOISE { "noise" },
    SQUARE { "square" },
    IMPULSES { "impulses" },
    VOICED { "voiced" },
}

struct Options
{
    // gen
    Signal signal;
    int rate;
    double duration;
    long samples;
    double freq;
    double freq2;
    double amplitude;
    // encode/decode
    CodecKind codec;
    g192::Format format;
    usz frames_per_call;
    StateSource state;
    // frame loss: encode writes G.192 erasure frames, decode conceals
    String loss_list;
    int loss_every;
    double loss_rate;
    uint seed;
    bool quiet;
    // compare
    bool compare_bytes;     // false: 16-bit PCM samples, true: raw bytes
    long max_diff;          // -1: exact
    double min_snr;         // < 0: not checked
}

fn void usage(File* f)
{
    io::fprintf(f,
        "Usage:\n"
        "  bvtool gen    [options] OUTPUT.raw\n"
        "  bvtool encode [options] INPUT.raw OUTPUT.bit\n"
        "  bvtool decode [options] INPUT.bit OUTPUT.raw\n"
        "  bvtool compare [options] A B\n"
        "\n"
        "Audio is raw 16-bit native-endian PCM (8 kHz for BV16, 16 kHz for BV32).\n"
        "\n"
        "gen options:\n"
        "  -S, --signal NAME       silence, sine, sweep, noise, square, impulses, voiced\n"
        "                          (default sine)\n"
        "  -r, --rate HZ           sample rate (default: 8000, or 16000 with --codec 32)\n"
        "  -d, --duration SEC      length in seconds (default 1.0)\n"
        "  -n, --samples N         length in samples (overrides --duration)\n"
        "  -f, --freq HZ           tone/square/impulse frequency, sweep or voiced start\n"
        "                          pitch (default 440)\n"
        "  -F, --freq2 HZ          sweep or voiced end frequency (default 3000)\n"
        "  -a, --amplitude A       peak amplitude, 0-32767 (default 8000)\n"
        "\n"
        "encode/decode options:\n"
        "  -c, --codec 16|32       BV16 or BV32 (default 16)\n"
        "  -b, --format g192|packed  bitstream format (default g192)\n"
        "  -k, --frames-per-call N samples/bytes passed per library call, in frames\n"
        "                          (1-%d, default 1)\n"
        "      --state alloc|new|caller  how to get the codec state: the C API's\n"
        "                          init(NULL) (default), new_encoder()/new_decoder(),\n"
        "                          or init() on caller storage\n"
        "      --caller-state      same as --state caller\n"
        "\n"
        "frame loss (encode: write G.192 erasure frames; decode: conceal with fillin):\n"
        "  -l, --loss LIST         lose these 1-based frames, e.g. 5,9,20-25\n"
        "  -e, --loss-every N      lose every Nth frame\n"
        "  -p, --loss-rate P       lose each frame with probability P (0-1)\n"
        "\n"
        "compare options (exit status 0 = match, 1 = differ, 2 = error):\n"
        "  -t, --type pcm|bytes    compare as 16-bit PCM samples (default) or raw\n"
        "                          bytes, e.g. bitstreams\n"
        "  -m, --max-diff N        pcm: accept samples differing by up to N\n"
        "  -R, --min-snr DB        pcm: require SNR of B against A >= DB\n"
        "                          without -m or -R, samples must be bit-exact;\n"
        "                          lengths must always match\n"
        "\n"
        "common options:\n"
        "  -s, --seed N            random seed for noise and --loss-rate (default 1)\n"
        "  -q, --quiet             no summary on stderr\n"
        "  -h, --help              show this help\n",
        MAX_FRAMES_PER_CALL)!!;
}

fn void die(String msg, String arg = "") @noreturn
{
    if (arg != "")
    {
        io::eprintfn("bvtool: %s: %s", msg, arg);
    }
    else
    {
        io::eprintfn("bvtool: %s", msg);
    }
    libc::exit(2);
}

fn double parse_double(String s, String what)
{
    if (try v = s.to_double()) return v;
    die(what, s);
}

fn long parse_long(String s, String what)
{
    if (try v = s.to_long()) return v;
    die(what, s);
}

// ---- Frame loss -------------------------------------------------------------

fn uint rng(uint* seed)
{
    *seed = *seed * 1664525 + 1013904223;
    return *seed;
}

<*
 Parse a leading integer the way strtol() does: optional white space and
 sign, then digits. Returns the value and sets *rest to what follows, or
 returns an empty optional if there are no digits.
*>
fn long? leading_long(String s, String* rest)
{
    usz i = 0;
    while (i < s.len && (s[i] == ' ' || (s[i] >= '\t' && s[i] <= '\r'))) i++;
    bool negative = false;
    if (i < s.len && (s[i] == '+' || s[i] == '-')) negative = s[i++] == '-';
    usz digits = i;
    long v = 0;
    while (i < s.len && s[i] >= '0' && s[i] <= '9') v = v * 10 + (long)(s[i++] - '0');
    if (i == digits) return NOT_FOUND~;
    *rest = s[i..];
    return negative ? -v : v;
}

faultdef NOT_FOUND;

<*
 A list of 1-based frames and ranges: "5,9,20-25". A trailing comma is
 allowed.
*>
fn void check_loss_list(String list)
{
    String p = list;
    while (p.len > 0)
    {
        String end;
        long? lo = leading_long(p, &end);
        if (catch lo) die("bad --loss list", list);
        if (lo < 1) die("bad --loss list", list);
        if (end.len > 0 && end[0] == '-')
        {
            long? hi = leading_long(end[1..], &end);
            if (catch hi) die("bad --loss list", list);
            if (hi < lo) die("bad --loss list", list);
        }
        if (end.len == 0) break;
        if (end[0] != ',') die("bad --loss list", list);
        p = end[1..];
    }
}

<*
 Is the 1-based frame lost? Draws from the random sequence only when
 --loss-rate is set and --loss-every has not already chosen the frame.
*>
fn bool frame_lost(Options* o, long frame, uint* seed)
{
    if (o.loss_every > 0 && frame % o.loss_every == 0) return true;
    if (o.loss_rate > 0.0 && (rng(seed) >> 8) / 16777216.0 < o.loss_rate) return true;
    String p = o.loss_list;
    while (p.len > 0)
    {
        String end;
        long lo = leading_long(p, &end)!!;      // checked by check_loss_list()
        long hi = lo;
        if (end.len > 0 && end[0] == '-') hi = leading_long(end[1..], &end)!!;
        if (frame >= lo && frame <= hi) return true;
        p = end.len > 0 ? end[1..] : end;
    }
    return false;
}

// ---- Signal generation --------------------------------------------------------

fn int cmd_gen(Options* o, String out_path)
{
    long len = o.samples >= 0 ? o.samples : (long)(o.duration * o.rate + 0.5);
    File? out = file::open(out_path, "wb");
    if (catch out) die("cannot create", out_path);
    uint seed = o.seed;
    double phase = 0.0;
    double y1 = 0.0;
    double y2 = 0.0;
    short[4096] buf;
    usz buffered = 0;
    for (long i = 0; i < len; i++)
    {
        double t = (double)i / o.rate;
        double v;
        switch (o.signal)
        {
            case SILENCE:
                v = 0.0;
            case SINE:
                v = o.amplitude * math::sin(2.0 * math::PI * o.freq * t);
            case SWEEP:
                double f = o.freq + (o.freq2 - o.freq) * (double)i / (double)(len != 0 ? len : 1);
                phase += f / o.rate;
                v = o.amplitude * math::sin(2.0 * math::PI * phase);
            case NOISE:
                v = o.amplitude * ((rng(&seed) >> 8) / 8388608.0 - 1.0);
            case SQUARE:
                v = (o.freq * t) % 1.0 < 0.5 ? o.amplitude : -o.amplitude;
            case IMPULSES:
                phase += o.freq / o.rate;
                v = 0.0;
                if (phase >= 1.0)
                {
                    phase -= 1.0;
                    v = o.amplitude;
                }
            case VOICED:
                // Glottal pulse train with sweeping pitch through one formant
                double f = o.freq + (o.freq2 - o.freq) * (double)i / (double)(len != 0 ? len : 1);
                phase += f / o.rate;
                v = 1.6 * y1 - 0.8 * y2;
                if (phase >= 1.0)
                {
                    phase -= 1.0;
                    v += o.amplitude;
                }
                y2 = y1;
                y1 = v;
        }
        buf[buffered++] = (short)lrint(math::clamp(v, -32768.0, 32767.0));
        if (buffered == buf.len || i == len - 1)
        {
            if (catch bvtest::write_samples(&out, buf[:buffered])) die("write failed", out_path);
            buffered = 0;
        }
    }
    if (catch out.close()) die("write failed", out_path);
    if (!o.quiet) io::eprintfn("bvtool: generated %d samples (%s, %d Hz)", len, o.signal.name, o.rate);
    return 0;
}

// ---- Encode -------------------------------------------------------------------

fn int cmd_encode(Options* o, String in_path, String out_path)
{
    short[MAX_FRAMES_PER_CALL * bvtest::MAX_FRAME_LEN] amp;
    char[MAX_FRAMES_PER_CALL * bvtest::MAX_FRAME_BYTES] code;
    File? in = file::open(in_path, "rb");
    if (catch in) die("cannot open", in_path);
    File? out = file::open(out_path, "wb");
    if (catch out) die("cannot create", out_path);
    Codec c;
    if (catch c.open(o.codec, o.state)) die("codec initialisation failed");
    usz flen = c.frame_len();
    usz fbytes = c.frame_bytes();
    uint seed = o.seed;
    long frame = 0;
    long lost = 0;
    while (true)
    {
        usz n = bvtest::read_samples(&in, amp[:o.frames_per_call * flen]) ?? 0;
        if (n == 0) break;
        // Pad a partial final frame with silence
        usz frames = (n + flen - 1) / flen;
        amp[n:frames * flen - n] = 0;
        usz bytes = c.encode(code[:frames * fbytes], amp[:frames * flen]);
        if (bytes != frames * fbytes) die("encoder returned an unexpected byte count");
        for (usz i = 0; i < frames; i++)
        {
            frame++;
            if (frame_lost(o, frame, &seed))
            {
                if (o.format != G192) die("frame loss on encode needs --format g192 (packed has no erasure marker)");
                if (catch g192::write_erasure(&out, (int)(8 * fbytes))) die("write failed");
                lost++;
            }
            else
            {
                if (catch g192::write(&out, code[i * fbytes:fbytes], (int)(8 * fbytes), o.format)) die("write failed");
            }
        }
    }
    c.close();
    (void)in.close();
    if (catch out.close()) die("write failed", out_path);
    if (!o.quiet)
    {
        io::eprintfn("bvtool: BV%d encoded %d frames (%d erased), %d per call", o.codec.bits, frame, lost, o.frames_per_call);
    }
    return 0;
}

// ---- Decode -------------------------------------------------------------------

fn void flush_batch(Codec* c, char[] code, File* out)
{
    if (code.len == 0) return;
    short[MAX_FRAMES_PER_CALL * bvtest::MAX_FRAME_LEN] amp;
    usz frames = code.len / c.frame_bytes();
    usz samples = c.decode(amp[:frames * c.frame_len()], code);
    if (samples != frames * c.frame_len()) die("decoder returned an unexpected sample count");
    if (catch bvtest::write_samples(out, amp[:samples])) die("write failed");
}

fn int cmd_decode(Options* o, String in_path, String out_path)
{
    char[MAX_FRAMES_PER_CALL * bvtest::MAX_FRAME_BYTES] code;
    short[bvtest::MAX_FRAME_LEN] amp;
    File? in = file::open(in_path, "rb");
    if (catch in) die("cannot open", in_path);
    File? out = file::open(out_path, "wb");
    if (catch out) die("cannot create", out_path);
    Codec c;
    if (catch c.open(o.codec, o.state)) die("codec initialisation failed");
    usz fbytes = c.frame_bytes();
    int bits = (int)(8 * fbytes);
    uint seed = o.seed;
    long frame = 0;
    long lost = 0;
    usz batched = 0;
    while (true)
    {
        bool bfi;
        int n = g192::read(&in, code[batched * fbytes:fbytes], &bfi, bits, o.format) ?? 0;
        if (n <= 0 && !bfi) break;
        frame++;
        if (n != bits && !bfi)
        {
            io::eprintfn("bvtool: ignoring truncated final frame %d", frame);
            break;
        }
        if (bfi || frame_lost(o, frame, &seed))
        {
            // Decode what is batched, then conceal this frame
            flush_batch(&c, code[:batched * fbytes], &out);
            batched = 0;
            usz samples = c.fillin(&amp);
            if (catch bvtest::write_samples(&out, amp[:samples])) die("write failed", out_path);
            lost++;
            continue;
        }
        if (++batched == o.frames_per_call)
        {
            flush_batch(&c, code[:batched * fbytes], &out);
            batched = 0;
        }
    }
    flush_batch(&c, code[:batched * fbytes], &out);
    c.close();
    (void)in.close();
    if (catch out.close()) die("write failed", out_path);
    if (!o.quiet)
    {
        io::eprintfn("bvtool: BV%d decoded %d frames (%d concealed), %d per call", o.codec.bits, frame, lost, o.frames_per_call);
    }
    return 0;
}

// ---- Compare ------------------------------------------------------------------

fn int cmd_compare(Options* o, String a_path, String b_path)
{
    char[]? a = file::load_temp(a_path);
    if (catch a) die("cannot open", a_path);
    char[]? b = file::load_temp(b_path);
    if (catch b) die("cannot open", b_path);
    long differing = 0;
    long first = -1;
    bool ok;
    if (o.compare_bytes)
    {
        usz count = (usz)min(a.len, b.len);
        for (usz i = 0; i < count; i++)
        {
            if (a[i] != b[i])
            {
                if (first < 0) first = (long)i;
                differing++;
            }
        }
        ok = a.len == b.len && differing == 0;
        if (!o.quiet)
        {
            io::printfn("bytes compared: %d", count);
            if (a.len != b.len) io::printfn("length: differs (%s is longer)", a.len > b.len ? a_path : b_path);
            io::printfn("differing bytes: %d", differing);
            if (first >= 0) io::printfn("first difference at byte %d", first);
            io::printfn("result: %s", ok ? "identical" : "DIFFERENT");
        }
    }
    else
    {
        short[] sa = ((short*)a.ptr)[:a.len / 2];
        short[] sb = ((short*)b.ptr)[:b.len / 2];
        usz count = (usz)min(sa.len, sb.len);
        long max_diff = 0;
        long max_at = -1;
        double signal = 0.0;
        double noise = 0.0;
        for (usz i = 0; i < count; i++)
        {
            long diff = math::abs((long)sa[i] - (long)sb[i]);
            if (diff != 0)
            {
                if (first < 0) first = (long)i;
                differing++;
                if (diff > max_diff)
                {
                    max_diff = diff;
                    max_at = (long)i;
                }
            }
            signal += (double)sa[i] * sa[i];
            noise += (double)diff * (double)diff;
        }
        // The same length, including any odd trailing byte
        bool same_length = a.len == b.len && (a.len % 2 == 0 || a[^1] == b[^1]);
        double snr = noise == 0.0 ? double::inf : signal == 0.0 ? -double::inf : 10.0 * math::log10(signal / noise);
        ok = same_length;
        if (o.max_diff >= 0 && max_diff > o.max_diff) ok = false;
        // Without any tolerance option, require bit-exact samples
        if (o.max_diff < 0 && o.min_snr < 0.0 && differing != 0) ok = false;
        if (o.min_snr >= 0.0 && !(snr >= o.min_snr)) ok = false;
        if (!o.quiet)
        {
            io::printfn("samples compared: %d", count);
            if (!same_length) io::printn("length: differs");
            io::printfn("differing samples: %d", differing);
            if (first >= 0) io::printfn("first difference at sample %d", first);
            io::printf("max abs difference: %d", max_diff);
            if (max_at >= 0) io::printf(" (at sample %d)", max_at);
            io::printn();
            if (snr.is_inf())
            {
                io::printfn("snr: %s", snr > 0 ? "inf" : "-inf");
            }
            else
            {
                io::printfn("snr: %.2f dB", snr);
            }
            io::printfn("result: %s", ok ? (differing == 0 ? "identical" : "within tolerance") : "DIFFERENT");
        }
    }
    return ok ? 0 : 1;
}

// ---- Command line -------------------------------------------------------------

struct LongOption
{
    String name;
    bool has_arg;
    char short_name;        // 0: long only
}

const LongOption[*] LONG_OPTIONS = {
    { "signal", true, 'S' },
    { "rate", true, 'r' },
    { "duration", true, 'd' },
    { "samples", true, 'n' },
    { "freq", true, 'f' },
    { "freq2", true, 'F' },
    { "amplitude", true, 'a' },
    { "codec", true, 'c' },
    { "format", true, 'b' },
    { "frames-per-call", true, 'k' },
    { "caller-state", false, 'C' },
    { "state", true, 0 },
    { "loss", true, 'l' },
    { "loss-every", true, 'e' },
    { "loss-rate", true, 'p' },
    { "type", true, 't' },
    { "max-diff", true, 'm' },
    { "min-snr", true, 'R' },
    { "seed", true, 's' },
    { "quiet", false, 'q' },
    { "help", false, 'h' },
};

fn void bad_usage(String msg, String arg) @noreturn
{
    io::eprintfn("bvtool: %s '%s'", msg, arg);
    usage(io::stderr());
    libc::exit(2);
}

<*
 The long option for a name, exact or an unambiguous prefix (as getopt_long).
*>
fn LongOption* find_long_option(String name)
{
    LongOption* found = null;
    foreach (&opt : LONG_OPTIONS)
    {
        if (opt.name == name) return opt;
        if (opt.name.starts_with(name))
        {
            if (found != null) bad_usage("ambiguous option", name);
            found = opt;
        }
    }
    if (found == null) bad_usage("unrecognized option", name);
    return found;
}

fn void apply_option(Options* o, LongOption* opt, String arg)
{
    switch (opt.short_name)
    {
        case 'S':
            foreach (s : Signal::values)
            {
                if (s.name == arg)
                {
                    o.signal = s;
                    return;
                }
            }
            die("unknown --signal", arg);
        case 'r':
            o.rate = (int)parse_long(arg, "bad --rate");
            if (o.rate <= 0) die("bad --rate", arg);
        case 'd':
            o.duration = parse_double(arg, "bad --duration");
            if (o.duration < 0.0) die("bad --duration", arg);
        case 'n':
            o.samples = parse_long(arg, "bad --samples");
            if (o.samples < 0) die("bad --samples", arg);
        case 'f':
            o.freq = parse_double(arg, "bad --freq");
        case 'F':
            o.freq2 = parse_double(arg, "bad --freq2");
        case 'a':
            o.amplitude = parse_double(arg, "bad --amplitude");
            if (o.amplitude < 0.0 || o.amplitude > 32767.0) die("bad --amplitude", arg);
        case 'c':
            switch (parse_long(arg, "bad --codec"))
            {
                case 16: o.codec = BV16;
                case 32: o.codec = BV32;
                default: die("--codec must be 16 or 32", arg);
            }
        case 'b':
            switch (arg)
            {
                case "g192": o.format = G192;
                case "packed": o.format = PACKED;
                default: die("--format must be g192 or packed", arg);
            }
        case 'k':
            long k = parse_long(arg, "bad --frames-per-call");
            if (k < 1 || k > MAX_FRAMES_PER_CALL) die("--frames-per-call out of range", arg);
            o.frames_per_call = (usz)k;
        case 'C':
            o.state = CALLER;
        case 0:     // --state
            switch (arg)
            {
                case "alloc": o.state = ALLOC;
                case "new": o.state = NEW;
                case "caller": o.state = CALLER;
                default: die("--state must be alloc, new or caller", arg);
            }
        case 'l':
            check_loss_list(arg);
            o.loss_list = arg;
        case 'e':
            o.loss_every = (int)parse_long(arg, "bad --loss-every");
            if (o.loss_every < 1) die("bad --loss-every", arg);
        case 'p':
            o.loss_rate = parse_double(arg, "bad --loss-rate");
            if (o.loss_rate < 0.0 || o.loss_rate > 1.0) die("bad --loss-rate", arg);
        case 't':
            switch (arg)
            {
                case "pcm": o.compare_bytes = false;
                case "bytes": o.compare_bytes = true;
                default: die("--type must be pcm or bytes", arg);
            }
        case 'm':
            o.max_diff = parse_long(arg, "bad --max-diff");
            if (o.max_diff < 0 || o.max_diff > 65535) die("bad --max-diff", arg);
        case 'R':
            o.min_snr = parse_double(arg, "bad --min-snr");
            if (o.min_snr < 0.0) die("bad --min-snr", arg);
        case 's':
            o.seed = (uint)parse_long(arg, "bad --seed");
        case 'q':
            o.quiet = true;
        case 'h':
            usage(io::stdout());
            libc::exit(0);
        default:
            unreachable();
    }
}

<*
 Parse the options after the command, GNU getopt_long style: options and
 operands may be mixed, "--" ends the options. Returns the operands.
*>
fn String[] parse_options(Options* o, String[] args)
{
    String[] operands = mem::temp_array(String, (sz)args.len);
    usz count = 0;
    for (usz i = 0; i < args.len; i++)
    {
        String arg = args[i];
        if (arg == "--")
        {
            foreach (rest : args[i + 1..]) operands[count++] = rest;
            break;
        }
        if (arg.starts_with("--"))
        {
            String name = arg[2..];
            String value;
            bool has_value = false;
            if (try eq = name.index_of_char('='))
            {
                value = name[eq + 1..];
                name = name[:eq];
                has_value = true;
            }
            LongOption* opt = find_long_option(name);
            if (opt.has_arg && !has_value)
            {
                if (i + 1 >= args.len) bad_usage("option requires an argument", arg);
                value = args[++i];
            }
            else if (!opt.has_arg && has_value)
            {
                bad_usage("option doesn't allow an argument", arg);
            }
            apply_option(o, opt, value);
            continue;
        }
        if (arg.len < 2 || arg[0] != '-')
        {
            operands[count++] = arg;
            continue;
        }
        // A cluster of short options; one taking an argument ends it
        for (usz j = 1; j < arg.len; j++)
        {
            LongOption* opt = find_short_option(arg[j]);
            if (opt == null) bad_usage("invalid option", arg[j:1]);
            if (!opt.has_arg)
            {
                apply_option(o, opt, "");
                continue;
            }
            String value;
            if (j + 1 < arg.len)
            {
                value = arg[j + 1..];
            }
            else
            {
                if (i + 1 >= args.len) bad_usage("option requires an argument", arg[j:1]);
                value = args[++i];
            }
            apply_option(o, opt, value);
            break;
        }
    }
    return operands[:count];
}

<*
 The option for a short name, or null.
*>
fn LongOption* find_short_option(char c)
{
    if (c == 0) return null;
    foreach (&opt : LONG_OPTIONS)
    {
        if (opt.short_name == c) return opt;
    }
    return null;
}

fn int main(String[] args)
{
    if (args.len < 2)
    {
        usage(io::stderr());
        return 2;
    }
    if (args[1] == "-h" || args[1] == "--help")
    {
        usage(io::stdout());
        return 0;
    }
    String cmd = args[1];

    Options o = {
        .signal = SINE,
        .duration = 1.0,
        .samples = -1,
        .freq = 440.0,
        .freq2 = 3000.0,
        .amplitude = 8000.0,
        .codec = BV16,
        .format = G192,
        .frames_per_call = 1,
        .state = ALLOC,
        .seed = 1,
        .max_diff = -1,
        .min_snr = -1.0,
    };
    String[] operands = parse_options(&o, args[2..]);
    if (o.rate == 0) o.rate = o.codec.sample_rate;

    switch
    {
        case cmd == "gen" && operands.len == 1:
            return cmd_gen(&o, operands[0]);
        case cmd == "encode" && operands.len == 2:
            return cmd_encode(&o, operands[0], operands[1]);
        case cmd == "decode" && operands.len == 2:
            return cmd_decode(&o, operands[0], operands[1]);
        case cmd == "compare" && operands.len == 2:
            if (o.compare_bytes && (o.max_diff >= 0 || o.min_snr >= 0.0))
            {
                die("--max-diff and --min-snr apply to --type pcm only");
            }
            return cmd_compare(&o, operands[0], operands[1]);
    }
    usage(io::stderr());
    return 2;
}
