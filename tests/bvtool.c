/*
 * broadvoice - a library for the BroadVoice 16 and 32 codecs
 *
 * bvtool.c - generate signals and encode/decode them with every public
 *            codec setting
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

/*
 * Usage:
 *   bvtool gen    [options] OUTPUT.raw
 *   bvtool encode [options] INPUT.raw OUTPUT.bit
 *   bvtool decode [options] INPUT.bit OUTPUT.raw
 *   bvtool compare [options] A B
 *
 * Audio files are raw 16-bit native-endian PCM: 8 kHz for BV16, 16 kHz for
 * BV32. Run "bvtool --help" for all options.
 */

#if defined(HAVE_CONFIG_H)
#include "config.h"
#endif

#include <errno.h>
#include <getopt.h>
#include <inttypes.h>
#include <math.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#define BROADVOICE_EXPOSE_INTERNAL_STRUCTURES
#include <broadvoice.h>

#include "g192_bit_stream.h"

#define MAX_FRAME_LEN       BV32_FRAME_LEN
#define MAX_FRAME_BYTES     20
#define MAX_FRAMES_PER_CALL 64

/*- Options ----------------------------------------------------------------*/

typedef enum
{
    SIG_SILENCE,
    SIG_SINE,
    SIG_SWEEP,
    SIG_NOISE,
    SIG_SQUARE,
    SIG_IMPULSES,
    SIG_VOICED
} signal_t;

static const char *signal_names[] = {"silence", "sine", "sweep", "noise", "square", "impulses", "voiced", NULL};

/* How the codec state is obtained */
enum
{
    STATE_ALLOC,                /* xxx_init(NULL): the library allocates */
    STATE_NEW,                  /* xxx_new(): the library allocates */
    STATE_CALLER                /* xxx_init(&storage): the caller provides storage */
};

typedef struct
{
    /* gen */
    signal_t signal;
    int rate;
    double duration;
    long samples;
    double freq;
    double freq2;
    double amplitude;
    /* encode/decode */
    int codec;                  /* 16 or 32 */
    int format;                 /* ITU_CODEC_BITSTREAM_G192 or ITU_CODEC_BITSTREAM_PACKED */
    int frames_per_call;
    int state;                  /* STATE_ALLOC, STATE_NEW or STATE_CALLER */
    /* frame loss: encode writes G.192 erasure frames, decode conceals */
    const char *loss_list;
    int loss_every;
    double loss_rate;
    uint32_t seed;
    int quiet;
    /* compare */
    int compare_bytes;          /* 0 = 16-bit PCM samples, 1 = raw bytes */
    long max_diff;              /* -1 = exact */
    double min_snr;             /* < 0 = not checked */
} options_t;

static void usage(FILE *fp)
{
    fprintf(fp,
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
        "      --state alloc|new|caller  how to get the codec state: init(NULL)\n"
        "                          (default), new(), or init() on caller storage\n"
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
        MAX_FRAMES_PER_CALL);
}

static void die(const char *msg, const char *arg)
{
    if (arg)
        fprintf(stderr, "bvtool: %s: %s\n", msg, arg);
    else
        fprintf(stderr, "bvtool: %s\n", msg);
    exit(2);
}

static double parse_double(const char *s, const char *what)
{
    char *end;
    double v;

    errno = 0;
    v = strtod(s, &end);
    if (errno  ||  end == s  ||  *end != '\0')
        die(what, s);
    return v;
}

static long parse_long(const char *s, const char *what)
{
    char *end;
    long v;

    errno = 0;
    v = strtol(s, &end, 10);
    if (errno  ||  end == s  ||  *end != '\0')
        die(what, s);
    return v;
}

/*- Frame loss -------------------------------------------------------------*/

static uint32_t rng(uint32_t *seed)
{
    *seed = *seed*1664525U + 1013904223U;
    return *seed;
}

