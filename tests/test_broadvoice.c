/*
 * broadvoice - a library for the BroadVoice 16 and 32 codecs
 *
 * test_broadvoice.c - Criterion based unit and conformance tests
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
 * Two groups of tests live here:
 *
 *  - Self-contained tests, which exercise the codec API with synthetic
 *    signals and always run.
 *
 *  - Conformance tests, which compare encoder/decoder output bit-exactly
 *    against the Broadcom reference vectors. The vectors are not part of
 *    the source tree; fetch them with "make -C c3 fetch-test-data". When they are
 *    missing these tests are skipped. The vector directory may be overridden
 *    with the BROADVOICE_TEST_DATA_DIR environment variable.
 */

#if defined(HAVE_CONFIG_H)
#include "config.h"
#endif

#include <errno.h>
#include <inttypes.h>
#include <math.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#include <criterion/criterion.h>
#include <criterion/parameterized.h>

#define BROADVOICE_EXPOSE_INTERNAL_STRUCTURES
#include <broadvoice.h>

#include "g192_bit_stream.h"

#if !defined(TEST_DATA_DIR)
#define TEST_DATA_DIR "../test-data/broadcom/floating"
#endif

#define BV16_FRAME_BYTES    10
#define BV32_FRAME_BYTES    20
#define MAX_FRAME_LEN       BV32_FRAME_LEN
#define MAX_FRAME_BYTES     BV32_FRAME_BYTES

/*- Codec abstraction ------------------------------------------------------*/

typedef struct
{
    int rate;
    void *enc;
    void *dec;
} codec_t;

static int frame_len(int rate)
{
    return (rate == 16000)  ?  BV16_FRAME_LEN  :  BV32_FRAME_LEN;
}

static int frame_bytes(int rate)
{
    return (rate == 16000)  ?  BV16_FRAME_BYTES  :  BV32_FRAME_BYTES;
}

static void codec_open(codec_t *c, int rate)
{
    c->rate = rate;
    if (rate == 16000)
    {
        c->enc = bv16_encode_init(NULL);
        c->dec = bv16_decode_init(NULL);
    }
    else
    {
        c->enc = bv32_encode_init(NULL);
        c->dec = bv32_decode_init(NULL);
    }
    cr_assert_not_null(c->enc, "encoder init failed");
    cr_assert_not_null(c->dec, "decoder init failed");
}

static void codec_close(codec_t *c)
{
    if (c->rate == 16000)
    {
        bv16_encode_free(c->enc);
        bv16_decode_free(c->dec);
    }
    else
    {
        bv32_encode_free(c->enc);
        bv32_decode_free(c->dec);
    }
}

static int codec_encode(codec_t *c, uint8_t *out, const int16_t *amp, int len)
{
    if (c->rate == 16000)
        return bv16_encode(c->enc, out, amp, len);
    return bv32_encode(c->enc, out, amp, len);
}

static int codec_decode(codec_t *c, int16_t *amp, const uint8_t *in, int len)
{
    if (c->rate == 16000)
        return bv16_decode(c->dec, amp, in, len);
    return bv32_decode(c->dec, amp, in, len);
}

static int codec_fillin(codec_t *c, int16_t *amp)
{
    if (c->rate == 16000)
        return bv16_fillin(c->dec, amp, BV16_FRAME_LEN);
    return bv32_fillin(c->dec, amp, BV32_FRAME_LEN);
}

/*- Signal helpers ---------------------------------------------------------*/

/* A deterministic, speech-ish test signal: two tones plus some noise. */
static void make_signal(int16_t *amp, int len, int sample_rate)
{
    uint32_t seed = 12345;
    int i;

    for (i = 0;  i < len;  i++)
    {
        double t = (double) i/sample_rate;
        double v;

        seed = seed*1103515245 + 12345;
        v = 6000.0*sin(2.0*M_PI*300.0*t)
          + 3000.0*sin(2.0*M_PI*1100.0*t)
          + (double) ((int32_t) (seed >> 16) % 500);
        amp[i] = (int16_t) v;
    }
}

