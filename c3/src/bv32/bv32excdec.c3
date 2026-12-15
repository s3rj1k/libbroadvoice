// Ported from src/floating/bv32/bv32excdec.c
module broadvoice::bv32;
/*
 * broadvoice - a library for the BroadVoice 16 and 32 codecs
 *
 * excdec.c - Excitation signal decoding including long-term synthesis.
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
 * $Id: bv32excdec.c,v 1.1.1.1 2009/11/19 12:10:48 steveu Exp $
 */

<*
 Decode the excitation of one frame (NSF subframes, each with its own gain)
 and run the long-term synthesis filter. Returns the energy of the scaled
 excitation of the last subframe.

 @param [inout] ltsym : "long-term synthesis filter memory, LTMOFF + FRSZ"
 @param [in] idx : "excitation codebook index of each vector"
 @param [in] gainq : "quantized linear gain of each subframe"
 @param [in] b : "the 3-tap pitch predictor"
 @param pp : "pitch period"
 @require ltsym.len == LTMOFF + FRSZ && idx.len == NVPSF && gainq.len == NSF && b.len == 3
*>
fn Float excdec_w_lt_synth(Float[] ltsym, short[] idx, Float[] gainq, Float[] b, int pp) @private
{
    Float e = 0.0;
    int base = LTMOFF - pp + 1;         // pitch-predicted sample for k = 0

    for (int i = 0; i < NSF; i++)
    {
        e = 0.0;
        for (int m = 0; m < SFRSZ; m += VDIM)
        {
            // sign is folded into the codebook index
            int id = idx[(i * SFRSZ + m) / VDIM];
            Float gain = gainq[i];
            if (id >= CBSZ)
            {
                gain = -gainq[i];
                id -= CBSZ;
            }
            for (int n = 0; n < VDIM; n++)
            {
                int k = i * SFRSZ + m + n;
                Float a0 = b[0] * ltsym[base + k];
                a0 += b[1] * ltsym[base + k - 1];
                a0 += b[2] * ltsym[base + k - 2];       // pitch predicted value
                Float t = CCCB[id * VDIM + n] * gain;
                e += t * t;
                ltsym[LTMOFF + k] = a0 + t;             // add the scaled codevector
            }
        }
    }
    return e;
}
