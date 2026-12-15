// Ported from src/floating/bv16/bv16lspquan.c
module broadvoice::bv16;
/*
 * broadvoice - a library for the BroadVoice 16 and 32 codecs
 *
 * bv16lspquan.c - LSP quantization based on inter-frame moving-average
 *                 prediction and two-stage VQ.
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
 Quantize the LSPs of a frame with a two-stage VQ of the MA prediction error:
 a plain MSE first stage and a signed, weighted second stage.

 @param [inout] lspq : "the quantized LSPs"
 @param [out] lspidx : "the two VQ indices"
 @param [in] lsp : "the LSPs to quantize"
 @param [inout] lsppm : "LSP MA predictor memory"
 @require lspq.len == LPCO && lspidx.len == 2 && lsp.len == LPCO
*>
fn void lspquan(Float[] lspq, short[] lspidx, Float[] lsp, Float[] lsppm) @private
{
    Float[LPCO] d @noinit;
    Float[LPCO] w @noinit;
    Float[LPCO] elsp @noinit;
    Float[LPCO] lspe @noinit;
    Float[LPCO] lspa @noinit;
    Float[LPCO] lspeq1 @noinit;
    Float[LPCO] lspeq2 @noinit;

    // weights for the weighted MSE: inverse of the smaller neighbouring spacing
    for (int i = 0; i < LPCO - 1; i++) d[i] = lsp[i + 1] - lsp[i];
    w[0] = 1.0 / d[0];
    for (int i = 1; i < LPCO - 1; i++)
    {
        if (d[i] < d[i - 1])
        {
            w[i] = 1.0 / d[i];
        }
        else
        {
            w[i] = 1.0 / d[i - 1];
        }
    }
    w[LPCO - 1] = 1.0 / d[LPCO - 2];

    // prediction error
    lsp_predict(lsppm, &elsp);
    for (int i = 0; i < LPCO; i++) lspe[i] = lsp[i] - LSPMEAN[i] - elsp[i];

    // first stage: MSE
    lspidx[0] = (short)vqmse(&lspeq1, &lspe, &LSPECB1);

    // second stage: signed codebook, weighted MSE, on the first stage's error
    for (int i = 0; i < LPCO; i++) d[i] = lspe[i] - lspeq1[i];
    for (int i = 0; i < LPCO; i++) lspa[i] = LSPMEAN[i] + elsp[i] + lspeq1[i];
    lspidx[1] = (short)svqwmse(&lspeq2, &d, &lspa, &w, &LSPECB2);

    for (int i = 0; i < LPCO; i++) lspe[i] = lspeq1[i] + lspeq2[i];
    lsp_update_memory(lsppm, &lspe);

    for (int i = 0; i < LPCO; i++) lspq[i] = lspa[i] + lspeq2[i];

    // guarantee a stable LPC filter
    stblz_lsp(lspq);
}

<*
 MSE vector quantization of x with codebook cb. Returns the index and sets
 xq to the chosen codevector.
 @require xq.len == x.len && cb.len % x.len == 0
*>
fn int vqmse(Float[] xq, Float[] x, Float[] cb) @private
{
    int vdim = (int)x.len;
    int cbsz = (int)cb.len / vdim;
    Float dmin = 1.0e30;
    int idx = 0;
    for (int j = 0; j < cbsz; j++)
    {
        Float d = 0.0;
        for (int k = 0; k < vdim; k++)
        {
            Float e = x[k] - cb[j * vdim + k];
            d += e * e;
        }
        if (d < dmin)
        {
            dmin = d;
            idx = j;
        }
    }
    xq[..] = cb[idx * vdim : vdim];
    return idx;
}

<*
 Signed weighted-MSE vector quantization of x with codebook cb. Candidates
 whose first STBLDIM values, added to xa, are not a stable LSP vector are
 skipped. Returns the index, with negative-sign codevectors mapped to the
 top half of the range, and sets xq to the signed codevector.
 @require xq.len == x.len && xa.len >= STBLDIM && w.len == x.len && cb.len % x.len == 0
*>
fn int svqwmse(Float[] xq, Float[] x, Float[] xa, Float[] w, Float[] cb) @private
{
    Float[STBLDIM] xqc @noinit;
    int vdim = (int)x.len;
    int cbsz = (int)cb.len / vdim;
    Float dmin = 1e30;
    int idx = -1;
    Float sign = 1.0;

    for (int j = 0; j < cbsz; j++)
    {
        Float[] c = cb[j * vdim : vdim];

        // negative sign
        Float d = 0.0;
        for (int k = 0; k < vdim; k++)
        {
            Float e = x[k] + c[k];
            d += w[k] * e * e;
        }
        if (d < dmin)
        {
            for (int k = 0; k < STBLDIM; k++) xqc[k] = xa[k] - c[k];
            if (stblchck(&xqc))
            {
                dmin = d;
                idx = j;
                sign = -1.0;
            }
        }

        // positive sign
        d = 0.0;
        for (int k = 0; k < vdim; k++)
        {
            Float e = x[k] - c[k];
            d += w[k] * e * e;
        }
        if (d < dmin)
        {
            for (int k = 0; k < STBLDIM; k++) xqc[k] = xa[k] + c[k];
            if (stblchck(&xqc))
            {
                dmin = d;
                idx = j;
                sign = 1.0;
            }
        }
    }

    if (idx == -1)
    {
        printf("\nWARNING: Encoder-decoder synchronization lost for clean channel!!!\n");
        idx = 0;
        sign = 1.0;
    }
    for (int k = 0; k < vdim; k++) xq[k] = sign * cb[idx * vdim + k];
    if (sign < 0) idx = (2 * cbsz - 1) - idx;
    return idx;
}