static double rms(const int16_t *amp, int len)
{
    double sum = 0.0;
    int i;

    for (i = 0;  i < len;  i++)
        sum += (double) amp[i]*amp[i];
    return sqrt(sum/len);
}

/*- Rate parameters --------------------------------------------------------*/

static int rates[] = {16000, 32000};

/* Each parameterized test needs its own generator; declare one and the test. */
#define RATE_TEST(name) \
    ParameterizedTestParameters(api, name) \
    { \
        return cr_make_param_array(int, rates, sizeof(rates)/sizeof(rates[0])); \
    } \
    ParameterizedTest(int *rate, api, name)

/*- API tests --------------------------------------------------------------*/

RATE_TEST(init_with_caller_storage)
{
    if (*rate == 16000)
    {
        bv16_encode_state_t es;
        bv16_decode_state_t ds;

        cr_assert_eq(bv16_encode_init(&es), &es);
        cr_assert_eq(bv16_decode_init(&ds), &ds);
        cr_assert_eq(bv16_encode_release(&es), 0);
        cr_assert_eq(bv16_decode_release(&ds), 0);
    }
    else
    {
        bv32_encode_state_t es;
        bv32_decode_state_t ds;

        cr_assert_eq(bv32_encode_init(&es), &es);
        cr_assert_eq(bv32_decode_init(&ds), &ds);
        cr_assert_eq(bv32_encode_release(&es), 0);
        cr_assert_eq(bv32_decode_release(&ds), 0);
    }
}

RATE_TEST(init_allocates_and_free)
{
    codec_t c;

    codec_open(&c, *rate);
    codec_close(&c);
}

RATE_TEST(encode_output_size)
{
    enum { FRAMES = 4 };
    int16_t amp[FRAMES*MAX_FRAME_LEN];
    uint8_t code[FRAMES*MAX_FRAME_BYTES];
    codec_t c;
    int n;

    codec_open(&c, *rate);
    make_signal(amp, FRAMES*frame_len(*rate), (*rate == 16000)  ?  8000  :  16000);

    n = codec_encode(&c, code, amp, frame_len(*rate));
    cr_assert_eq(n, frame_bytes(*rate), "one frame should encode to %d bytes, got %d", frame_bytes(*rate), n);

    n = codec_encode(&c, code, amp, FRAMES*frame_len(*rate));
    cr_assert_eq(n, FRAMES*frame_bytes(*rate), "%d frames should encode to %d bytes, got %d",
                 FRAMES, FRAMES*frame_bytes(*rate), n);
    codec_close(&c);
}

RATE_TEST(decode_output_size)
{
    enum { FRAMES = 4 };
    int16_t amp[FRAMES*MAX_FRAME_LEN];
    uint8_t code[FRAMES*MAX_FRAME_BYTES];
    codec_t c;
    int n;

    codec_open(&c, *rate);
    memset(code, 0, sizeof(code));

    n = codec_decode(&c, amp, code, frame_bytes(*rate));
    cr_assert_eq(n, frame_len(*rate), "one frame should decode to %d samples, got %d", frame_len(*rate), n);

    n = codec_decode(&c, amp, code, FRAMES*frame_bytes(*rate));
    cr_assert_eq(n, FRAMES*frame_len(*rate), "%d frames should decode to %d samples, got %d",
                 FRAMES, FRAMES*frame_len(*rate), n);
    codec_close(&c);
}

RATE_TEST(fillin_produces_one_frame)
{
    int16_t amp[MAX_FRAME_LEN];
    codec_t c;

    codec_open(&c, *rate);
    cr_assert_eq(codec_fillin(&c, amp), frame_len(*rate));
    codec_close(&c);
}

