// Ported from src/floating/bv32/bv32excquan.c
module broadvoice::bv32;
/*
 * broadvoice - a library for the BroadVoice 16 and 32 codecs
 *
 * excquan.c -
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
 */

<*
 Quantize the excitation of one subframe, vector by vector, with noise
 feedback coding: the codebook cb is searched (with sign) for the vector
 that minimizes the energy of the noise-feedback-weighted error, given the
 noise feedback filter h and the 3-tap long-term predictor. All filter
 memories are updated for the next subframe.

 @param [inout] qv : "the quantized excitation"
 @param [out] idx : "codebook index of each vector, the sign as the top bit"
 @param [in] d : "the short-term prediction residual"
 @param [in] h : "noise feedback filter coefficients"
 @param [in] b : "3-tap pitch predictor"
 @param beta : "1-tap long-term noise feedback filter coefficient"
 @param [inout] ltsym : "long-term synthesis filter memory"
 @param [inout] ltnfm : "long-term noise feedback filter memory"
 @param [inout] stnfm : "short-term noise feedback filter memory"
 @param [in] cb : "the excitation codebook, scaled by the subframe gain"
 @param pp : "pitch period"
 @require qv.len == SFRSZ && idx.len == NVPSSF && d.len == SFRSZ && h.len == LPCO + 1 && b.len == 3
 @require ltsym.len == MAXPP1 + FRSZ && ltnfm.len == MAXPP1 + FRSZ && stnfm.len == LPCO
 @require cb.len == VDIM * CBSZ
*>
fn void excquan(Float[] qv, short[] idx, Float[] d, Float[] h, Float[] b, Float beta,
                Float[] ltsym, Float[] ltnfm, Float[] stnfm, Float[] cb, int pp) @private
{
    Float[VDIM] qzir @noinit;               /* zero-input response */
    Float[VDIM * CBSZ] qzsr @noinit;        /* zero-state response of the codebook */
    Float[VDIM] zbuf @noinit;               /* selected codevector, with sign */
    Float[LPCO + SFRSZ] buf @noinit;        /* noise feedback filter memory, then signal */
    Float[VDIM] ltfv @noinit;               /* long-term filtered vector */
    Float[VDIM] ppv @noinit;                /* pitch-predicted vector */

    // filter memory into the buffer, oldest first
    for (int i = 0; i < LPCO; i++) buf[i] = stnfm[LPCO - 1 - i];

    // zero-state response of each codevector through the noise feedback filter
    for (int j = 0; j < CBSZ; j++)
    {
        Float[] z = qzsr[j * VDIM : VDIM];
        z[0] = cb[j * VDIM];
        for (int n = 1; n < VDIM; n++)
        {
            Float a0 = cb[j * VDIM + n];
            for (int i = 0; i < n; i++) a0 -= z[i] * h[n - i];
            z[n] = a0;
        }
    }

    for (int m = 0; m < SFRSZ; m += VDIM)
    {
        // pitch-predicted vector; independent of the codevector tried as
        // long as VDIM is less than the minimum pitch period
        for (int k = 0; k < VDIM; k++)
        {
            int n = m + k;
            int q = MAXPP1 + n - pp + 1;
            Float a1 = b[0] * ltsym[q];
            a1 += b[1] * ltsym[q - 1];
            a1 += b[2] * ltsym[q - 2];
            ppv[k] = a1;
            ltfv[k] = a1 + beta * ltnfm[MAXPP1 + n - pp];
        }

        // zero-input response
        for (int k = 0; k < VDIM; k++)
        {
            int n = m + k;
            Float a0 = d[n];
            for (int i = LPCO; i > 0; i--) a0 -= buf[n + LPCO - i] * h[i];
            qzir[k] = a0 - ltfv[k];                     // q[n] = u[n] during the ZIR
            a0 -= ppv[k];
            buf[n + LPCO] = a0;                         // qs[n]
        }

        // codebook search: the codevector and sign minimizing the energy of q[n]
        Float emin = 1.0e30;
        Float sign = 1.0;
        int jmin = 0;
        for (int j = 0; j < CBSZ; j++)
        {
            Float e = 0.0;
            for (int n = 0; n < VDIM; n++)
            {
                Float t = qzir[n] - qzsr[j * VDIM + n];
                e += t * t;
            }
            if (e < emin)
            {
                jmin = j;
                emin = e;
                sign = 1.0;
            }
            e = 0.0;
            for (int n = 0; n < VDIM; n++)
            {
                Float t = qzir[n] + qzsr[j * VDIM + n];
                e += t * t;
            }
            if (e < emin)
            {
                jmin = j;
                emin = e;
                sign = -1.0;
            }
        }
        idx[m / VDIM] = (short)(sign == 1.0 ? jmin : jmin + CBSZ);    // sign in the top bit
        for (int n = 0; n < VDIM; n++) zbuf[n] = sign * cb[jmin * VDIM + n];

        // update the filter memories with the chosen excitation
        for (int k = 0; k < VDIM; k++)
        {
            int n = m + k;
            Float a0 = d[n];
            for (int i = LPCO; i > 0; i--) a0 -= buf[n + LPCO - i] * h[i];
            Float a1 = a0 - ltfv[k];                    // u[n]
            a1 -= zbuf[k];                              // quantization error q[n]
            ltnfm[MAXPP1 + n] = a1;
            qv[n] = zbuf[k] + ppv[k];
            ltsym[MAXPP1 + n] = qv[n];
            a0 -= qv[n];                                // qs[n]
            buf[n + LPCO] = a0;
        }
    }

    // memory after the subframe, newest first
    for (int i = 0; i < LPCO; i++) stnfm[i] = buf[SFRSZ + LPCO - 1 - i];
    // shift the long-term memories by one subframe (overlapping: copy forwards)
    for (int i = 0; i < MAXPP1; i++)
    {
        ltnfm[i] = ltnfm[SFRSZ + i];
        ltsym[i] = ltsym[SFRSZ + i];
    }
}
