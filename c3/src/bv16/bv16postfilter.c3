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

/*! \file */

/* Standard Long-Term Postfilter */

fn void postfilter(Float* s /* input : quantized speech signal         */,
                   int pp /* input : pitch period                    */,
                   Float* ma_a,
                   Float* b_prv,
                   int* pp_prv,
                   Float* e) @export("postfilter")
{
    int n;
    Float gain;
    Float w1;
    Float w2;
    int ppt;
    int pptmin;
    int pptmax;
    int ppnew;
    Float rx0x1Sq;
    Float rx0Rx1;
    Float rx0x1Sqmax;
    Float rx0Rx1max;
    Float rx0x1max;
    Float bi0;
    Float bi1c;
    Float bi1p;
    Float rx0x1;
    Float rx0;
    Float rx1;
    Float rxf;
    Float a;
    Float[2] b;

    /********************************************************************/
    /*                 pitch search around decoded pitch                */
    /********************************************************************/
    pptmin = pp - DPPQNS;
    pptmax = pp + DPPQNS;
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
    rx0   = 0.0;
    rx1   = 0.0;
    rx0x1 = 0.0;
    for (n = 0;  n < FRSZ;  n++)
    {
        rx0 += s[XQOFF + n]*s[XQOFF + n];
        rx1 += s[XQOFF + n - pptmin]*s[XQOFF + n - pptmin];
        rx0x1 += s[XQOFF + n]*s[XQOFF + n - pptmin];
    }
    ppnew = pptmin;
    rx0Rx1max = rx0*rx1;
    rx0x1max = rx0x1;
    rx0x1Sqmax = rx0x1*rx0x1;
    for (ppt = pptmin + 1;  ppt <= pptmax;  ppt++)
    {
        rx1 -= s[XQOFF + FRSZ - ppt]*s[XQOFF + FRSZ - ppt];
        rx1 += s[XQOFF - ppt]*s[XQOFF - ppt];
        rx0Rx1 = rx0*rx1;
        rx0x1 = 0.0;
        for (n = 0;  n < FRSZ;  n++)
        {
            rx0x1 += s[XQOFF + n]*s[XQOFF + n - ppt];
        }
        rx0x1Sq = rx0x1 * rx0x1;
        if (rx0x1Sq*rx0Rx1max > rx0x1Sqmax*rx0Rx1)
        {
            ppnew = ppt;
            rx0x1Sqmax = rx0x1Sq;
            rx0x1max = rx0x1;
            rx0Rx1max = rx0Rx1;
        }
    }

    /******************************************************************/
    /*               calculate all-zero pitch postfilter              */
    /******************************************************************/
    if (rx0Rx1max == 0.0  ||  rx0x1max <= 0.0)
    {
        a = 0.0;
    }
    else
    {
        a = rx0x1max/sqrt(rx0Rx1max);
    }
    *ma_a = 0.75*(*ma_a) + 0.25*a;
    if (*ma_a < ATHLD1  &&  a < ATHLD2)
    {
        a = 0.0;
    }
    b[1] = SCLTPF*a;

    /******************************************************************/
    /*             calculate normalization energies                   */
    /******************************************************************/
    rxf = 0.0;
    for (n = 0;  n < FRSZ;  n++)
    {
        e[n] = s[XQOFF + n] + b[1]*s[XQOFF + n - ppnew];
        rxf += e[n]*e[n];
    }
    /* Rx0 == 0 implies Rxf == 0, and Rxf cannot be 0 otherwise (a non-zero
       pitch tap needs positive correlation, so e[] cannot cancel), so the
       "Rxf == 0" branch is never taken alone. Branches excluded from
       coverage; the check is kept as a division guard. */
    if (rx0 == 0.0  ||  rxf == 0.0)     /* LCOV_EXCL_BR_LINE */
    {
        gain = 1.0;
    }
    else
    {
        gain = sqrt(rx0/rxf);
    }

    /******************************************************************/
    /*    interpolate from the previous postfilter to the current     */
    /******************************************************************/
    b[0] = gain;
    b[1] = gain*b[1];
    for (n = 0;  n < NINT;  n++)
    {
        w1 = ((Float) (n + 1))/((Float) (NINT + 1));
        w2 = 1.0 - w1;

        /* interpolate between two filters */
        bi0  = w1*b[0] + w2*b_prv[0];
        bi1c = w1*b[1];
        bi1p = w2*b_prv[1];
        e[n] = bi1c*s[XQOFF + n - ppnew] + bi1p*s[XQOFF + n - (*pp_prv)] + bi0*s[XQOFF + n];

    }
    for (n = NINT;  n < FRSZ;  n++)
    {
        e[n] = gain*e[n];
    }

    /******************************************************************/
    /*                       save state memory                        */
    /******************************************************************/
    b_prv[0] = b[0];
    b_prv[1] = b[1];
    *pp_prv = ppnew;
}