/* A state from xxx_new() must behave exactly like one from xxx_init(NULL) */
RATE_TEST(new_matches_init_null)
{
    enum { FRAMES = 20 };
    int16_t amp[FRAMES*MAX_FRAME_LEN];
    int16_t out1[FRAMES*MAX_FRAME_LEN];
    int16_t out2[FRAMES*MAX_FRAME_LEN];
    uint8_t code1[FRAMES*MAX_FRAME_BYTES];
    uint8_t code2[FRAMES*MAX_FRAME_BYTES];
    codec_t c;
    void *enc;
    void *dec;
    int len;
    int n;

    len = FRAMES*frame_len(*rate);
    make_signal(amp, len, (*rate == 16000)  ?  8000  :  16000);
    codec_open(&c, *rate);
    if (*rate == 16000)
    {
        cr_assert_not_null(enc = bv16_encode_new());
        cr_assert_not_null(dec = bv16_decode_new());
        n = bv16_encode(enc, code2, amp, len);
        cr_assert_eq(bv16_decode(dec, out2, code2, n), len);
        bv16_encode_free(enc);
        bv16_decode_free(dec);
    }
    else
    {
        cr_assert_not_null(enc = bv32_encode_new());
        cr_assert_not_null(dec = bv32_decode_new());
        n = bv32_encode(enc, code2, amp, len);
        cr_assert_eq(bv32_decode(dec, out2, code2, n), len);
        bv32_encode_free(enc);
        bv32_decode_free(dec);
    }
    cr_assert_eq(codec_encode(&c, code1, amp, len), n);
    cr_assert_eq(codec_decode(&c, out1, code1, n), len);
    cr_assert_arr_eq(code1, code2, (size_t) n, "new() and init(NULL) states encode differently");
    cr_assert_arr_eq(out1, out2, (size_t) len*sizeof(int16_t), "new() and init(NULL) states decode differently");
    codec_close(&c);
}

/*- Behaviour tests --------------------------------------------------------*/

RATE_TEST(encode_is_deterministic)
{
    enum { FRAMES = 50 };
    int16_t amp[FRAMES*MAX_FRAME_LEN];
    uint8_t code1[FRAMES*MAX_FRAME_BYTES];
    uint8_t code2[FRAMES*MAX_FRAME_BYTES];
    codec_t c1;
    codec_t c2;
    int len;
    int n1;
    int n2;

    len = FRAMES*frame_len(*rate);
    make_signal(amp, len, (*rate == 16000)  ?  8000  :  16000);
    codec_open(&c1, *rate);
    codec_open(&c2, *rate);
    n1 = codec_encode(&c1, code1, amp, len);
    n2 = codec_encode(&c2, code2, amp, len);
    cr_assert_eq(n1, n2);
    cr_assert_arr_eq(code1, code2, (size_t) n1, "two fresh encoders produced different bitstreams");
    codec_close(&c1);
    codec_close(&c2);
}

RATE_TEST(multi_frame_matches_single_frame)
{
    enum { FRAMES = 50 };
    int16_t amp[FRAMES*MAX_FRAME_LEN];
    int16_t out1[FRAMES*MAX_FRAME_LEN];
    int16_t out2[FRAMES*MAX_FRAME_LEN];
    uint8_t code1[FRAMES*MAX_FRAME_BYTES];
    uint8_t code2[FRAMES*MAX_FRAME_BYTES];
    codec_t c1;
    codec_t c2;
    int flen;
    int fbytes;
    int i;

    flen = frame_len(*rate);
    fbytes = frame_bytes(*rate);
    make_signal(amp, FRAMES*flen, (*rate == 16000)  ?  8000  :  16000);
    codec_open(&c1, *rate);
    codec_open(&c2, *rate);

    cr_assert_eq(codec_encode(&c1, code1, amp, FRAMES*flen), FRAMES*fbytes);
    for (i = 0;  i < FRAMES;  i++)
        cr_assert_eq(codec_encode(&c2, &code2[i*fbytes], &amp[i*flen], flen), fbytes);
    cr_assert_arr_eq(code1, code2, (size_t) (FRAMES*fbytes), "batched and per-frame encoding differ");

    cr_assert_eq(codec_decode(&c1, out1, code1, FRAMES*fbytes), FRAMES*flen);
    for (i = 0;  i < FRAMES;  i++)
        cr_assert_eq(codec_decode(&c2, &out2[i*flen], &code1[i*fbytes], fbytes), flen);
    cr_assert_arr_eq(out1, out2, (size_t) (FRAMES*flen)*sizeof(int16_t), "batched and per-frame decoding differ");

    codec_close(&c1);
    codec_close(&c2);
}

