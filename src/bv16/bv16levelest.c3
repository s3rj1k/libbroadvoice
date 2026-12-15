// Ported from src/floating/bv16/bv16levelest.c
module broadvoice::bv16;
/*
 * broadvoice - a library for the BroadVoice 16 and 32 codecs
 *
 * bv16levelest.c - Signal level estimation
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
 * $Id: bv16levelest.c,v 1.1.1.1 2009/11/19 12:10:48 steveu Exp $
 */

<*
 Track the maximum, minimum and mean log-gain and estimate the input level
 from the log-gains above a threshold. Returns that threshold.

 @param lg : "the current log-gain"
 @param ngfae : "number of good frames after an erasure"
 @param nggalgc : "number of good frames since the gain change limit hit"
*>
fn Float estlevel(Float lg, Float* level, Float* lmax, Float* lmin, Float* lmean, Float* x1,
                  int ngfae, int nggalgc, Float* estl_alpha_min) @private
{
    // Reset the forgetting factor for lmin to fast decay, so lmin does not stay
    // at a wrong low level after it may have caused a bit-error declaration
    // by making the estimated level too low. Back to regular decay after
    // NFDM frames of fast decay.
    if (nggalgc == 0)
    {
        *estl_alpha_min = ESTL_ALPHA1;
    }
    else if (nggalgc == NFDM + 1)
    {
        *estl_alpha_min = ESTL_ALPHA;
    }

    // new maximum, or attenuate toward lmean
    if (lg > *lmax)
    {
        *lmax = lg;
    }
    else
    {
        *lmax = *lmean + ESTL_ALPHA * (*lmax - *lmean);
    }

    // new minimum (then back to regular decay), or attenuate toward lmean
    if (lg < *lmin && ngfae == LGPORDER + 1 && nggalgc > LGPORDER)
    {
        *lmin = lg;
        *estl_alpha_min = ESTL_ALPHA;
    }
    else
    {
        *lmin = *lmean + *estl_alpha_min * (*lmin - *lmean);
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
