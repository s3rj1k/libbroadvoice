/*
 * broadvoice - a library for the BroadVoice 16 and 32 codecs
 *
 * abi_test.c - the C API, as a C program sees it
 *
 * All rights reserved.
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
 * The library's behaviour is tested in Rust (its unit tests and the Rust
 * files in tests/). This program checks what only a C program can: that the
 * installed headers and the library, shared or static, work together. For each codec it calls
 * every public function; checks that the three ways of getting a state
 * (init on the caller's storage, init(NULL), new) code alike, one frame
 * per call or many; that allocation failure gives NULL; and, given the
 * Broadcom reference vectors (TEST_DATA_DIR), that the C entry points code
 * them bit-exactly.
 *
 * Usage: abi_test   (exit status 0 = pass)
 */

#if !defined(_GNU_SOURCE)
#define _GNU_SOURCE
#endif

#include <errno.h>
#include <inttypes.h>
#include <math.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#define BROADVOICE_EXPOSE_INTERNAL_STRUCTURES
#include <broadvoice.h>

#define FRAMES          50
#define MAX_FRAME_LEN   BV32_FRAME_LEN
#define MAX_FRAME_BYTES 20

static int checks = 0;
static int failures = 0;

static void check(int ok, const char *codec, const char *what)
{
    checks++;
    if (!ok)
    {
        failures++;
        printf("FAIL: %s: %s\n", codec, what);
    }
}

/*- Allocation failure -----------------------------------------------------*/

/* The library allocates with malloc (init(NULL), new()), so a malloc
   defined here replaces it; it fails while fail_mallocs > 0. */
#if defined(__GLIBC__)
#define HAVE_MALLOC_HOOK 1
extern void *__libc_malloc(size_t size);
static int fail_mallocs = 0;

void *malloc(size_t size)
{
    if (fail_mallocs > 0)
    {
        fail_mallocs--;
        errno = ENOMEM;
        return NULL;
    }
    return __libc_malloc(size);
}
#endif

/*- The codecs -------------------------------------------------------------*/

/* Each codec's functions, through thin wrappers that call them with their
   own types */
typedef struct
{
    const char *name;
    const char *dir;            /* of its reference vectors, and their names */
    int rate;
    int frame_len;
    int frame_bytes;
    void *(*encode_init_storage)(void);
    void *(*decode_init_storage)(void);
    void *(*encode_init_null)(void);
    void *(*decode_init_null)(void);
    void *(*encode_new)(void);
    void *(*decode_new)(void);
    int (*encode)(void *s, uint8_t *out, const int16_t *amp, int len);
    int (*decode)(void *s, int16_t *amp, const uint8_t *in, int len);
    int (*fillin)(void *s, int16_t *amp);
    int (*encode_release)(void *s);
    int (*decode_release)(void *s);
    int (*encode_free)(void *s);
    int (*decode_free)(void *s);
} codec_t;

#define WRAPPERS(bv, BV, BYTES) \
    static bv##_encode_state_t bv##_es; \
    static bv##_decode_state_t bv##_ds; \
    static void *bv##_ei_storage(void) { bv##_encode_state_t *s = bv##_encode_init(&bv##_es); return (s == &bv##_es)  ?  s  :  NULL; } \
    static void *bv##_di_storage(void) { bv##_decode_state_t *s = bv##_decode_init(&bv##_ds); return (s == &bv##_ds)  ?  s  :  NULL; } \
    static void *bv##_ei_null(void) { return bv##_encode_init(NULL); } \
    static void *bv##_di_null(void) { return bv##_decode_init(NULL); } \
    static void *bv##_en(void) { return bv##_encode_new(); } \
    static void *bv##_dn(void) { return bv##_decode_new(); } \
    static int bv##_enc(void *s, uint8_t *out, const int16_t *amp, int len) { return bv##_encode(s, out, amp, len); } \
    static int bv##_dec(void *s, int16_t *amp, const uint8_t *in, int len) { return bv##_decode(s, amp, in, len); } \
    static int bv##_fill(void *s, int16_t *amp) { return bv##_fillin(s, amp, BV##_FRAME_LEN); } \
    static int bv##_erel(void *s) { return bv##_encode_release(s); } \
    static int bv##_drel(void *s) { return bv##_decode_release(s); } \
    static int bv##_efree(void *s) { return bv##_encode_free(s); } \
    static int bv##_dfree(void *s) { return bv##_decode_free(s); } \
    static const codec_t bv##_codec = \
    { \
        #BV, #bv, BV##_SAMPLE_RATE, BV##_FRAME_LEN, BYTES, \
        bv##_ei_storage, bv##_di_storage, bv##_ei_null, bv##_di_null, bv##_en, bv##_dn, \
        bv##_enc, bv##_dec, bv##_fill, bv##_erel, bv##_drel, bv##_efree, bv##_dfree \
    };