RATE_TEST(silence_round_trip_stays_quiet)
{
    enum { FRAMES = 50 };
    int16_t amp[FRAMES*MAX_FRAME_LEN];
    int16_t out[FRAMES*MAX_FRAME_LEN];
    uint8_t code[FRAMES*MAX_FRAME_BYTES];
    codec_t c;
    int len;
    int n;

    len = FRAMES*frame_len(*rate);
    memset(amp, 0, sizeof(amp));
    codec_open(&c, *rate);
    n = codec_encode(&c, code, amp, len);
    cr_assert_eq(codec_decode(&c, out, code, n), len);
    cr_assert_lt(rms(out, len), 50.0, "decoded silence is too loud (rms %f)", rms(out, len));
    codec_close(&c);
}

RATE_TEST(signal_round_trip_preserves_level)
{
    enum { FRAMES = 100, SKIP = 10 };
    int16_t amp[FRAMES*MAX_FRAME_LEN];
    int16_t out[FRAMES*MAX_FRAME_LEN];
    uint8_t code[FRAMES*MAX_FRAME_BYTES];
    codec_t c;
    double in_rms;
    double out_rms;
    double ratio;
    int skip;
    int len;
    int n;

    len = FRAMES*frame_len(*rate);
    skip = SKIP*frame_len(*rate);
    make_signal(amp, len, (*rate == 16000)  ?  8000  :  16000);
    codec_open(&c, *rate);
    n = codec_encode(&c, code, amp, len);
    cr_assert_eq(codec_decode(&c, out, code, n), len);

    /* Ignore the start-up transient, then check the level survived coding */
    in_rms = rms(&amp[skip], len - skip);
    out_rms = rms(&out[skip], len - skip);
    ratio = out_rms/in_rms;
    cr_assert(ratio > 0.5  &&  ratio < 2.0,
              "output level drifted: in rms %f, out rms %f", in_rms, out_rms);
    codec_close(&c);
}

/*- Robustness tests -------------------------------------------------------*/

typedef enum
{
    SIG_SQUARE,         /* full scale square wave */
    SIG_NOISE,          /* full scale white noise */
    SIG_IMPULSES,       /* isolated full scale clicks in silence */
    SIG_BURSTS,         /* alternating silence and full scale noise */
    SIG_RAMP            /* slow fade in from silence to full scale */
} signal_kind_t;

static void make_extreme_signal(int16_t *amp, int len, signal_kind_t kind, int flen)
{
    uint32_t seed = 987654321;
    int i;

    for (i = 0;  i < len;  i++)
    {
        seed = seed*1664525U + 1013904223U;
        switch (kind)
        {
        case SIG_SQUARE:
            amp[i] = ((i/20) & 1)  ?  32767  :  -32768;
            break;
        case SIG_NOISE:
            amp[i] = (int16_t) (seed >> 16);
            break;
        case SIG_IMPULSES:
            amp[i] = (i%(7*flen) == 3)  ?  32767  :  0;
            break;
        case SIG_BURSTS:
            amp[i] = ((i/(15*flen)) & 1)  ?  (int16_t) (seed >> 16)  :  0;
            break;
        case SIG_RAMP:
            amp[i] = (int16_t) ((double) i/len*32767.0*sin(2.0*M_PI*i/37.0));
            break;
        }
    }
}

typedef struct
{
    int rate;
    signal_kind_t kind;
} extreme_case_t;

static extreme_case_t extreme_cases[] =
{
    {16000, SIG_SQUARE}, {16000, SIG_NOISE}, {16000, SIG_IMPULSES}, {16000, SIG_BURSTS}, {16000, SIG_RAMP},
    {32000, SIG_SQUARE}, {32000, SIG_NOISE}, {32000, SIG_IMPULSES}, {32000, SIG_BURSTS}, {32000, SIG_RAMP},
};