/* Is the 1-based frame lost? */
static int frame_lost(const options_t *o, long frame, uint32_t *seed)
{
    const char *p;
    long lo;
    long hi;
    char *end;

    if (o->loss_every > 0  &&  frame%o->loss_every == 0)
        return 1;
    if (o->loss_rate > 0.0  &&  (rng(seed) >> 8)/16777216.0 < o->loss_rate)
        return 1;
    for (p = o->loss_list;  p  &&  *p;  p = (*end == ',')  ?  end + 1  :  end)
    {
        lo = strtol(p, &end, 10);
        hi = lo;
        if (*end == '-')
            hi = strtol(end + 1, &end, 10);
        if (frame >= lo  &&  frame <= hi)
            return 1;
    }
    return 0;
}

static void check_loss_list(const char *list)
{
    const char *p;
    char *end;
    long lo;
    long hi;

    for (p = list;  *p;  p = end + 1)
    {
        lo = strtol(p, &end, 10);
        if (end == p  ||  lo < 1)
            die("bad --loss list", list);
        if (*end == '-')
        {
            p = end + 1;
            hi = strtol(p, &end, 10);
            if (end == p  ||  hi < lo)
                die("bad --loss list", list);
        }
        if (*end == '\0')
            break;
        if (*end != ',')
            die("bad --loss list", list);
    }
}

/*- Signal generation ------------------------------------------------------*/

static int cmd_gen(const options_t *o, const char *out_path)
{
    FILE *out;
    long len;
    long i;
    uint32_t seed;
    double phase;
    double y1;
    double y2;
    double v;
    double t;
    double f;
    int16_t s;

    len = (o->samples >= 0)  ?  o->samples  :  (long) (o->duration*o->rate + 0.5);
    if ((out = fopen(out_path, "wb")) == NULL)
        die("cannot create", out_path);
    seed = o->seed;
    phase = 0.0;
    y1 = 0.0;
    y2 = 0.0;
    for (i = 0;  i < len;  i++)
    {
        t = (double) i/o->rate;
        switch (o->signal)
        {
        case SIG_SILENCE:
            v = 0.0;
            break;
        case SIG_SINE:
            v = o->amplitude*sin(2.0*M_PI*o->freq*t);
            break;
        case SIG_SWEEP:
            f = o->freq + (o->freq2 - o->freq)*(double) i/(double) (len  ?  len  :  1);
            phase += f/o->rate;
            v = o->amplitude*sin(2.0*M_PI*phase);
            break;
        case SIG_NOISE:
            v = o->amplitude*((rng(&seed) >> 8)/8388608.0 - 1.0);
            break;
        case SIG_SQUARE:
            v = (fmod(o->freq*t, 1.0) < 0.5)  ?  o->amplitude  :  -o->amplitude;
            break;
        case SIG_IMPULSES:
            phase += o->freq/o->rate;
            v = 0.0;
            if (phase >= 1.0)
            {
                phase -= 1.0;
                v = o->amplitude;
            }
            break;
        case SIG_VOICED:
        default:
            /* Glottal pulse train with sweeping pitch through one formant */
            f = o->freq + (o->freq2 - o->freq)*(double) i/(double) (len  ?  len  :  1);
            phase += f/o->rate;
            v = 1.6*y1 - 0.8*y2;
            if (phase >= 1.0)
            {
                phase -= 1.0;
                v += o->amplitude;
            }
            y2 = y1;
            y1 = v;
            break;
        }
        if (v > 32767.0)
            v = 32767.0;
        else if (v < -32768.0)
            v = -32768.0;
        s = (int16_t) lrint(v);
        if (fwrite(&s, sizeof(s), 1, out) != 1)
            die("write failed", out_path);
    }
    if (fclose(out))
        die("write failed", out_path);
    if (!o->quiet)
        fprintf(stderr, "bvtool: generated %ld samples (%s, %d Hz)\n", len, signal_names[o->signal], o->rate);
    return 0;
}