#define BV16_SAMPLE_RATE 8000
#define BV32_SAMPLE_RATE 16000

WRAPPERS(bv16, BV16, 10)
WRAPPERS(bv32, BV32, 20)

/*- Test signal ------------------------------------------------------------*/

/* Two tones and some noise */
static void make_signal(int16_t *amp, int len, int rate)
{
    uint32_t seed = 12345;
    int i;

    for (i = 0;  i < len;  i++)
    {
        double t = (double) i/rate;

        seed = seed*1103515245U + 12345U;
        amp[i] = (int16_t) (6000.0*sin(2.0*M_PI*300.0*t) + 3000.0*sin(2.0*M_PI*1100.0*t)
                            + (double) ((int32_t) (seed >> 16)%500));
    }
}

/*- States -----------------------------------------------------------------*/

enum { STORAGE, INIT_NULL, NEW, KINDS };
static const char *kind_names[KINDS] = {"init(&storage)", "init(NULL)", "new()"};

/* Code the signal with each kind of state: as one call, or one frame per
   call (with init(NULL)); all must give the same bits and samples */
static void test_states(const codec_t *c)
{
    static int16_t amp[FRAMES*MAX_FRAME_LEN];
    static int16_t out[KINDS][FRAMES*MAX_FRAME_LEN];
    static uint8_t code[KINDS][FRAMES*MAX_FRAME_BYTES];
    int16_t frame[MAX_FRAME_LEN];
    char what[128];
    void *enc;
    void *dec;
    int len;
    int bytes;
    int kind;
    int ok;
    int k;

    len = FRAMES*c->frame_len;
    bytes = FRAMES*c->frame_bytes;
    make_signal(amp, len, c->rate);
    for (kind = 0;  kind < KINDS;  kind++)
    {
        switch (kind)
        {
        case STORAGE:
            enc = c->encode_init_storage();
            dec = c->decode_init_storage();
            break;
        case INIT_NULL:
            enc = c->encode_init_null();
            dec = c->decode_init_null();
            break;
        default:
            enc = c->encode_new();
            dec = c->decode_new();
            break;
        }
        snprintf(what, sizeof(what), "%s gives a state", kind_names[kind]);
        check(enc != NULL  &&  dec != NULL, c->name, what);
        if (enc == NULL  ||  dec == NULL)
            continue;
        ok = 1;
        if (kind == INIT_NULL)
        {
            for (k = 0;  k < FRAMES;  k++)
            {
                ok &= c->encode(enc, &code[kind][k*c->frame_bytes], &amp[k*c->frame_len], c->frame_len) == c->frame_bytes;
                ok &= c->decode(dec, &out[kind][k*c->frame_len], &code[kind][k*c->frame_bytes], c->frame_bytes) == c->frame_len;
            }
        }
        else
        {
            ok &= c->encode(enc, code[kind], amp, len) == bytes;
            ok &= c->decode(dec, out[kind], code[kind], bytes) == len;
        }
        snprintf(what, sizeof(what), "%s: encode and decode return the lengths", kind_names[kind]);
        check(ok, c->name, what);
        snprintf(what, sizeof(what), "%s: fillin returns a frame", kind_names[kind]);
        check(c->fillin(dec, frame) == c->frame_len, c->name, what);
        snprintf(what, sizeof(what), "%s: release/free return 0", kind_names[kind]);
        if (kind == STORAGE)
            check(c->encode_release(enc) == 0  &&  c->decode_release(dec) == 0, c->name, what);
        else
            check(c->encode_free(enc) == 0  &&  c->decode_free(dec) == 0, c->name, what);
        if (kind > STORAGE)
        {
            snprintf(what, sizeof(what), "%s codes like init(&storage)", kind_names[kind]);
            check(memcmp(code[kind], code[STORAGE], (size_t) bytes) == 0
                  &&
                  memcmp(out[kind], out[STORAGE], sizeof(int16_t)*(size_t) len) == 0, c->name, what);
        }
    }
}