ParameterizedTestParameters(robustness, extreme_signals)
{
    return cr_make_param_array(extreme_case_t, extreme_cases, sizeof(extreme_cases)/sizeof(extreme_cases[0]));
}

/* Encode and decode signals that drive the codec to its limits. Every frame
   must still come out at the right size, and decoding must be repeatable. */
ParameterizedTest(extreme_case_t *ec, robustness, extreme_signals)
{
    enum { FRAMES = 200 };
    static int16_t amp[FRAMES*MAX_FRAME_LEN];
    static int16_t out1[FRAMES*MAX_FRAME_LEN];
    static int16_t out2[FRAMES*MAX_FRAME_LEN];
    static uint8_t code[FRAMES*MAX_FRAME_BYTES];
    codec_t c1;
    codec_t c2;
    int flen;
    int len;
    int n;

    flen = frame_len(ec->rate);
    len = FRAMES*flen;
    make_extreme_signal(amp, len, ec->kind, flen);
    codec_open(&c1, ec->rate);
    codec_open(&c2, ec->rate);
    n = codec_encode(&c1, code, amp, len);
    cr_assert_eq(n, FRAMES*frame_bytes(ec->rate));
    cr_assert_eq(codec_decode(&c1, out1, code, n), len);
    cr_assert_eq(codec_decode(&c2, out2, code, n), len);
    cr_assert_arr_eq(out1, out2, (size_t) len*sizeof(int16_t), "decoding the same bitstream twice differs");
    codec_close(&c1);
    codec_close(&c2);
}

/* A voiced, speech-like signal: a glottal pulse train with a sweeping pitch,
   shaped by a single formant resonance. */
static void make_voiced_sweep(int16_t *amp, int len, int sample_rate, double f0_start, double f0_end)
{
    double phase = 0.0;
    double y1 = 0.0;
    double y2 = 0.0;
    double y;
    int i;

    for (i = 0;  i < len;  i++)
    {
        phase += (f0_start + (f0_end - f0_start)*i/len)/sample_rate;
        y = 1.6*y1 - 0.8*y2;
        if (phase >= 1.0)
        {
            phase -= 1.0;
            y += 20000.0;
        }
        y2 = y1;
        y1 = y;
        if (y > 32767.0)
            y = 32767.0;
        else if (y < -32768.0)
            y = -32768.0;
        amp[i] = (int16_t) y;
    }
}

typedef struct
{
    int rate;
    double f0_start;
    double f0_end;
} sweep_case_t;

static sweep_case_t sweep_cases[] =
{
    /* Wide sweep: exercises the pitch-multiple checks */
    {16000, 70.0, 400.0},
    {32000, 70.0, 400.0},
    /* Below the coder's pitch range: exercises pitch lag clamping */
    {16000, 55.0, 65.0},
    {32000, 55.0, 65.0},
};

ParameterizedTestParameters(robustness, voiced_pitch_sweep)
{
    return cr_make_param_array(sweep_case_t, sweep_cases, sizeof(sweep_cases)/sizeof(sweep_cases[0]));
}

ParameterizedTest(sweep_case_t *sc, robustness, voiced_pitch_sweep)
{
    enum { FRAMES = 800 };
    static int16_t amp[FRAMES*MAX_FRAME_LEN];
    static int16_t out[FRAMES*MAX_FRAME_LEN];
    static uint8_t code[FRAMES*MAX_FRAME_BYTES];
    codec_t c;
    int len;
    int n;

    len = FRAMES*frame_len(sc->rate);
    make_voiced_sweep(amp, len, (sc->rate == 16000)  ?  8000  :  16000, sc->f0_start, sc->f0_end);
    codec_open(&c, sc->rate);
    n = codec_encode(&c, code, amp, len);
    cr_assert_eq(n, FRAMES*frame_bytes(sc->rate));
    cr_assert_eq(codec_decode(&c, out, code, n), len);
    cr_assert_gt(rms(out, len), 0.1*rms(amp, len), "voiced signal mostly lost in coding");
    codec_close(&c);
}

