// Ported from src/floating/common/autocor.c
module broadvoice;
/*
 * broadvoice - a library for the BroadVoice 16 and 32 codecs
 *
 * autocor.c -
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
 * $Id: autocor.c,v 1.1.1.1 2009/11/19 12:10:48 steveu Exp $
 */

const int WINSZ @local = 320;       /* maximum analysis window size */

<*
 Autocorrelation of the windowed signal, r[i] for lags 0 .. r.len - 1.

 @param [out] r : "the autocorrelations"
 @param [in] x : "the input signal"
 @param [in] window : "the analysis window, as long as x"
 @require window.len == x.len && x.len <= WINSZ
*>
fn void autocor(Float[] r, Float[] x, Float[] window)
{
    Float[WINSZ] buf @noinit;
    int l_window = (int)x.len;

    for (int n = 0; n < l_window; n++) buf[n] = x[n] * window[n];

    foreach (lag, &ri : r)
    {
        int i = (int)lag;
        Float a0 = 0.0;
        for (int n = i; n < l_window; n++) a0 += buf[n] * buf[n - i];
        *ri = a0;
    }
}
