// Ported from src/floating/bv32/bv32lspdec.c
module broadvoice::bv32;
/*
 * broadvoice - a library for the BroadVoice 16 and 32 codecs
 *
 * bv32lspdec.c - Decode LSPs.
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
 * $Id: bv32lspdec.c,v 1.1.1.1 2009/11/19 12:10:48 steveu Exp $
 */

<*
 MA-predicted LSP vector from the predictor memory.
 @require lsppm.len == LPCO * LSPPORDER && elsp.len == LPCO
*>
fn void lsp_predict(Float[] lsppm, Float[] elsp) @private
{
    for (int i = 0; i < LPCO; i++)
    {
        Float a0 = 0.0;
        for (int k = 0; k < LSPPORDER; k++) a0 += LSPP[i * LSPPORDER + k] * lsppm[i * LSPPORDER + k];
        elsp[i] = a0;
    }
}

<*
 Push the prediction errors lspe into the LSP MA predictor memory.
 @require lsppm.len == LPCO * LSPPORDER && lspe.len == LPCO
*>
fn void lsp_update_memory(Float[] lsppm, Float[] lspe) @private
{
    for (int i = LPCO - 1; i >= 0; i--)
    {
        Float[] row = lsppm[i * LSPPORDER : LSPPORDER];
        for (int k = LSPPORDER - 1; k > 0; k--) row[k] = row[k - 1];
        row[0] = lspe[i];
    }
}

<*
 Decode the LSPs of a frame from the VQ indices (first stage, then a split
 second stage). If the first LSPs are out of order (a bit error), the
 previous frame's LSPs are used.

 @param [inout] lspq : "the decoded LSPs"
 @param [in] lspidx : "the three VQ indices"
 @param [inout] lsppm : "LSP MA predictor memory"
 @param [in] lspq_last : "the previous frame's LSPs"
 @require lspq.len == LPCO && lspidx.len == 3 && lspq_last.len == LPCO
*>
fn void lspdec(Float[] lspq, short[] lspidx, Float[] lsppm, Float[] lspq_last) @private
{
    Float[LPCO] elsp @noinit;
    Float[LPCO] lspe @noinit;
    Float[LPCO] lspeq1 @noinit;
    Float[LPCO] lspeq2 @noinit;

    lsp_predict(lsppm, &elsp);

    lspeq1[..] = LSPECB1[lspidx[0] * LPCO : LPCO];
    lspeq2[:SVD1] = LSPECB21[lspidx[1] * SVD1 : SVD1];
    lspeq2[SVD1:SVD2] = LSPECB22[lspidx[2] * SVD2 : SVD2];

    for (int i = 0; i < LPCO; i++)
    {
        lspe[i] = lspeq1[i] + lspeq2[i];
        lspq[i] = lspe[i] + elsp[i] + LSPMEAN[i];
    }

    // detect bit errors from the ordering of the first LSPs
    if (!stblchck(lspq[:SVD1]))
    {
        for (int i = 0; i < LPCO; i++)
        {
            lspq[i] = lspq_last[i];
            lspe[i] = lspq[i] - elsp[i] - LSPMEAN[i];
        }
    }

    lsp_update_memory(lsppm, &lspe);

    // guarantee a stable LPC filter
    stblz_lsp(lspq);
}

<*
 Update the LSP predictor memory for a lost frame that reuses lspq.
 @require lspq.len == LPCO
*>
fn void lspplc(Float[] lspq, Float[] lsppm) @private
{
    Float[LPCO] elsp @noinit;
    Float[LPCO] lspe @noinit;

    lsp_predict(lsppm, &elsp);
    for (int i = 0; i < LPCO; i++) lspe[i] = lspq[i] - LSPMEAN[i] - elsp[i];
    lsp_update_memory(lsppm, &lspe);
}
