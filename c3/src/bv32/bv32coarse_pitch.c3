// Ported from src/floating/bv32/bv32coarse_pitch.c
module broadvoice::bv32;
/*
 * broadvoice - a library for the BroadVoice 16 and 32 codecs
 *
 * bv32_coarptch.c -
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
 * $Id: bv32coarse_pitch.c,v 1.1.1.1 2009/11/19 12:10:48 steveu Exp $
 */

<*
 Coarse pitch period estimate in the decimated domain: low-pass filter and
 decimate the weighted speech, find the peaks of the normalized correlation,
 interpolate them, and pick the pitch, favouring lags that have peaks at
 their multiples and lags near the previous pitch. Returns the coarse pitch
 period in units of 1/CPP_SCALE decimated samples.

 @param [in] xw : "the weighted speech frame"
 @param [inout] xwdm : "memory of the decimated weighted speech"
 @param [inout] dfm : "decimation low-pass filter memory"
 @param cpplast : "the previous frame's coarse pitch"
 @require xw.len == FRSZ && xwdm.len == XDOFF && dfm.len == DFO
*>
fn int coarsepitch(Float[] xw, Float[] xwdm, Float[] dfm, int cpplast) @private
{
    Float[LXD] xwd @noinit;
    // cor, cor2 and energy are indexed by lag + 1: the first lag, M1 - 1, is -1
    Float[MAXPPD1 + 1] cor;
    Float[MAXPPD1 + 1] cor2;
    Float[MAXPPD1 + 1] energy;
    Float[MAX_NPEAKS] cor2i @noinit;
    Float[MAX_NPEAKS] energyi @noinit;
    Float[DFO + FRSZ] tmp @noinit;
    int[HMAXPPD] idx @noinit;
    int[MAX_NPEAKS] plag @noinit;

    // low-pass filter xw to 800 Hz and decimate into xwd, after the memory
    xwd[:XDOFF] = xwdm[..];
    tmp[:DFO] = dfm[..];
    for (int i = 0; i < FRSZD; i++)
    {
        // all-pole section, at the full rate
        for (int k = 0; k < DECF; k++)
        {
            int q = i * DECF + k;
            Float t = xw[q];
            for (int j = 0; j < DFO; j++) t -= ADF[j + 1] * tmp[DFO + q - 1 - j];
            tmp[DFO + q] = t;
        }
        // all-zero section, at the decimated rate
        int p = DFO + (i + 1) * DECF - 1;
        Float t = BDF[0] * tmp[p];
        for (int j = 0; j < DFO; j++) t += BDF[j + 1] * tmp[p - 1 - j];
        xwd[XDOFF + i] = t;
    }
    dfm[..] = tmp[FRSZ:DFO];
    xwdm[..] = xwd[FRSZD:XDOFF];

    // correlation and energy of the prediction basis vector at each lag
    Float s = 0.0;
    Float t = 0.0;
    for (int i = 0; i < LXD - MAXPPD1; i++)
    {
        Float xl = xwd[MAXPPD1 - M1 + i];
        s += xl * xl;
        t += xwd[MAXPPD1 + i] * xl;
    }
    if (s < 1.e-10)
    {
        s = 0.0;
        t = 0.0;
    }
    energy[M1] = s;
    cor[M1] = t;
    cor2[M1] = t > 0.0 ? t * t : -t * t;
    for (int i = M1; i < M2; i++)
    {
        t = 0.0;
        for (int j = 0; j < LXD - MAXPPD1; j++) t += xwd[MAXPPD1 + j] * xwd[MAXPPD1 - i - 1 + j];
        // slide the energy window back by one sample
        int back = i - M1;
        Float out = xwd[LXD - M1 - 1 - back];
        Float in = xwd[MAXPPD1 - M1 - 1 - back];
        s = s - out * out + in * in;
        if (s < 1.e-10)
        {
            s = 0.0;
            t = 0.0;
        }
        cor[i + 1] = t;
        cor2[i + 1] = t > 0.0 ? t * t : -t * t;
        energy[i + 1] = s;
    }

    // positive peaks of cor * cor / energy
    int npeaks = 0;
    for (int n = MINPPD - 1; n < MAXPPD && npeaks < MAX_NPEAKS; n++)
    {
        if (cor2[n + 1] * energy[n] > cor2[n] * energy[n + 1]
            && cor2[n + 1] * energy[n + 2] > cor2[n + 2] * energy[n + 1]
            && cor2[n + 1] > 0)
        {
            idx[npeaks] = n;
            npeaks++;
        }
    }
    if (npeaks == 0) return MINPPD * CPP_SCALE;         // no positive peak
    if (npeaks == 1) return (idx[0] + 1) * CPP_SCALE;   // a single peak

    // two or more peaks: interpolate each and find the global maximum
    Float cor2max = -1e30;
    Float energymax = 1.0;
    int imax = 0;
    for (int i = 0; i < npeaks; i++)
    {
        // y(x) = a x^2 + b x + c through cor[n - 1 .. n + 1]
        int n = idx[i] + 1;             // storage index of the peak
        Float a = 0.5 * (cor[n + 1] + cor[n - 1]) - cor[n];
        Float b = 0.5 * (cor[n + 1] - cor[n - 1]);
        Float c = cor[n];

        int im = 0;
        Float cor2m = cor2[n];
        Float energym = energy[n];
        Float eni = energy[n];
        if (cor2[n + 1] * energy[n - 1] > cor2[n - 1] * energy[n + 1])
        {
            // the interpolated peak is on the right
            Float deltae = (energy[n + 1] - eni) * (Float)INVDECF;
            for (int k = 0; k < HDECF; k++)
            {
                Float ci = a * X2[k] + b * X[k] + c;    // quadratically interpolated cor
                eni += deltae;                          // linearly interpolated energy
                if (ci * ci * energym > cor2m * eni)
                {
                    im = k + 1;
                    cor2m = ci * ci;
                    energym = eni;
                }
            }
        }
        else
        {
            // the interpolated peak is on the left
            Float deltae = (energy[n - 1] - eni) * (Float)INVDECF;
            for (int k = 0; k < HDECF; k++)
            {
                Float ci = a * X2[k] - b * X[k] + c;
                eni += deltae;
                if (ci * ci * energym > cor2m * eni)
                {
                    im = -k - 1;
                    cor2m = ci * ci;
                    energym = eni;
                }
            }
        }
        plag[i] = (idx[i] + 1) * CPP_SCALE + im;
        cor2i[i] = cor2m;
        energyi[i] = energym;
        if (cor2m * energymax > cor2max * energym)
        {
            imax = i;
            cor2max = cor2m;
            energymax = energym;
        }
    }
    int cpp = plag[imax];               // first candidate
    int mplth = plag[npeaks - 1];       // lag of the last peak

    // the largest peak, if any, around the last pitch
    int maxdev = (int)(DEVTH * cpplast);
    int im = -1;
    Float cor2m = -1e30;
    Float energym = 1.0;
    for (int i = 0; i < npeaks; i++)
    {
        if (abs(plag[i] - cpplast) <= maxdev && cor2i[i] * energym > cor2m * energyi[i])
        {
            im = i;
            cor2m = cor2i[i];
            energym = energyi[i];
        }
    }

    // Prefer a lag in the first half of the range if there are large enough
    // peaks at every multiple of it
    int i = 0;
    while (plag[i] < 0.5 * mplth)
    {
        // a lower threshold around the last pitch
        Float threshold = i != im ? TH1 : TH2;
        if (cor2i[i] * energymax > threshold * cor2max * energyi[i])
        {
            bool qualified = true;
            int j = i + 1;
            int k = 0;
            Float s2 = (Float)(2.0f * (float)plag[i]);
            while (s2 <= mplth)
            {
                // is there a large enough peak within this multiple's range?
                bool found = false;
                Float lo = MPR1 * s2;
                Float hi = MPR2 * s2;
                while (j < npeaks)
                {
                    if (plag[j] > hi) break;
                    if (plag[j] > lo)
                    {
                        Float c = k < 4 ? MPTH[k] : MPTH4;
                        if (cor2i[j] * energymax > c * cor2max * energyi[j])
                        {
                            found = true;
                            break;
                        }
                    }
                    j++;
                }
                if (!found)
                {
                    qualified = false;
                    break;
                }
                k++;
                s2 += plag[i];
            }
            if (qualified) return plag[i];
        }
        i++;
        // defensive bound check: lags are positive, so the loop condition
        // fails at the last peak and i never reaches npeaks
        if (i == npeaks) break;
    }

    // otherwise, a large enough peak around the last pitch
    if (im != -1)
    {
        if (im == imax) return cpp;     // also the global maximum
        if (im < imax)
        {
            if (cor2m * energymax > LPTH2 * cor2max * energym)
            {
                if (plag[im] > HMAXPPD * CPP_SCALE) return plag[im];
                // is it a sub-multiple of the global maximum's lag?
                for (int k = 2; k <= 5; k++)
                {
                    Float sub = (Float)((float)plag[imax] / (float)k);
                    if (plag[im] > SMDTH1 * sub && plag[im] < SMDTH2 * sub) return plag[im];
                }
            }
        }
        else if (cor2m * energymax > LPTH1 * cor2max * energym)
        {
            return plag[im];
        }
    }

    // otherwise, the lag of the global maximum
    return cpp;
}
