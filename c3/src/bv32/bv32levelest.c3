// Ported from src/floating/bv32/bv32levelest.c
module broadvoice::bv32;
/*
 * broadvoice - a library for the BroadVoice 16 and 32 codecs
 *
 * levelest.c - 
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
 * $Id: bv32levelest.c,v 1.1.1.1 2009/11/19 12:10:48 steveu Exp $
 */

<*
 Track the maximum, minimum and mean log-gain and estimate the input level
 from the log-gains above a threshold. Returns that threshold.
*>
fn Float estlevel(Float lg, Float* level, Float* lmax, Float* lmin, Float* lmean, Float* x1) @private
{
    // new maximum / minimum, or attenuate toward lmean
    if (lg > *lmax)
    {
        *lmax = lg;
    }
    else
    {
        *lmax = *lmean + ESTL_ALPHA * (*lmax - *lmean);
    }
    if (lg < *lmin)
    {
        *lmin = lg;
    }
    else
    {
        *lmin = *lmean + ESTL_ALPHA * (*lmin - *lmean);
    }
    *lmean = ESTL_BETA * *lmean + ESTL_BETA1 * (0.5 * (*lmax + *lmin));

    // running average (exponential window) of log-gains exceeding lmean
    Float lth = *lmean + ESTL_TH * (*lmax - *lmean);
    if (lg > lth)
    {
        *x1 = ESTL_A * *x1 + ESTL_A1 * lg;
        *level = ESTL_A * *level + ESTL_A1 * *x1;
    }
    return lth;
}