/*- Allocation failure -----------------------------------------------------*/

static void test_out_of_memory(const codec_t *c)
{
#if defined(HAVE_MALLOC_HOOK)
    fail_mallocs = 1;
    check(c->encode_init_null() == NULL, c->name, "encode init(NULL) without memory gives NULL");
    fail_mallocs = 1;
    check(c->decode_init_null() == NULL, c->name, "decode init(NULL) without memory gives NULL");
    fail_mallocs = 1;
    check(c->encode_new() == NULL, c->name, "encode new() without memory gives NULL");
    fail_mallocs = 1;
    check(c->decode_new() == NULL, c->name, "decode new() without memory gives NULL");
    check(fail_mallocs == 0, c->name, "the library allocates with malloc");
    fail_mallocs = 0;
#else
    printf("skip: %s: allocation failure (needs glibc)\n", c->name);
#endif
}

/*- Reference vectors ------------------------------------------------------*/

/* The whole file, or NULL */
static uint8_t *read_file(const char *dir, const char *codec, const char *name, size_t *len)
{
    char path[4096];
    uint8_t *buf;
    FILE *fp;
    long size;

    snprintf(path, sizeof(path), "%s/%s/%s", dir, codec, name);
    if ((fp = fopen(path, "rb")) == NULL)
        return NULL;
    fseek(fp, 0, SEEK_END);
    size = ftell(fp);
    fseek(fp, 0, SEEK_SET);
    if (size < 0  ||  (buf = malloc((size_t) size + 1)) == NULL  ||  fread(buf, 1, (size_t) size, fp) != (size_t) size)
    {
        printf("FAIL: cannot read %s\n", path);
        exit(1);
    }
    fclose(fp);
    *len = (size_t) size;
    return buf;
}

/* G.192 frames: native-endian 16-bit words, a sync (or erasure) word, the
   number of bits, then a word per bit, 0x7F for 0 and 0x81 for 1 */
static size_t g192_frame_size(const codec_t *c)
{
    return sizeof(int16_t)*(size_t) (2 + 8*c->frame_bytes);
}

static void g192_write(uint8_t *out, const uint8_t *code, const codec_t *c)
{
    int16_t words[2 + 8*MAX_FRAME_BYTES];
    int i;

    words[0] = 0x6B21;
    words[1] = (int16_t) (8*c->frame_bytes);
    for (i = 0;  i < 8*c->frame_bytes;  i++)
        words[2 + i] = ((code[i/8] >> (7 - i%8)) & 1)  ?  0x81  :  0x7F;
    memcpy(out, words, g192_frame_size(c));
}

/* The bits of a frame; 0 for an erasure frame */
static int g192_read(uint8_t *code, const uint8_t *in, const codec_t *c)
{
    int16_t words[2 + 8*MAX_FRAME_BYTES];
    int i;

    memcpy(words, in, g192_frame_size(c));
    memset(code, 0, (size_t) c->frame_bytes);
    for (i = 0;  i < 8*c->frame_bytes;  i++)
    {
        if (words[2 + i] >= 0x81)
            code[i/8] |= (uint8_t) (0x80 >> (i%8));
    }
    return words[0] != 0x6B20;
}

static void test_encode_vector(const codec_t *c, const char *dir)
{
    char name[64];
    int16_t frame[MAX_FRAME_LEN];
    uint8_t code[MAX_FRAME_BYTES];
    uint8_t *raw;
    uint8_t *ref;
    uint8_t *got;
    size_t raw_len;
    size_t ref_len;
    size_t samples;
    size_t frames;
    size_t i;
    size_t n;
    void *enc;

    snprintf(name, sizeof(name), "tv.%s.ref", c->dir);
    raw = read_file(dir, c->dir, "tv.raw", &raw_len);
    ref = read_file(dir, c->dir, name, &ref_len);
    check(raw != NULL  &&  ref != NULL, c->name, "reference vectors tv.raw and its bitstream present");
    if (raw == NULL  ||  ref == NULL)
        return;
    samples = raw_len/2;
    frames = (samples + (size_t) c->frame_len - 1)/(size_t) c->frame_len;
    got = malloc(frames*g192_frame_size(c) + 1);
    enc = c->encode_init_storage();
    for (i = 0;  i < frames;  i++)
    {
        /* Pad a partial final frame with silence */
        n = samples - i*(size_t) c->frame_len;
        if (n > (size_t) c->frame_len)
            n = (size_t) c->frame_len;
        memset(frame, 0, sizeof(frame));
        memcpy(frame, &raw[2*i*(size_t) c->frame_len], 2*n);
        c->encode(enc, code, frame, c->frame_len);
        g192_write(&got[i*g192_frame_size(c)], code, c);
    }
    c->encode_release(enc);
    snprintf(name, sizeof(name), "tv.raw encodes to tv.%s.ref", c->dir);
    check(frames*g192_frame_size(c) == ref_len  &&  memcmp(got, ref, ref_len) == 0, c->name, name);
    free(got);
    free(raw);
    free(ref);
}

