// Ported from src/floating/bv16/bv16lspdec.c
module broadvoice::bv16;
/*
 * broadvoice - a library for the BroadVoice 16 and 32 codecs
 *
 * bv16lspdec.c - LSP decoding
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
 * $Id: bv16lspdec.c,v 1.1.1.1 2009/11/19 12:10:48 steveu Exp $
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
 Decode the LSPs of a frame from the two-stage VQ indices. If the decoded
 LSPs are out of order (a bit error), the previous frame's LSPs are used.

 @param [inout] lspq : "the decoded LSPs"
 @param [inout] lspidx : "the VQ indices; the sign bit is removed from the second"
 @param [inout] lsppm : "LSP MA predictor memory"
 @param [in] lspq_last : "the previous frame's LSPs"
 @require lspq.len == LPCO && lspidx.len == 2 && lspq_last.len == LPCO
*>
fn void lspdec(Float[] lspq, short[] lspidx, Float[] lsppm, Float[] lspq_last) @private
{
    Float[LPCO] elsp @noinit;
    Float[LPCO] lspe @noinit;
    Float[LPCO] lspeq1 @noinit;
    Float[LPCO] lspeq2 @noinit;

    lsp_predict(lsppm, &elsp);

    // first stage
    lspeq1[..] = LSPECB1[lspidx[0] * LPCO : LPCO];

    // second stage, with the sign in the top half of the index range
    Float sign = 1.0;
    if (lspidx[1] >= LSPECBSZ2)
    {
        sign = -1.0;
        lspidx[1] = (short)((2 * LSPECBSZ2 - 1) - lspidx[1]);
    }
    lspeq2[..] = LSPECB2[lspidx[1] * LPCO : LPCO];

    for (int i = 0; i < LPCO; i++) lspe[i] = lspeq1[i] + sign * lspeq2[i];

    // detect bit errors from the ordering of the first LSPs
    for (int i = 0; i < STBLDIM; i++) lspq[i] = lspe[i] + elsp[i] + LSPMEAN[i];
    if (!stblchck(lspq[:STBLDIM]))
    {
        for (int i = 0; i < LPCO; i++)
        {
            lspq[i] = lspq_last[i];
            lspe[i] = lspq[i] - elsp[i] - LSPMEAN[i];
        }
    }
    else
    {
        for (int i = STBLDIM; i < LPCO; i++) lspq[i] = lspe[i] + elsp[i] + LSPMEAN[i];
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