/*- Codec wrappers ---------------------------------------------------------*/

typedef struct
{
    int codec;
    int frame_len;
    int frame_bytes;
    bv16_encode_state_t enc16_storage;
    bv16_decode_state_t dec16_storage;
    bv32_encode_state_t enc32_storage;
    bv32_decode_state_t dec32_storage;
    void *enc;
    void *dec;
    int caller_state;
} codec_t;

static void codec_open(codec_t *c, const options_t *o, int encode)
{
    memset(c, 0, sizeof(*c));
    c->codec = o->codec;
    c->caller_state = (o->state == STATE_CALLER);
    c->frame_len = (o->codec == 16)  ?  BV16_FRAME_LEN  :  BV32_FRAME_LEN;
    c->frame_bytes = (o->codec == 16)  ?  10  :  20;
    if (o->codec == 16)
    {
        if (encode)
            c->enc = (o->state == STATE_NEW)  ?  bv16_encode_new()
                   :  bv16_encode_init((o->state == STATE_CALLER)  ?  &c->enc16_storage  :  NULL);
        else
            c->dec = (o->state == STATE_NEW)  ?  bv16_decode_new()
                   :  bv16_decode_init((o->state == STATE_CALLER)  ?  &c->dec16_storage  :  NULL);
    }
    else
    {
        if (encode)
            c->enc = (o->state == STATE_NEW)  ?  bv32_encode_new()
                   :  bv32_encode_init((o->state == STATE_CALLER)  ?  &c->enc32_storage  :  NULL);
        else
            c->dec = (o->state == STATE_NEW)  ?  bv32_decode_new()
                   :  bv32_decode_init((o->state == STATE_CALLER)  ?  &c->dec32_storage  :  NULL);
    }
    if ((encode  &&  c->enc == NULL)  ||  (!encode  &&  c->dec == NULL))
        die("codec initialisation failed", NULL);
}

static void codec_close(codec_t *c)
{
    if (c->codec == 16)
    {
        if (c->enc)
            c->caller_state  ?  bv16_encode_release(c->enc)  :  bv16_encode_free(c->enc);
        if (c->dec)
            c->caller_state  ?  bv16_decode_release(c->dec)  :  bv16_decode_free(c->dec);
    }
    else
    {
        if (c->enc)
            c->caller_state  ?  bv32_encode_release(c->enc)  :  bv32_encode_free(c->enc);
        if (c->dec)
            c->caller_state  ?  bv32_decode_release(c->dec)  :  bv32_decode_free(c->dec);
    }
}

/*- Encode -----------------------------------------------------------------*/

static void write_erasure(int bits, FILE *out)
{
    int16_t frame[2 + 8*MAX_FRAME_BYTES];
    int i;

    frame[0] = 0x6B20;      /* G.192 frame erasure */
    frame[1] = (int16_t) bits;
    for (i = 0;  i < bits;  i++)
        frame[2 + i] = 0x7F;
    if (fwrite(frame, sizeof(int16_t), (size_t) bits + 2U, out) != (size_t) bits + 2U)
        die("write failed", NULL);
}