static void test_decode_vector(const codec_t *c, const char *dir, const char *in_name, const char *ref_name)
{
    char what[128];
    uint8_t code[MAX_FRAME_BYTES];
    uint8_t *in;
    uint8_t *ref;
    int16_t *got;
    size_t in_len;
    size_t ref_len;
    size_t frames;
    size_t i;
    void *dec;

    in = read_file(dir, c->dir, in_name, &in_len);
    ref = read_file(dir, c->dir, ref_name, &ref_len);
    snprintf(what, sizeof(what), "reference vectors %s, %s present", in_name, ref_name);
    check(in != NULL  &&  ref != NULL, c->name, what);
    if (in == NULL  ||  ref == NULL)
        return;
    frames = in_len/g192_frame_size(c);
    got = malloc(frames*sizeof(int16_t)*(size_t) c->frame_len + 1);
    dec = c->decode_init_storage();
    for (i = 0;  i < frames;  i++)
    {
        int16_t *out = &got[i*(size_t) c->frame_len];

        if (g192_read(code, &in[i*g192_frame_size(c)], c))
            c->decode(dec, out, code, c->frame_bytes);
        else
            c->fillin(dec, out);
    }
    c->decode_release(dec);
    snprintf(what, sizeof(what), "%s decodes to %s", in_name, ref_name);
    check(frames*sizeof(int16_t)*(size_t) c->frame_len == ref_len  &&  memcmp(got, ref, ref_len) == 0, c->name, what);
    free(got);
    free(in);
    free(ref);
}

static void test_vectors(const codec_t *c)
{
    char clean[4096];
    char clean_ref[64];
    char erased[64];
    char erased_ref[64];
    const char *dir;
    FILE *fp;

    if ((dir = getenv("BROADVOICE_TEST_DATA_DIR")) == NULL  ||  dir[0] == '\0')
        dir = getenv("TEST_DATA_DIR");
    if (dir == NULL  ||  dir[0] == '\0')
    {
        printf("skip: %s: reference vectors (TEST_DATA_DIR is not set)\n", c->name);
        return;
    }
    snprintf(clean, sizeof(clean), "%s/%s/tv.raw", dir, c->dir);
    if ((fp = fopen(clean, "rb")) == NULL)
    {
        printf("skip: %s: reference vectors not found (%s); run \"make fetch-test-data\"\n", c->name, clean);
        return;
    }
    fclose(fp);
    test_encode_vector(c, dir);
    snprintf(clean, sizeof(clean), "tv.%s.ref", c->dir);
    snprintf(clean_ref, sizeof(clean_ref), "tv.%s.ref.raw", c->dir);
    snprintf(erased, sizeof(erased), "tv.bfe10.%s", c->dir);
    snprintf(erased_ref, sizeof(erased_ref), "tv.%s.bfe10.ref.raw", c->dir);
    test_decode_vector(c, dir, clean, clean_ref);
    test_decode_vector(c, dir, erased, erased_ref);
}

int main(void)
{
    static const codec_t *codecs[] = {&bv16_codec, &bv32_codec};
    size_t i;

    for (i = 0;  i < sizeof(codecs)/sizeof(codecs[0]);  i++)
    {
        test_states(codecs[i]);
        test_out_of_memory(codecs[i]);
        test_vectors(codecs[i]);
    }
    printf("abi_test: %d checks, %d failures\n", checks, failures);
    return (failures == 0)  ?  0  :  1;
}

/*- End of file ------------------------------------------------------------*/
