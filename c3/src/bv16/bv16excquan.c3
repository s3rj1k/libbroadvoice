// Ported from src/floating/bv16/bv16excquan.c
module broadvoice::bv16;
/*
 * broadvoice - a library for the BroadVoice 16 and 32 codecs
 *
 * bv16excquan.c : Vector Quantizer for 2-Stage Noise Feedback Coding
 *                 with long-term predictive noise feedback coding embedded
 *                 inside the int16_t-term predictive noise feedback coding loop.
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
 Quantize the excitation of one frame, vector by vector, with noise feedback
 coding: the excitation codebook cb is searched (with sign) for the vector
 that minimizes the energy of the noise-feedback-weighted error, given the
 short-term predictor, the noise feedback filters and the 3-tap long-term
 predictor. All filter memories are updated for the next frame.

 @param [out] idx : "codebook index of each vector, the sign as the top bit"
 @param [in] s : "the input speech frame"
 @param [in] aq : "short-term predictor coefficients"
 @param [in] fsz : "short-term noise feedback filter numerator"
 @param [in] fsp : "short-term noise feedback filter denominator"
 @param [in] b : "3-tap pitch predictor"
 @param beta : "1-tap long-term noise feedback filter coefficient"
 @param [inout] stsym : "short-term synthesis filter memory"
 @param [inout] ltsym : "long-term synthesis filter memory"
 @param [inout] ltnfm : "long-term noise feedback filter memory"
 @param [inout] stnfz : "short-term noise feedback filter memory, zero section"
 @param [inout] stnfp : "short-term noise feedback filter memory, pole section"
 @param [in] cb : "the excitation codebook, scaled by the frame gain"
 @param pp : "pitch period"
 @require idx.len == FRSZ / VDIM && s.len == FRSZ && aq.len == LPCO + 1
 @require fsz.len == NSTORDER + 1 && fsp.len == NSTORDER + 1 && b.len == 3
 @require stsym.len == LPCO && ltsym.len == MAXPP1 + FRSZ && ltnfm.len == MAXPP1 + FRSZ
 @require stnfz.len == NSTORDER && stnfp.len == NSTORDER && cb.len == VDIM * CBSZ
*>
fn void excquan(short[] idx, Float[] s, Float[] aq, Float[] fsz, Float[] fsp, Float[] b, Float beta,
                Float[] stsym, Float[] ltsym, Float[] ltnfm, Float[] stnfz, Float[] stnfp, Float[] cb, int pp) @private
{
    Float[VDIM] qzir @noinit;               /* zero-input response */
    Float[VDIM * CBSZ] qzsr @noinit;        /* negated zero-state response of the codebook */
    Float[VDIM] uq @noinit;                 /* selected codevector, with sign */
    Float[LPCO + FRSZ] buf1 @noinit;        /* synthesis filter memory, then signal */
    Float[NSTORDER + FRSZ] buf2 @noinit;    /* noise feedback filter memory, zero section */
    Float[NSTORDER + FRSZ] buf3 @noinit;    /* noise feedback filter memory, pole section */
    Float[VDIM] buf4 @noinit;
    Float[VDIM] buf5 @noinit;
    Float[VDIM] buf6 @noinit;
    Float[VDIM] ltfv @noinit;               /* long-term filtered vector */
    Float[VDIM] ppv @noinit;                /* pitch-predicted vector */

    // filter memories into the buffers, oldest first
    for (int i = 0; i < LPCO; i++) buf1[i] = stsym[LPCO - 1 - i];
    for (int i = 0; i < NSTORDER; i++)
    {
        buf2[i] = stnfz[NSTORDER - 1 - i];
        buf3[i] = stnfp[NSTORDER - 1 - i];
    }

    // negated zero-state response of each codevector
    for (int j = 0; j < CBSZ; j++)
    {
        for (int i = 0; i < VDIM; i++)
        {
            Float c = cb[j * VDIM + i];
            // short-term prediction
            Float a0 = 0.0;
            for (int n = i; n > 0; n--) a0 -= buf4[i - n] * aq[n];
            buf4[i] = a0 + c;
            // noise feedback filter
            Float a1 = 0.0;
            for (int n = i; n > 0; n--) a1 += (buf5[i - n] * fsz[n]) - (buf6[i - n] * fsp[n]);
            buf6[i] = a1;
            qzsr[j * VDIM + i] = c + a0 + a1;
            buf5[i] = -qzsr[j * VDIM + i];
        }
    }

    for (int m = 0; m < FRSZ; m += VDIM)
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
            Float a0 = 0.0;
            for (int i = LPCO; i > 0; i--) a0 -= buf1[n + LPCO - i] * aq[i];
            Float a1 = 0.0;
            for (int i = NSTORDER; i > 0; i--) a1 += (buf2[n + NSTORDER - i] * fsz[i]) - (buf3[n + NSTORDER - i] * fsp[i]);
            buf3[n + NSTORDER] = a1;
            Float a2 = s[n] - (a0 + a1);                // v[n]
            qzir[k] = a2 - ltfv[k];                     // q[n] = u[n] during the ZIR
            a0 += ppv[k];                               // qs[n]
            buf1[n + LPCO] = a0;
            a2 -= ppv[k];                               // qszi[n]
            buf2[n + NSTORDER] = a2;
        }

        // codebook search: the codevector and sign minimizing the energy of q[n]
        Float emin = 1e30;
        Float sign = 0.0;
        int jmin = 0;
        for (int j = 0; j < CBSZ; j++)
        {
            Float e = 0.0;
            for (int n = 0; n < VDIM; n++)
            {
                Float d = qzir[n] - qzsr[j * VDIM + n];     // positive sign (negated ZSR)
                e += d * d;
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
                Float d = qzir[n] + qzsr[j * VDIM + n];     // negative sign
                e += d * d;
            }
            if (e < emin)
            {
                jmin = j;
                emin = e;
                sign = -1.0;
            }
        }
        idx[m / VDIM] = (short)(sign == 1.0 ? jmin : jmin + CBSZ);    // sign in the top bit
        for (int n = 0; n < VDIM; n++) uq[n] = sign * cb[jmin * VDIM + n];

        // update the filter memories with the chosen excitation
        for (int k = 0; k < VDIM; k++)
        {
            int n = m + k;
            ltsym[MAXPP1 + n] = ppv[k] + uq[k];         // long-term synthesis filter
            Float a0 = 0.0;
            for (int i = LPCO; i > 0; i--) a0 -= buf1[n + LPCO - i] * aq[i];
            buf1[n + LPCO] = a0 + ltsym[MAXPP1 + n];    // short-term synthesis filter
            Float a1 = 0.0;
            for (int i = NSTORDER; i > 0; i--) a1 += (buf2[n + NSTORDER - i] * fsz[i]) - (buf3[n + NSTORDER - i] * fsp[i]);
            buf3[n + NSTORDER] = a1;                    // noise feedback, pole section
            Float v = s[n] - a0 - a1;
            buf2[n + NSTORDER] = v - ltsym[MAXPP1 + n]; // noise feedback, zero section
            ltnfm[MAXPP1 + n] = v - ltfv[k] - uq[k];    // long-term noise feedback filter
        }
    }

    // memories after the frame, newest first
    for (int i = 0; i < LPCO; i++) stsym[i] = buf1[FRSZ + LPCO - 1 - i];
    for (int i = 0; i < NSTORDER; i++)
    {
        stnfz[i] = buf2[FRSZ + NSTORDER - 1 - i];
        stnfp[i] = buf3[FRSZ + NSTORDER - 1 - i];
    }
    // shift the long-term memories by one frame (overlapping: copy forwards)
    for (int i = 0; i < MAXPP1; i++)
    {
        ltnfm[i] = ltnfm[FRSZ + i];
        ltsym[i] = ltsym[FRSZ + i];
    }
}
