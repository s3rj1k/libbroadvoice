// Ported from src/floating/bv16/bv16ptquan.c
module broadvoice::bv16;
/*
 * broadvoice - a library for the BroadVoice 16 and 32 codecs
 *
 * ptquan.c - Pitch quantizer
 *
 * Adapted by Steve Underwood <steveu@coppice.org> from code which is
 * Copyright 2000-2009 Broadcom Corporation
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
 *
 * $Id: bv16ptquan.c,v 1.1.1.1 2009/11/19 12:10:48 steveu Exp $
 */

<*
 Quantize the 3-tap pitch predictor for pitch period pp: choose the codebook
 entry with the highest correlation, decode its taps into b, and return its
 index. re gets the residual energy after pitch prediction.

 @param [in] x : "the signal: XOFF samples of history, then the frame"
 @param [inout] b : "the 3 decoded taps"
 @param [out] re : "residual energy"
 @require x.len >= XOFF + FRSZ && b.len == 3
*>
fn int pitchtapquan(Float[] x, int pp, Float[] b, Float* re) @private
{
    Float[9] p @noinit;
    int ppm2 = pp - 2;

    // correlations of the frame with the signal at lags pp - 1 .. pp + 1
    for (int i = 0; i < 3; i++)
    {
        Float t = 0.0;
        for (int j = 0; j < FRSZ; j++) t += x[XOFF + j] * x[XOFF - ppm2 - i - 1 + j];
        p[i] = t;
    }

    // energies and cross terms of the lagged signal: a window of three
    // consecutive samples s0, s1, s2 sliding from q
    int q = XOFF - ppm2 - 3;
    Float s0 = x[q];
    Float s1 = x[q + 1];
    Float s2 = x[q + 2];
    q++;
    Float t0 = s0 * s0;
    p[8] = t0;
    Float t1 = s0 * s1;
    p[4] = t1;
    p[5] = s0 * s2;
    s0 = x[q];
    s1 = x[q + 1];
    s2 = x[q + 2];
    q++;
    Float t2 = s0 * s0;
    p[8] += t2;
    p[4] += s0 * s1;
    p[5] += s0 * s2;
    for (int i = 0; i < FRSZ - 2; i++)
    {
        s0 = x[q];
        s1 = x[q + 1];
        s2 = x[q + 2];
        q++;
        p[8] += s0 * s0;
        p[4] += s0 * s1;
        p[5] += s0 * s2;
    }
    s0 = x[q];
    s1 = x[q + 1];
    p[7] = p[8] + (s0 * s0) - t0;
    p[3] = p[4] + (s0 * s1) - t1;
    p[6] = p[7] + (s1 * s1) - t2;

    // codebook search
    Float cormax = -1.0e30;
    int qidx = 0;
    for (int i = 0; i < PPCBSZ; i++)
    {
        Float cor = 0.0;
        for (int j = 0; j < 9; j++) cor += bv16_pp9cb[i * 9 + j] * p[j];
        if (cor > cormax)
        {
            cormax = cor;
            qidx = i;
        }
    }
    for (int i = 0; i < 3; i++) b[i] = bv16_pp9cb[qidx * 9 + i] * 0.5;

    // residual energy after pitch prediction
    Float t = 0.0;
    for (int i = 0; i < FRSZ; i++)
    {
        int k = XOFF - ppm2 - 1 + i;
        Float r = x[XOFF + i] - b[0] * x[k] - b[1] * x[k - 1] - b[2] * x[k - 2];
        t += r * r;
    }
    *re = t;
    return qidx;
}