static int cmd_encode(const options_t *o, const char *in_path, const char *out_path)
{
    int16_t amp[MAX_FRAMES_PER_CALL*MAX_FRAME_LEN];
    uint8_t code[MAX_FRAMES_PER_CALL*MAX_FRAME_BYTES];
    FILE *in;
    FILE *out;
    codec_t c;
    uint32_t seed;
    long frame;
    long lost;
    int n;
    int frames;
    int bytes;
    int i;

    if ((in = fopen(in_path, "rb")) == NULL)
        die("cannot open", in_path);
    if ((out = fopen(out_path, "wb")) == NULL)
        die("cannot create", out_path);
    codec_open(&c, o, 1);
    seed = o->seed;
    frame = 0;
    lost = 0;
    while (!feof(in)  &&  !ferror(in)
           &&
           (n = (int) fread(amp, sizeof(int16_t), (size_t) o->frames_per_call*(size_t) c.frame_len, in)) > 0)
    {
        /* Pad a partial final frame with silence */
        frames = (n + c.frame_len - 1)/c.frame_len;
        for (i = n;  i < frames*c.frame_len;  i++)
            amp[i] = 0;
        bytes = (c.codec == 16)
              ?  bv16_encode(c.enc, code, amp, frames*c.frame_len)
              :  bv32_encode(c.enc, code, amp, frames*c.frame_len);
        if (bytes != frames*c.frame_bytes)
            die("encoder returned an unexpected byte count", NULL);
        for (i = 0;  i < frames;  i++)
        {
            frame++;
            if (frame_lost(o, frame, &seed))
            {
                if (o->format != ITU_CODEC_BITSTREAM_G192)
                    die("frame loss on encode needs --format g192 (packed has no erasure marker)", NULL);
                write_erasure(8*c.frame_bytes, out);
                lost++;
            }
            else
            {
                itu_codec_bitstream_write(&code[i*c.frame_bytes], 8*c.frame_bytes, o->format, out);
            }
        }
    }
    codec_close(&c);
    fclose(in);
    if (fclose(out))
        die("write failed", out_path);
    if (!o->quiet)
        fprintf(stderr, "bvtool: BV%d encoded %ld frames (%ld erased), %d per call\n", o->codec, frame, lost, o->frames_per_call);
    return 0;
}

/*- Decode -----------------------------------------------------------------*/

static void flush_batch(codec_t *c, const uint8_t *code, int frames, FILE *out)
{
    int16_t amp[MAX_FRAMES_PER_CALL*MAX_FRAME_LEN];
    int samples;

    if (frames == 0)
        return;
    samples = (c->codec == 16)
            ?  bv16_decode(c->dec, amp, code, frames*c->frame_bytes)
            :  bv32_decode(c->dec, amp, code, frames*c->frame_bytes);
    if (samples != frames*c->frame_len)
        die("decoder returned an unexpected sample count", NULL);
    if (fwrite(amp, sizeof(int16_t), (size_t) samples, out) != (size_t) samples)
        die("write failed", NULL);
}

static int cmd_decode(const options_t *o, const char *in_path, const char *out_path)
{
    uint8_t code[MAX_FRAMES_PER_CALL*MAX_FRAME_BYTES];
    int16_t amp[MAX_FRAME_LEN];
    FILE *in;
    FILE *out;
    codec_t c;
    uint32_t seed;
    int16_t bfi;
    long frame;
    long lost;
    int batched;
    int n;

    if ((in = fopen(in_path, "rb")) == NULL)
        die("cannot open", in_path);
    if ((out = fopen(out_path, "wb")) == NULL)
        die("cannot create", out_path);
    codec_open(&c, o, 0);
    seed = o->seed;
    frame = 0;
    lost = 0;
    batched = 0;
    for (;;)
    {
        n = itu_codec_bitstream_read(&code[batched*c.frame_bytes], &bfi, 8*c.frame_bytes, o->format, in);
        if (n <= 0  &&  !bfi)
            break;
        frame++;
        if (n != 8*c.frame_bytes  &&  !bfi)
        {
            fprintf(stderr, "bvtool: ignoring truncated final frame %ld\n", frame);
            break;
        }
        if (bfi  ||  frame_lost(o, frame, &seed))
        {
            /* Decode what is batched, then conceal this frame */
            flush_batch(&c, code, batched, out);
            batched = 0;
            n = (c.codec == 16)  ?  bv16_fillin(c.dec, amp, BV16_FRAME_LEN)  :  bv32_fillin(c.dec, amp, BV32_FRAME_LEN);
            if (fwrite(amp, sizeof(int16_t), (size_t) n, out) != (size_t) n)
                die("write failed", out_path);
            lost++;
            continue;
        }
        if (++batched == o->frames_per_call)
        {
            flush_batch(&c, code, batched, out);
            batched = 0;
        }
    }
    flush_batch(&c, code, batched, out);
    codec_close(&c);
    fclose(in);
    if (fclose(out))
        die("write failed", out_path);
    if (!o->quiet)
        fprintf(stderr, "bvtool: BV%d decoded %ld frames (%ld concealed), %d per call\n", o->codec, frame, lost, o->frames_per_call);
    return 0;
}

