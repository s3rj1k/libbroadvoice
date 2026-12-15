// Ported from src/floating/bv32/bv32lspquan.c
module broadvoice::bv32;
/*
 * broadvoice - a library for the BroadVoice 16 and 32 codecs
 *
 * lspquan.c - Quantize LSPs.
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
 an MSE first stage and a split weighted-MSE second stage (SVD1 + SVD2
 values), whose first part only considers stable LSP vectors.

 @param [inout] lspq : "the quantized LSPs"
 @param [out] lspidx : "the three VQ indices"
 @param [in] lsp : "the LSPs to quantize"
 @param [inout] lsppm : "LSP MA predictor memory"
 @require lspq.len == LPCO && lspidx.len == 3 && lsp.len == LPCO
*>
fn void lspquan(Float[] lspq, short[] lspidx, Float[] lsp, Float[] lsppm) @private
{
    Float[LPCO] d @noinit;
    Float[LPCO] w @noinit;
    Float[LPCO] elsp @noinit;
    Float[LPCO] lspe @noinit;
    Float[LPCO] lspeq1 @noinit;
    Float[LPCO] lspeq2 @noinit;
    Float[LPCO] lspa @noinit;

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

    // second stage on the first stage's error, split in two
    for (int i = 0; i < LPCO; i++) d[i] = lspe[i] - lspeq1[i];
    for (int i = 0; i < SVD1; i++) lspa[i] = LSPMEAN[i] + elsp[i] + lspeq1[i];
    lspidx[1] = (short)vqwmse_stbl(lspeq2[:SVD1], d[:SVD1], w[:SVD1], lspa[:SVD1], &LSPECB21);
    lspidx[2] = (short)vqwmse(lspeq2[SVD1:SVD2], d[SVD1:SVD2], w[SVD1:SVD2], &LSPECB22);

    for (int i = 0; i < LPCO; i++) lspe[i] = lspeq1[i] + lspeq2[i];
    lsp_update_memory(lsppm, &lspe);

    for (int i = 0; i < LPCO; i++) lspq[i] = lspe[i] + elsp[i] + LSPMEAN[i];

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
 Weighted-MSE vector quantization of x with codebook cb, considering only
 codevectors that, added to xa, give a stable (non-negative, ordered) LSP
 vector. Falls back to index 1 if there is none.
 @require xq.len == x.len && w.len == x.len && xa.len == x.len && cb.len % x.len == 0
*>
fn int vqwmse_stbl(Float[] xq, Float[] x, Float[] w, Float[] xa, Float[] cb) @private
{
    Float[LPCO] xqc @noinit;
    int vdim = (int)x.len;
    int cbsz = (int)cb.len / vdim;
    Float dmin = 1.0e30;
    int idx = -1;
    for (int j = 0; j < cbsz; j++)
    {
        Float[] c = cb[j * vdim : vdim];
        for (int k = 0; k < vdim; k++) xqc[k] = xa[k] + c[k];
        bool stable = stblchck(xqc[:vdim]);
        Float d = 0.0;
        for (int k = 0; k < vdim; k++)
        {
            Float a0 = x[k] - c[k];
            d += w[k] * a0 * a0;
        }
        if (stable && d < dmin)
        {
            dmin = d;
            idx = j;
        }
    }
    // no stable codevector: encoder-decoder synchronization is lost
    if (idx == -1) idx = 1;
    xq[..] = cb[idx * vdim : vdim];
    return idx;
}

<*
 Weighted-MSE vector quantization of x with codebook cb. If no distance is
 below the initial bound (e.g. infinite weights from coincident LSPs), the
 first codevector is used.
 @require xq.len == x.len && w.len == x.len && cb.len % x.len == 0
*>
fn int vqwmse(Float[] xq, Float[] x, Float[] w, Float[] cb) @private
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
            Float a0 = x[k] - cb[j * vdim + k];
            d += w[k] * a0 * a0;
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
