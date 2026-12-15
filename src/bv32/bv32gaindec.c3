// Ported from src/floating/bv32/bv32gaindec.c
module broadvoice::bv32;
/*
 * broadvoice - a library for the BroadVoice 16 and 32 codecs
 *
 * lspquan.c - Quantize LSPs.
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
 * $Id: bv32gaindec.c,v 1.1.1.1 2009/11/19 12:10:48 steveu Exp $
 */

<*
 Index into the gain change limit table LGCLIMIT, from the level and the
 log-gains of the last two subframes.
*>
fn int lgclimit_index(Float[] prevlg, Float level) @private
{
    int i = (int)((prevlg[0] - level - LGLB) * 0.5);       // column
    if (i >= NGB)
    {
        i = NGB - 1;
    }
    else if (i < 0)
    {
        i = 0;
    }
    int n = (int)((prevlg[0] - prevlg[1] - GCLB) * 0.5);   // row
    if (n >= NGCB)
    {
        n = NGCB - 1;
    }
    else if (n < 0)
    {
        n = 0;
    }
    return i * NGCB + n;
}

<*
 Decode the gain of a subframe. Returns the linear gain.

 @param [out] lgq : "the decoded log-gain"
 @param gidx : "the gain codebook index"
 @param [inout] lgpm : "log-gain predictor memory"
 @param [inout] prevlg : "log-gains of the last two subframes"
 @param level : "estimated input level"
 @param [inout] nclglim : "consecutive subframes with the gain change limited"
 @param lctimer : "while non-zero, the gain change is not limited"
 @require lgpm.len == LGPORDER && prevlg.len == 2
*>
fn Float gaindec(Float* lgq, int gidx, Float[] lgpm, Float[] prevlg, Float level, short* nclglim,
                 int lctimer) @private
{
    // estimated log-gain
    Float elg = LGMEAN;
    foreach (i, p : LGP) elg += p * lgpm[i];

    Float q = LGPECB[gidx] + elg;
    // Don't threshold when the encoder's quantizer took the gain below MINE
    if (gidx < LGPECBSZ - 1)
    {
        Float lgq_nh = LGPECB_NH[gidx] + elg;       // next higher gain
        if (q < MINE && fabs(lgq_nh - MINE) < fabs(q - MINE)) q = MINE;
    }

    int i = lgclimit_index(prevlg, level);

    // update the predictor memory; limit the log-gain change
    for (int k = LGPORDER - 1; k > 0; k--) lgpm[k] = lgpm[k - 1];
    Float lgc = q - prevlg[0];
    if (lgc > LGCLIMIT[i] && gidx > 0 && lctimer == 0)
    {
        q = prevlg[0];                  // keep the previous log-gain
        lgpm[0] = q - elg;
        *nclglim = *nclglim + 1;
        if (*nclglim > NCLGLIM_TRAPPED) *nclglim = NCLGLIM_TRAPPED;
    }
    else
    {
        lgpm[0] = LGPECB[gidx];
        *nclglim = 0;
    }
    prevlg[1] = prevlg[0];
    prevlg[0] = q;
    *lgq = q;

    // to the linear domain
    return pow(2.0, 0.5 * q);
}

<*
 Update the gain quantizer memories during packet loss concealment, from the
 energy e of a concealed subframe's excitation.
 @require lgeqm.len >= GPO && lgqm.len == 2
*>
fn void gainplc(Float e, Float[] lgeqm, Float[] lgqm) @private
{
    Float pe = INVSFRSZ * e;
    Float lg = MINLG;
    if (pe - TMINLG > 0.0) lg = log(pe) / log(2.0);
    Float mrlg = lg - LGMEAN;

    Float elg = 0.0;
    for (int k = 0; k < GPO; k++) elg += LGP[k] * lgeqm[k];
    Float lge = mrlg - elg;             // predicted log-gain error

    for (int k = GPO - 1; k > 0; k--) lgeqm[k] = lgeqm[k - 1];
    lgeqm[0] = lge;
    lgqm[1] = lgqm[0];
    lgqm[0] = lg;
}
