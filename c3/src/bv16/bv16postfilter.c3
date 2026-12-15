// Ported from src/floating/bv16/bv16postfilter.c
module broadvoice::bv16;
/*
 * broadvoice - a library for the BroadVoice 16 and 32 codecs
 *
 * postfilt.c - Pitch postfilter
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
 * $Id: bv16postfilter.c,v 1.1.1.1 2009/11/19 12:10:48 steveu Exp $
 */

<*
 Adaptive pitch postfilter for one frame of decoded speech.

 @param [in] s : "decoded speech: XQOFF samples of history, then the frame"
 @param pp : "decoded pitch period"
 @param [inout] ma_a : "moving average of the normalized pitch correlation"
 @param [inout] b_prv : "previous frame's postfilter taps"
 @param [inout] pp_prv : "previous frame's postfilter pitch period"
 @param [inout] e : "the postfiltered frame"
 @require s.len == LXQ && b_prv.len == 2 && e.len == FRSZ
*>
fn void postfilter(Float[] s, int pp, Float* ma_a, Float[] b_prv, int* pp_prv, Float[] e) @private
{
    // pitch search around the decoded pitch
    int pptmin = pp - DPPQNS;
    int pptmax = pp + DPPQNS;
    if (pptmin < MINPP)
    {
        pptmin = MINPP;
        pptmax = pptmin + 2 * DPPQNS;
    }
    else if (pptmax > MAXPP)
    {
        pptmax = MAXPP;
        pptmin = pptmax - 2 * DPPQNS;
    }

    Float rx0 = 0.0;
    Float rx1 = 0.0;
    Float rx0x1 = 0.0;
    for (int n = 0; n < FRSZ; n++)
    {
        rx0 += s[XQOFF + n] * s[XQOFF + n];
        rx1 += s[XQOFF + n - pptmin] * s[XQOFF + n - pptmin];
        rx0x1 += s[XQOFF + n] * s[XQOFF + n - pptmin];
    }
    int ppnew = pptmin;
    Float rx0rx1max = rx0 * rx1;
    Float rx0x1max = rx0x1;
    Float rx0x1sqmax = rx0x1 * rx0x1;
    for (int ppt = pptmin + 1; ppt <= pptmax; ppt++)
    {
        // slide the lagged energy window by one sample
        rx1 -= s[XQOFF + FRSZ - ppt] * s[XQOFF + FRSZ - ppt];
        rx1 += s[XQOFF - ppt] * s[XQOFF - ppt];
        Float rx0rx1 = rx0 * rx1;
        rx0x1 = 0.0;
        for (int n = 0; n < FRSZ; n++) rx0x1 += s[XQOFF + n] * s[XQOFF + n - ppt];
        Float rx0x1sq = rx0x1 * rx0x1;
        if (rx0x1sq * rx0rx1max > rx0x1sqmax * rx0rx1)
        {
            ppnew = ppt;
            rx0x1sqmax = rx0x1sq;
            rx0x1max = rx0x1;
            rx0rx1max = rx0rx1;
        }
    }

    // all-zero pitch postfilter
    Float a;
    if (rx0rx1max == 0.0 || rx0x1max <= 0.0)
    {
        a = 0.0;
    }
    else
    {
        a = rx0x1max / sqrt(rx0rx1max);
    }
    *ma_a = 0.75 * *ma_a + 0.25 * a;
    if (*ma_a < ATHLD1 && a < ATHLD2) a = 0.0;
    Float[2] b;
    b[1] = SCLTPF * a;

    // normalization: keep the frame energy
    Float rxf = 0.0;
    for (int n = 0; n < FRSZ; n++)
    {
        e[n] = s[XQOFF + n] + b[1] * s[XQOFF + n - ppnew];
        rxf += e[n] * e[n];
    }
    // rx0 == 0 implies rxf == 0; the check guards the division
    Float gain = 1.0;
    if (rx0 != 0.0 && rxf != 0.0) gain = sqrt(rx0 / rxf);

    // interpolate from the previous frame's postfilter to this one
    b[0] = gain;
    b[1] = gain * b[1];
    for (int n = 0; n < NINT; n++)
    {
        Float w1 = (Float)(n + 1) / (Float)(NINT + 1);
        Float w2 = 1.0 - w1;
        Float bi0 = w1 * b[0] + w2 * b_prv[0];
        Float bi1c = w1 * b[1];
        Float bi1p = w2 * b_prv[1];
        e[n] = bi1c * s[XQOFF + n - ppnew] + bi1p * s[XQOFF + n - *pp_prv] + bi0 * s[XQOFF + n];
    }
    for (int n = NINT; n < FRSZ; n++) e[n] = gain * e[n];

    b_prv[0] = b[0];
    b_prv[1] = b[1];
    *pp_prv = ppnew;
}