/* Feed the decoder random bits, interleaved with lost frames, as a corrupted
   or hostile stream would. It must keep producing whole frames. */
RATE_TEST(random_bitstream_decode)
{
    enum { FRAMES = 2000 };
    uint8_t code[MAX_FRAME_BYTES];
    int16_t amp[MAX_FRAME_LEN];
    uint32_t seed;
    codec_t c;
    int fbytes;
    int flen;
    int i;
    int j;

    flen = frame_len(*rate);
    fbytes = frame_bytes(*rate);
    codec_open(&c, *rate);
    seed = 42;
    for (i = 0;  i < FRAMES;  i++)
    {
        for (j = 0;  j < fbytes;  j++)
        {
            seed = seed*1664525U + 1013904223U;
            code[j] = (uint8_t) (seed >> 24);
        }
        if (i%11 == 5)
            cr_assert_eq(codec_fillin(&c, amp), flen);
        else
            cr_assert_eq(codec_decode(&c, amp, code, fbytes), flen, "frame %d", i);
    }
    codec_close(&c);
}

/* Lose a long run of frames after loud speech: concealment must fade the
   output out rather than repeat it forever, then decoding must resume. */
RATE_TEST(long_frame_loss_fades_out)
{
    enum { GOOD = 50, LOST = 60 };
    int16_t amp[GOOD*MAX_FRAME_LEN];
    int16_t out[GOOD*MAX_FRAME_LEN];
    int16_t plc[LOST][MAX_FRAME_LEN];
    uint8_t code[GOOD*MAX_FRAME_BYTES];
    double first;
    double last;
    codec_t c;
    int flen;
    int n;
    int i;

    flen = frame_len(*rate);
    make_extreme_signal(amp, GOOD*flen, SIG_SQUARE, flen);
    codec_open(&c, *rate);
    n = codec_encode(&c, code, amp, GOOD*flen);
    cr_assert_eq(codec_decode(&c, out, code, n), GOOD*flen);
    for (i = 0;  i < LOST;  i++)
        cr_assert_eq(codec_fillin(&c, plc[i]), flen);
    first = rms(plc[0], flen);
    last = rms(plc[LOST - 1], flen);
    cr_assert_gt(first, 0.0, "concealment of a loud signal should not start silent");
    cr_assert_lt(last, first/10.0, "concealment did not fade out (first rms %f, last rms %f)", first, last);

    /* Good frames are accepted again after the loss */
    cr_assert_eq(codec_decode(&c, out, code, n), GOOD*flen);
    codec_close(&c);
}

/*- G.192 bit stream tests -------------------------------------------------*/

Test(g192, g192_round_trip)
{
    uint8_t in[BV32_FRAME_BYTES];
    uint8_t out[BV32_FRAME_BYTES];
    int16_t err;
    FILE *fp;
    int i;
    int n;

    for (i = 0;  i < BV32_FRAME_BYTES;  i++)
        in[i] = (uint8_t) (i*37 + 11);
    cr_assert_not_null(fp = tmpfile());
    itu_codec_bitstream_write(in, 8*BV32_FRAME_BYTES, ITU_CODEC_BITSTREAM_G192, fp);
    cr_assert_eq(ftell(fp), (long) (sizeof(int16_t)*(2 + 8*BV32_FRAME_BYTES)));
    cr_assert_eq(fseek(fp, 0, SEEK_SET), 0);
    n = itu_codec_bitstream_read(out, &err, 8*BV32_FRAME_BYTES, ITU_CODEC_BITSTREAM_G192, fp);
    cr_assert_eq(n, 8*BV32_FRAME_BYTES);
    cr_assert_eq(err, 0);
    cr_assert_arr_eq(in, out, BV32_FRAME_BYTES);
    cr_assert_eq(itu_codec_bitstream_read(out, &err, 8*BV32_FRAME_BYTES, ITU_CODEC_BITSTREAM_G192, fp), -1,
                 "reading past the end should return -1");
    fclose(fp);
}

