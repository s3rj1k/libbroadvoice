// Ported from src/floating/common/lsp2a.c
module broadvoice;
/*
 * broadvoice - a library for the BroadVoice 16 and 32 codecs
 *
 * lsp2a.c -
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
 * $Id: lsp2a.c,v 1.1.1.1 2009/11/19 12:10:48 steveu Exp $
 */

const Float PI @local = 3.14159265358979;

<*
 Convert line spectral pairs to LPC predictor coefficients.

 @param [in] lsp : "the LPCO line spectral pairs"
 @param [out] a : "the LPCO + 1 predictor coefficients"
 @require lsp.len == LPCO && a.len == LPCO + 1
*>
fn void lsp2a(Float[] lsp, Float[] a)
{
    Float[LPCO + 1] p;
    Float[LPCO + 1] q;

    // Q and P polynomials, less the (1 +- z^-1) factors
    p[0] = 1.0;
    q[0] = 1.0;
    for (int n = 1; n <= LPCO / 2; n++)
    {
        int nor = 2 * n;
        Float c1 = 2.0 * cos(PI * lsp[nor - 1]);
        Float c2 = 2.0 * cos(PI * lsp[nor - 2]);
        for (int i = nor; i >= 2; i--)
        {
            q[i] += q[i - 2] - c1 * q[i - 1];
            p[i] += p[i - 2] - c2 * p[i - 1];
        }
        q[1] -= c1;
        p[1] -= c2;
    }

    // the predictor coefficients
    a[0] = 1.0;
    a[1] = 0.5 * (p[1] + q[1]);
    for (int i = 1, int n = 2; i < LPCO; i++, n++) a[n] = 0.5 * (p[i] + p[n] + q[n] - q[i]);
}
