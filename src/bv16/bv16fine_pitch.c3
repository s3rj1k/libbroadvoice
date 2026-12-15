// Ported from src/floating/bv16/bv16fine_pitch.c
module broadvoice::bv16;
/*
 * broadvoice - a library for the BroadVoice 16 and 32 codecs
 *
 * bv16fine_pitch.c - Fine pitch search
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
 * $Id: bv16fine_pitch.c,v 1.1.1.1 2009/11/19 12:10:48 steveu Exp $
 */

const int FS @local = XOFF + 1;         /* frame starting index */
const int FE @local = XOFF + FRSZ;      /* frame ending index */
const int DEV @local = DECF - 1;

<*
 Refine the coarse pitch period cpp to full resolution by maximizing the
 normalized correlation within +-DEV. Returns the refined pitch period; ppt
 gets the optimal single-tap predictor coefficient.

 @param [in] x : "the signal: XOFF samples of history, then the frame"
 @param [out] ppt : "single-tap predictor coefficient"
 @require x.len >= XOFF + FRSZ
*>
fn int refinepitch(Float[] x, int cpp, Float* ppt) @private
{
    if (cpp >= MAXPP) cpp = MAXPP - 1;
    if (cpp < MINPP) cpp = MINPP;
    int lb = cpp - DEV;                 // search range
    if (lb < MINPP) lb = MINPP;
    int ub = cpp + DEV;
    if (ub >= MAXPP) ub = MAXPP - 1;    // never select MAXPP

    // lag lb
    Float cor = 0.0;
    Float energy = 0.0;
    for (int j = 0; j < FE - FS + 1; j++)
    {
        Float xl = x[FS - 1 - lb + j];
        energy += xl * xl;
        cor += x[FS - 1 + j] * xl;
    }
    int pp = lb;
    Float cormax = cor;
    Float cor2max = cor * cor;
    Float energymax = energy;

    // longer lags; the energy window slides back one sample per lag
    for (int i = lb + 1; i <= ub; i++)
    {
        cor = 0.0;
        for (int j = 0; j < FE - FS + 1; j++) cor += x[FS - 1 + j] * x[FS - i - 1 + j];
        Float cor2 = cor * cor;
        int back = i - (lb + 1);
        Float in = x[FS - lb - 2 - back];
        Float out = x[FE - lb - 1 - back];
        energy += in * in - out * out;
        if (cor2 * energymax > cor2max * energy)
        {
            pp = i;
            cormax = cor;
            cor2max = cor2;
            energymax = energy;
        }
    }
    *ppt = (energymax != 0) ? cormax / energymax : 0.0;
    return pp;
}