/*- Compare ----------------------------------------------------------------*/

static int cmd_compare(const options_t *o, const char *a_path, const char *b_path)
{
    FILE *a;
    FILE *b;
    long count;
    long differing;
    long first;
    long max_diff;
    long max_at;
    long diff;
    double signal;
    double noise;
    double snr;
    int16_t sa;
    int16_t sb;
    uint8_t ba[sizeof(int16_t)];
    uint8_t bb[sizeof(int16_t)];
    int ca;
    int cb;
    int ok;
    int same_length;
    size_t na;
    size_t nb;

    if ((a = fopen(a_path, "rb")) == NULL)
        die("cannot open", a_path);
    if ((b = fopen(b_path, "rb")) == NULL)
        die("cannot open", b_path);
    count = 0;
    differing = 0;
    first = -1;
    max_diff = 0;
    max_at = -1;
    signal = 0.0;
    noise = 0.0;
    if (o->compare_bytes)
    {
        for (;;)
        {
            ca = getc(a);
            cb = getc(b);
            if (ca == EOF  ||  cb == EOF)
                break;
            if (ca != cb)
            {
                if (first < 0)
                    first = count;
                differing++;
            }
            count++;
        }
        ok = (ca == EOF  &&  cb == EOF  &&  differing == 0);
        if (!o->quiet)
        {
            printf("bytes compared: %ld\n", count);
            if (ca != cb)
                printf("length: differs (%s is longer)\n", (ca == EOF)  ?  b_path  :  a_path);
            printf("differing bytes: %ld\n", differing);
            if (first >= 0)
                printf("first difference at byte %ld\n", first);
            printf("result: %s\n", ok  ?  "identical"  :  "DIFFERENT");
        }
    }
    else
    {
        for (;;)
        {
            /* Read byte counts, so an odd trailing byte is seen too */
            na = fread(ba, 1, sizeof(ba), a);
            nb = fread(bb, 1, sizeof(bb), b);
            if (na != sizeof(ba)  ||  nb != sizeof(bb))
                break;
            memcpy(&sa, ba, sizeof(sa));
            memcpy(&sb, bb, sizeof(sb));
            diff = labs((long) sa - (long) sb);
            if (diff)
            {
                if (first < 0)
                    first = count;
                differing++;
                if (diff > max_diff)
                {
                    max_diff = diff;
                    max_at = count;
                }
            }
            signal += (double) sa*sa;
            noise += (double) diff*(double) diff;
            count++;
        }
        /* The loop stops at the first short read. The lengths match only if
           both files ended there, with any odd trailing byte the same. */
        same_length = (na == nb  &&  (na == 0  ||  ba[0] == bb[0]));
        snr = (noise == 0.0)  ?  HUGE_VAL  :  ((signal == 0.0)  ?  -HUGE_VAL  :  10.0*log10(signal/noise));
        ok = same_length;
        if (o->max_diff >= 0  &&  max_diff > o->max_diff)
            ok = 0;
        /* Without any tolerance option, require bit-exact samples */
        if (o->max_diff < 0  &&  o->min_snr < 0.0  &&  differing)
            ok = 0;
        if (o->min_snr >= 0.0  &&  !(snr >= o->min_snr))
            ok = 0;
        if (!o->quiet)
        {
            printf("samples compared: %ld\n", count);
            if (!same_length)
                printf("length: differs\n");
            printf("differing samples: %ld\n", differing);
            if (first >= 0)
                printf("first difference at sample %ld\n", first);
            printf("max abs difference: %ld", max_diff);
            if (max_at >= 0)
                printf(" (at sample %ld)", max_at);
            printf("\n");
            if (isinf(snr))
                printf("snr: %s\n", (snr > 0)  ?  "inf"  :  "-inf");
            else
                printf("snr: %.2f dB\n", snr);
            printf("result: %s\n", ok  ?  ((differing == 0)  ?  "identical"  :  "within tolerance")  :  "DIFFERENT");
        }
    }
    fclose(a);
    fclose(b);
    return ok  ?  0  :  1;
}