Test(g192, packed_round_trip)
{
    uint8_t in[BV16_FRAME_BYTES];
    uint8_t out[BV16_FRAME_BYTES];
    int16_t err;
    FILE *fp;
    int i;

    for (i = 0;  i < BV16_FRAME_BYTES;  i++)
        in[i] = (uint8_t) (0xA5 ^ i);
    cr_assert_not_null(fp = tmpfile());
    itu_codec_bitstream_write(in, 8*BV16_FRAME_BYTES, ITU_CODEC_BITSTREAM_PACKED, fp);
    cr_assert_eq(ftell(fp), BV16_FRAME_BYTES);
    cr_assert_eq(fseek(fp, 0, SEEK_SET), 0);
    cr_assert_eq(itu_codec_bitstream_read(out, &err, 8*BV16_FRAME_BYTES, ITU_CODEC_BITSTREAM_PACKED, fp),
                 8*BV16_FRAME_BYTES);
    cr_assert_eq(err, 0);
    cr_assert_arr_eq(in, out, BV16_FRAME_BYTES);
    fclose(fp);
}

Test(g192, erased_frame_sets_error_flag)
{
    int16_t frame[2 + 8*BV16_FRAME_BYTES];
    uint8_t out[BV16_FRAME_BYTES];
    int16_t err;
    FILE *fp;
    int i;

    frame[0] = 0x6B20;      /* G.192 frame erasure */
    frame[1] = 8*BV16_FRAME_BYTES;
    for (i = 0;  i < 8*BV16_FRAME_BYTES;  i++)
        frame[2 + i] = 0x7F;
    cr_assert_not_null(fp = tmpfile());
    fwrite(frame, sizeof(int16_t), 2 + 8*BV16_FRAME_BYTES, fp);
    cr_assert_eq(fseek(fp, 0, SEEK_SET), 0);
    itu_codec_bitstream_read(out, &err, 8*BV16_FRAME_BYTES, ITU_CODEC_BITSTREAM_G192, fp);
    cr_assert_eq(err, 1);
    fclose(fp);
}

Test(g192, bad_sync_word_sets_error_flag)
{
    int16_t header[2] = {0x1234, 8*BV16_FRAME_BYTES};
    uint8_t out[BV16_FRAME_BYTES];
    int16_t err;
    FILE *fp;

    cr_assert_not_null(fp = tmpfile());
    fwrite(header, sizeof(int16_t), 2, fp);
    cr_assert_eq(fseek(fp, 0, SEEK_SET), 0);
    cr_assert_eq(itu_codec_bitstream_read(out, &err, 8*BV16_FRAME_BYTES, ITU_CODEC_BITSTREAM_G192, fp), 0);
    cr_assert_eq(err, 1);
    fclose(fp);
}

/*- Conformance tests against the Broadcom reference vectors ---------------*/

typedef enum
{
    OP_ENCODE,
    OP_DECODE
} vector_op_t;

typedef struct
{
    int rate;
    vector_op_t op;
    char input[32];
    char reference[32];
} vector_case_t;

static vector_case_t vector_cases[] =
{
    {16000, OP_ENCODE, "bv16/tv.raw",          "bv16/tv.bv16.ref"},
    {16000, OP_DECODE, "bv16/tv.bv16.ref",     "bv16/tv.bv16.ref.raw"},
    {16000, OP_DECODE, "bv16/tv.bfe10.bv16",   "bv16/tv.bv16.bfe10.ref.raw"},
    {32000, OP_ENCODE, "bv32/tv.raw",          "bv32/tv.bv32.ref"},
    {32000, OP_DECODE, "bv32/tv.bv32.ref",     "bv32/tv.bv32.ref.raw"},
    {32000, OP_DECODE, "bv32/tv.bfe10.bv32",   "bv32/tv.bv32.bfe10.ref.raw"},
};

ParameterizedTestParameters(vectors, conformance)
{
    return cr_make_param_array(vector_case_t, vector_cases, sizeof(vector_cases)/sizeof(vector_cases[0]));
}

