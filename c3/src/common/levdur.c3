// Ported from src/floating/common/levdur.c
module broadvoice;
/*
 * broadvoice - a library for the BroadVoice 16 and 32 codecs
 *
 * levdur.c - Levinson Durbin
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
 * $Id: levdur.c,v 1.1.1.1 2009/11/19 12:10:48 steveu Exp $
 */

<*
 Levinson-Durbin recursion: LPC coefficients a from the autocorrelations r.

 If the autocorrelations are ill-conditioned, a keeps the previous frame's
 coefficients old_a; otherwise old_a is updated to the new a.

 @param [in] r : "the autocorrelations, lags 0 .. m"
 @param [inout] a : "the m + 1 LPC coefficients"
 @param [inout] old_a : "the previous frame's LPC coefficients"
 @require r.len >= a.len && old_a.len == a.len && a.len >= 2
*>
fn void levinson(Float[] r, Float[] a, Float[] old_a)
{
    if (durbin(r, a))
    {
        old_a[..] = a[..];
    }
    else
    {
        a[..] = old_a[..];
    }
}

<*
 The recursion itself. Returns false if it is ill-conditioned.
*>
fn bool durbin(Float[] r, Float[] a) @private
{
    int m = (int)a.len - 1;

    a[0] = 1.0;
    if (r[0] <= 0.0) return false;

    Float rc = -r[1] / r[0];
    a[1] = rc;
    Float alpha = r[0] + r[1] * rc;
    if (alpha <= 0.0) return false;

    for (int minc = 2; minc <= m; minc++)
    {
        Float a0 = 0.0;
        for (int ip = 0; ip <= minc - 1; ip++) a0 = a0 + r[minc - ip] * a[ip];
        rc = -a0 / alpha;
        int mh = minc / 2;
        for (int ip = 1; ip <= mh; ip++)
        {
            Float a1 = a[ip] + rc * a[minc - ip];
            a[minc - ip] = a[minc - ip] + rc * a[ip];
            a[ip] = a1;
        }
        a[minc] = rc;
        alpha = alpha + rc * a0;
        if (alpha <= 0.0) return false;
    }
    return true;
}
