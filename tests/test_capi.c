/*
 * broadvoice - a library for the BroadVoice 16 and 32 codecs
 *
 * test_capi.c - the library works through its C ABI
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
 * The library is written in C3 and tested in C3 (the .c3 files in tests/).
 * This program checks only what a C caller relies on: built from the public
 * headers and linked against the shared library, as C users are, it calls
 * all 22 public functions and requires the results of the original C
 * library.
 *
 * For BV16 and BV32, a fixed signal (integer arithmetic only) is encoded and
 * decoded four frames per call, then one frame is concealed with fillin.
 * The codec state comes from each of: init(NULL), *_new(), and init() on
 * storage the caller allocates with the struct of the private header. All
 * three must give the same output, whose FNV-1a hashes must equal those the
 * C library gave (EXPECTED below). A wrong argument, return value, calling
 * convention or struct size shows up as a crash or a different hash.
 */

#include <inttypes.h>
#include <stdio.h>
#include <string.h>

#define BROADVOICE_EXPOSE_INTERNAL_STRUCTURES
#include <broadvoice.h>

#define FRAMES              50
#define FRAMES_PER_CALL     4
#define MAX_FRAME_LEN       BV32_FRAME_LEN

/* FNV-1a hashes of the C library's output: the encoded bitstream, and the
   decoded audio followed by one concealed frame */
#define BV16_EXPECTED_CODE  UINT64_C(0xaea00ef9f7f46759)
#define BV16_EXPECTED_AUDIO UINT64_C(0x6b44b5566cb04a98)
#define BV32_EXPECTED_CODE  UINT64_C(0xd8ddae04f7757827)
#define BV32_EXPECTED_AUDIO UINT64_C(0x782fefba57fd9146)

static int failures = 0;

static void check(int ok, const char *what)
{
    printf("%s: %s\n", ok ? "ok" : "FAIL", what);
    if (!ok)
        failures++;
}

static uint64_t fnv1a(const void *data, size_t len)
{
    const uint8_t *p = data;
    uint64_t h = UINT64_C(0xcbf29ce484222325);

    while (len--)
    {
        h ^= *p++;
        h *= UINT64_C(0x100000001b3);
    }
    return h;
}

/* A triangle wave plus pseudo-random noise, in integer arithmetic */
static void make_signal(int16_t *amp, int len)
{
    uint32_t seed = 1;
    int i;
    int t;

    for (i = 0; i < len; i++)
    {
        seed = seed*1664525 + 1013904223;
        t = i % 64;
        amp[i] = (int16_t) ((t < 32 ? t : 64 - t)*500 - 8000 + (int) (seed >> 21) - 1024);
    }
}

static void check_hash(const char *codec, const char *what, uint64_t got, uint64_t expected)
{
    char msg[128];

    snprintf(msg, sizeof(msg), "%s %s hash 0x%016" PRIx64 " (expected 0x%016" PRIx64 ")",
             codec, what, got, expected);
    check(got == expected, msg);
}

/*
 * One codec, through its C functions: CODEC is bv16 or bv32. The three
 * state sources run side by side; their outputs must match.
 */
#define TEST_CODEC(CODEC, FRAME_LEN, EXPECTED_CODE, EXPECTED_AUDIO)                         \
static void test_##CODEC(void)                                                              \
{                                                                                           \
    enum { BYTES = FRAME_LEN/4 };                                                           \
    static int16_t signal[FRAMES*FRAME_LEN];                                                \
    static uint8_t code[3][FRAMES*BYTES];                                                   \
    static int16_t audio[3][(FRAMES + 1)*FRAME_LEN];                                        \
    struct CODEC##_encode_state_s enc_storage;                                              \
    struct CODEC##_decode_state_s dec_storage;                                              \
    CODEC##_encode_state_t *enc[3];                                                         \
    CODEC##_decode_state_t *dec[3];                                                         \
    int ok;                                                                                 \
    int i;                                                                                  \
    int f;                                                                                  \
                                                                                            \
    make_signal(signal, FRAMES*FRAME_LEN);                                                  \
    enc[0] = CODEC##_encode_init(NULL);                                                     \
    enc[1] = CODEC##_encode_new();                                                          \
    enc[2] = CODEC##_encode_init(&enc_storage);                                             \
    dec[0] = CODEC##_decode_init(NULL);                                                     \
    dec[1] = CODEC##_decode_new();                                                          \
    dec[2] = CODEC##_decode_init(&dec_storage);                                             \
    check(enc[0] && enc[1] && dec[0] && dec[1], #CODEC " init(NULL) and new() allocate");   \
    check(enc[2] == &enc_storage && dec[2] == &dec_storage,                                 \
          #CODEC " init() uses the caller's storage");                                      \
    if (!enc[0] || !enc[1] || !dec[0] || !dec[1])                                           \
        return;                                                                             \
                                                                                            \
    ok = 1;                                                                                 \
    for (i = 0; i < 3; i++)                                                                 \
    {                                                                                       \
        for (f = 0; f < FRAMES; f += FRAMES_PER_CALL)                                       \
        {                                                                                   \
            int n = (FRAMES - f < FRAMES_PER_CALL) ? FRAMES - f : FRAMES_PER_CALL;          \
            if (CODEC##_encode(enc[i], &code[i][f*BYTES], &signal[f*FRAME_LEN],             \
                               n*FRAME_LEN) != n*BYTES)                                     \
                ok = 0;                                                                     \
            if (CODEC##_decode(dec[i], &audio[i][f*FRAME_LEN], &code[i][f*BYTES],           \
                               n*BYTES) != n*FRAME_LEN)                                     \
                ok = 0;                                                                     \
        }                                                                                   \
        if (CODEC##_fillin(dec[i], &audio[i][FRAMES*FRAME_LEN], FRAME_LEN) != FRAME_LEN)    \
            ok = 0;                                                                         \
    }                                                                                       \
    check(ok, #CODEC " encode, decode and fillin return the byte and sample counts");       \
    check(memcmp(code[0], code[1], sizeof(code[0])) == 0                                    \
          && memcmp(code[0], code[2], sizeof(code[0])) == 0                                 \
          && memcmp(audio[0], audio[1], sizeof(audio[0])) == 0                              \
          && memcmp(audio[0], audio[2], sizeof(audio[0])) == 0,                             \
          #CODEC " output is the same for every state source");                             \
    check_hash(#CODEC, "bitstream", fnv1a(code[0], sizeof(code[0])), EXPECTED_CODE);        \
    check_hash(#CODEC, "audio", fnv1a(audio[0], sizeof(audio[0])), EXPECTED_AUDIO);         \
                                                                                            \
    check(CODEC##_encode_free(enc[0]) == 0 && CODEC##_encode_free(enc[1]) == 0              \
          && CODEC##_encode_release(enc[2]) == 0                                            \
          && CODEC##_decode_free(dec[0]) == 0 && CODEC##_decode_free(dec[1]) == 0           \
          && CODEC##_decode_release(dec[2]) == 0,                                           \
          #CODEC " free() and release() return 0");                                         \
}

TEST_CODEC(bv16, BV16_FRAME_LEN, BV16_EXPECTED_CODE, BV16_EXPECTED_AUDIO)
TEST_CODEC(bv32, BV32_FRAME_LEN, BV32_EXPECTED_CODE, BV32_EXPECTED_AUDIO)

int main(void)
{
    test_bv16();
    test_bv32();
    printf("%d failures\n", failures);
    return failures ? 1 : 0;
}