/*- Main -------------------------------------------------------------------*/

int main(int argc, char *argv[])
{
    static const struct option long_opts[] =
    {
        {"signal", required_argument, NULL, 'S'},
        {"rate", required_argument, NULL, 'r'},
        {"duration", required_argument, NULL, 'd'},
        {"samples", required_argument, NULL, 'n'},
        {"freq", required_argument, NULL, 'f'},
        {"freq2", required_argument, NULL, 'F'},
        {"amplitude", required_argument, NULL, 'a'},
        {"codec", required_argument, NULL, 'c'},
        {"format", required_argument, NULL, 'b'},
        {"frames-per-call", required_argument, NULL, 'k'},
        {"caller-state", no_argument, NULL, 'C'},
        {"state", required_argument, NULL, 1000},
        {"loss", required_argument, NULL, 'l'},
        {"loss-every", required_argument, NULL, 'e'},
        {"loss-rate", required_argument, NULL, 'p'},
        {"type", required_argument, NULL, 't'},
        {"max-diff", required_argument, NULL, 'm'},
        {"min-snr", required_argument, NULL, 'R'},
        {"seed", required_argument, NULL, 's'},
        {"quiet", no_argument, NULL, 'q'},
        {"help", no_argument, NULL, 'h'},
        {NULL, 0, NULL, 0}
    };
    options_t o;
    const char *cmd;
    int opt;
    int i;

    if (argc < 2)
    {
        usage(stderr);
        return 2;
    }
    if (strcmp(argv[1], "-h") == 0  ||  strcmp(argv[1], "--help") == 0)
    {
        usage(stdout);
        return 0;
    }
    cmd = argv[1];

    memset(&o, 0, sizeof(o));
    o.signal = SIG_SINE;
    o.rate = 0;
    o.duration = 1.0;
    o.samples = -1;
    o.freq = 440.0;
    o.freq2 = 3000.0;
    o.amplitude = 8000.0;
    o.codec = 16;
    o.format = ITU_CODEC_BITSTREAM_G192;
    o.frames_per_call = 1;
    o.seed = 1;
    o.max_diff = -1;
    o.min_snr = -1.0;

    optind = 2;
    while ((opt = getopt_long(argc, argv, "S:r:d:n:f:F:a:c:b:k:l:e:p:t:m:R:s:qh", long_opts, NULL)) != -1)
    {
        switch (opt)
        {
        case 'S':
            for (i = 0;  signal_names[i]  &&  strcmp(signal_names[i], optarg) != 0;  i++)
                ;
            if (signal_names[i] == NULL)
                die("unknown --signal", optarg);
            o.signal = (signal_t) i;
            break;
        case 'r':
            o.rate = (int) parse_long(optarg, "bad --rate");
            if (o.rate <= 0)
                die("bad --rate", optarg);
            break;
        case 'd':
            o.duration = parse_double(optarg, "bad --duration");
            if (o.duration < 0.0)
                die("bad --duration", optarg);
            break;
        case 'n':
            o.samples = parse_long(optarg, "bad --samples");
            if (o.samples < 0)
                die("bad --samples", optarg);
            break;
        case 'f':
            o.freq = parse_double(optarg, "bad --freq");
            break;
        case 'F':
            o.freq2 = parse_double(optarg, "bad --freq2");
            break;
        case 'a':
            o.amplitude = parse_double(optarg, "bad --amplitude");
            if (o.amplitude < 0.0  ||  o.amplitude > 32767.0)
                die("bad --amplitude", optarg);
            break;
        case 'c':
            o.codec = (int) parse_long(optarg, "bad --codec");
            if (o.codec != 16  &&  o.codec != 32)
                die("--codec must be 16 or 32", optarg);
            break;
        case 'b':
            if (strcmp(optarg, "g192") == 0)
                o.format = ITU_CODEC_BITSTREAM_G192;
            else if (strcmp(optarg, "packed") == 0)
                o.format = ITU_CODEC_BITSTREAM_PACKED;
            else
                die("--format must be g192 or packed", optarg);
            break;
        case 'k':
            o.frames_per_call = (int) parse_long(optarg, "bad --frames-per-call");
            if (o.frames_per_call < 1  ||  o.frames_per_call > MAX_FRAMES_PER_CALL)
                die("--frames-per-call out of range", optarg);
            break;
        case 'C':
            o.state = STATE_CALLER;
            break;
        case 1000:
            if (strcmp(optarg, "alloc") == 0)
                o.state = STATE_ALLOC;
            else if (strcmp(optarg, "new") == 0)
                o.state = STATE_NEW;
            else if (strcmp(optarg, "caller") == 0)
                o.state = STATE_CALLER;
            else
                die("--state must be alloc, new or caller", optarg);
            break;
        case 'l':
            check_loss_list(optarg);
            o.loss_list = optarg;
            break;
        case 'e':
            o.loss_every = (int) parse_long(optarg, "bad --loss-every");
            if (o.loss_every < 1)
                die("bad --loss-every", optarg);
            break;
        case 'p':
            o.loss_rate = parse_double(optarg, "bad --loss-rate");
            if (o.loss_rate < 0.0  ||  o.loss_rate > 1.0)
                die("bad --loss-rate", optarg);
            break;
        case 't':
            if (strcmp(optarg, "pcm") == 0)
                o.compare_bytes = 0;
            else if (strcmp(optarg, "bytes") == 0)
                o.compare_bytes = 1;
            else
                die("--type must be pcm or bytes", optarg);
            break;
        case 'm':
            o.max_diff = parse_long(optarg, "bad --max-diff");
            if (o.max_diff < 0  ||  o.max_diff > 65535)
                die("bad --max-diff", optarg);
            break;
        case 'R':
            o.min_snr = parse_double(optarg, "bad --min-snr");
            if (o.min_snr < 0.0)
                die("bad --min-snr", optarg);
            break;
        case 's':
            o.seed = (uint32_t) parse_long(optarg, "bad --seed");
            break;
        case 'q':
            o.quiet = 1;
            break;
        case 'h':
            usage(stdout);
            return 0;
        default:
            usage(stderr);
            return 2;
        }
    }
    if (o.rate == 0)
        o.rate = (o.codec == 32)  ?  16000  :  8000;

    if (strcmp(cmd, "gen") == 0  &&  argc - optind == 1)
        return cmd_gen(&o, argv[optind]);
    if (strcmp(cmd, "encode") == 0  &&  argc - optind == 2)
        return cmd_encode(&o, argv[optind], argv[optind + 1]);
    if (strcmp(cmd, "decode") == 0  &&  argc - optind == 2)
        return cmd_decode(&o, argv[optind], argv[optind + 1]);
    if (strcmp(cmd, "compare") == 0  &&  argc - optind == 2)
    {
        if (o.compare_bytes  &&  (o.max_diff >= 0  ||  o.min_snr >= 0.0))
            die("--max-diff and --min-snr apply to --type pcm only", NULL);
        return cmd_compare(&o, argv[optind], argv[optind + 1]);
    }
    usage(stderr);
    return 2;
}
/*- End of file ------------------------------------------------------------*/
