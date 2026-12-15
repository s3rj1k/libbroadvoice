// Ported from src/floating/common/stblzlsp.c
module broadvoice;
/*
 * broadvoice - a library for the BroadVoice 16 and 32 codecs
 *
 * stblzlsp.c - Find stability flag (LSPs)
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
 * $Id: stblzlsp.c,v 1.1.1.1 2009/11/19 12:10:48 steveu Exp $
 */

<*
 Make an LSP vector stable: sort it, then impose the minimum value, the
 maximum value and the minimum spacing, so the synthesis filter is not
 marginally stable.

 @param [inout] lsp : "the LSP vector"
 @require lsp.len >= 1
*>
fn void stblz_lsp(Float[] lsp)
{
    int order = (int)lsp.len;

    // bubble sort: repeat until there is no order reversal
    bool swapped;
    do
    {
        swapped = false;
        for (int i = 0; i < order - 1; i++)
        {
            if (lsp[i] > lsp[i + 1])
            {
                Float a0 = lsp[i + 1];
                lsp[i + 1] = lsp[i];
                lsp[i] = a0;
                swapped = true;
            }
        }
    }
    while (swapped);

    // basic LSP properties
    Float maxtmp = LSPMAX - (Float)(order - 1) * DLSPMIN;
    if (lsp[0] < LSPMIN)
    {
        lsp[0] = LSPMIN;
    }
    else if (lsp[0] > maxtmp)
    {
        lsp[0] = maxtmp;
    }
    for (int i = 0; i < order - 1; i++)
    {
        // lower and upper bound for lsp[i + 1]
        Float mintmp = lsp[i] + DLSPMIN;
        maxtmp += DLSPMIN;
        if (lsp[i + 1] < mintmp)
        {
            lsp[i + 1] = mintmp;        // minimum spacing to lsp[i]
        }
        else if (lsp[i + 1] > maxtmp)
        {
            lsp[i + 1] = maxtmp;        // leave room for the remaining LSPs
        }
    }
}