static void vector_path(char *buf, size_t size, const char *name)
{
    const char *dir;

    if ((dir = getenv("BROADVOICE_TEST_DATA_DIR")) == NULL  ||  dir[0] == '\0')
        dir = TEST_DATA_DIR;
    snprintf(buf, size, "%s/%s", dir, name);
}

static uint8_t *read_file(FILE *fp, size_t *len)
{
    uint8_t *buf;
    long size;

    fseek(fp, 0, SEEK_END);
    if ((size = ftell(fp)) < 0)
        cr_assert_fail("ftell failed: %s", strerror(errno));
    cr_assert_eq(fseek(fp, 0, SEEK_SET), 0);
    cr_assert_not_null(buf = malloc(size  ?  (size_t) size  :  1));
    cr_assert_eq(fread(buf, 1, (size_t) size, fp), (size_t) size);
    *len = (size_t) size;
    return buf;
}

static void encode_stream(codec_t *c, FILE *in, FILE *out)
{
    int16_t amp[MAX_FRAME_LEN];
    uint8_t code[MAX_FRAME_BYTES];
    int flen;
    int n;
    int i;

    flen = frame_len(c->rate);
    while (!feof(in)  &&  !ferror(in)  &&  (n = (int) fread(amp, sizeof(int16_t), (size_t) flen, in)) > 0)
    {
        for (i = n;  i < flen;  i++)
            amp[i] = 0;
        n = codec_encode(c, code, amp, flen);
        itu_codec_bitstream_write(code, 8*n, ITU_CODEC_BITSTREAM_G192, out);
    }
}

static void decode_stream(codec_t *c, FILE *in, FILE *out)
{
    int16_t amp[MAX_FRAME_LEN];
    uint8_t code[MAX_FRAME_BYTES];
    int16_t bfi;
    int fbytes;
    int n;

    fbytes = frame_bytes(c->rate);
    while (itu_codec_bitstream_read(code, &bfi, 8*fbytes, ITU_CODEC_BITSTREAM_G192, in) > 0)
    {
        if (bfi)
            n = codec_fillin(c, amp);
        else
            n = codec_decode(c, amp, code, fbytes);
        fwrite(amp, sizeof(int16_t), (size_t) n, out);
    }
}

ParameterizedTest(vector_case_t *vc, vectors, conformance)
{
    char in_path[4096];
    char ref_path[4096];
    FILE *in;
    FILE *ref;
    FILE *out;
    uint8_t *expected;
    uint8_t *actual;
    size_t expected_len;
    size_t actual_len;
    size_t i;
    codec_t c;

    vector_path(in_path, sizeof(in_path), vc->input);
    vector_path(ref_path, sizeof(ref_path), vc->reference);
    if ((in = fopen(in_path, "rb")) == NULL  ||  (ref = fopen(ref_path, "rb")) == NULL)
    {
        if (in)
            fclose(in);
        cr_skip_test("reference vectors not found (%s); run \"make -C c3 fetch-test-data\"", in_path);
    }

    cr_assert_not_null(out = tmpfile());
    codec_open(&c, vc->rate);
    if (vc->op == OP_ENCODE)
        encode_stream(&c, in, out);
    else
        decode_stream(&c, in, out);
    codec_close(&c);

    expected = read_file(ref, &expected_len);
    actual = read_file(out, &actual_len);
    for (i = 0;  i < expected_len  &&  i < actual_len;  i++)
    {
        if (expected[i] != actual[i])
            break;
    }
    cr_expect_eq(actual_len, expected_len, "%s: output is %zu bytes, reference %s is %zu bytes",
                 vc->input, actual_len, vc->reference, expected_len);
    cr_assert_eq(i, (actual_len < expected_len)  ?  actual_len  :  expected_len,
                 "%s: output differs from %s at byte offset %zu", vc->input, vc->reference, i);

    free(expected);
    free(actual);
    fclose(in);
    fclose(ref);
    fclose(out);
}
/*- End of file ------------------------------------------------------------*/
