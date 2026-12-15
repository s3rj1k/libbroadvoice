// Ported from src/floating/common/allzero.c
module broadvoice;
/*
 * broadvoice - a library for the BroadVoice 16 and 32 codecs
 *
 * allzero.c -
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
 * $Id: allzero.c,v 1.1.1.1 2009/11/19 12:10:48 steveu Exp $
 */

const int MAXDIM @local = 160;      /* maximum vector dimension */
const int MAXORDER @local = LPCO;   /* maximum filter order */

<*
 All-zero (prediction error) filter A(z): y[n] = sum(a[i]*x[n-i], i = 0..m),
 where m = mem.len is the filter order. x and y may be the same slice.

 @param [in] a : "the m + 1 prediction coefficients"
 @param [in] x : "the input signal"
 @param [out] y : "the output signal"
 @param [inout] mem : "the filter memory, newest sample first"
 @param update : "store the filter memory after filtering"
 @require mem.len <= MAXORDER && x.len <= MAXDIM
 @require a.len == mem.len + 1 && y.len == x.len
*>
fn void azfilter(Float[] a, Float[] x, Float[] y, Float[] mem, bool update)
{
    // buf holds the memory (oldest first) followed by the input
    Float[MAXORDER + MAXDIM] buf @noinit;
    int m = (int)mem.len;
    int lg = (int)x.len;

    for (int i = 0; i < m; i++) buf[i] = mem[m - 1 - i];

    for (int n = 0; n < lg; n++)
    {
        Float a0 = 0.0;
        for (int i = m; i > 0; i--) a0 += buf[n + m - i] * a[i];
        buf[n + m] = x[n];
        // the last multiply-add is done separately
        y[n] = a0 + x[n] * a[0];
    }

    // newest first; with lg == 0 this copies the memory back unchanged
    if (update)
    {
        for (int i = 0; i < m; i++) mem[i] = buf[lg + m - 1 - i];
    }
}
