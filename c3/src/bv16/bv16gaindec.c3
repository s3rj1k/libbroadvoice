// Ported from src/floating/bv16/bv16gaindec.c
module broadvoice::bv16;
/*
 * broadvoice - a library for the BroadVoice 16 and 32 codecs
 *
 * bv16gaindec.c - Gain decoding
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
 * $Id: bv16gaindec.c,v 1.1.1.1 2009/11/19 12:10:48 steveu Exp $
 */

<*
 Index into the gain change limit table LGCLIMIT, from the level and the
 log-gains of the last two frames.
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
    int n = (int)((prevlg[0] - prevlg[1] - LGCLB) * 0.5);  // row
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
 Decode the gain of a frame. Returns the linear gain.

 @param [out] lgq : "the decoded log-gain"
 @param gidx : "the gain codebook index"
 @param [inout] lgpm : "log-gain predictor memory"
 @param [inout] prevlg : "log-gains of the last two frames"
 @param level : "estimated input level"
 @param [inout] nggalgc : "good frames since the gain change limit was hit"
 @param [out] lg_el : "log-gain for level estimation"
 @require lgpm.len == LGPORDER && prevlg.len == 2
*>
fn Float gaindec(Float* lgq, int gidx, Float[] lgpm, Float[] prevlg, Float level, short* nggalgc,
                 Float* lg_el) @private
{
    // estimated log-gain
    Float elg = 0.0;
    foreach (i, p : LGP) elg += p * lgpm[i];
    elg += LGMEAN;

    Float q = LGPECB[gidx] + elg;
    // Don't threshold when the encoder's quantizer took the gain below it
    if (gidx < LGPECBSZ - 1)
    {
        Float lgq_nh = LGPECB_NH[gidx] + elg;       // next higher gain
        if (q < 0.0 && fabs(lgq_nh) < fabs(q)) q = 0.0;
    }

    int i = lgclimit_index(prevlg, level);

    // update the predictor memory; limit the log-gain change
    for (int k = LGPORDER - 1; k > 0; k--) lgpm[k] = lgpm[k - 1];
    Float lgc = q - prevlg[0];
    if (lgc > LGCLIMIT[i] && gidx > 0)
    {
        q = prevlg[0];                  // keep the log-gain of the previous frame
        lgpm[0] = q - elg;
        *nggalgc = 0;
        *lg_el = LGCLIMIT[i] + prevlg[0];
    }
    else
    {
        lgpm[0] = LGPECB[gidx];
        *nggalgc = *nggalgc + 1;
        if (*nggalgc > NFDM) *nggalgc = NFDM + 1;
        *lg_el = q;
    }
    prevlg[1] = prevlg[0];
    prevlg[0] = q;
    *lgq = q;

    // to the linear domain
    return pow(2.0, 0.5 * q);
}

<*
 Update the log-gain predictor memory for a lost frame. Returns lgq_last.
 @require lgpm.len == LGPORDER
*>
fn Float gaindec_fe(Float lgq_last, Float[] lgpm) @private
{
    Float elg = 0.0;
    foreach (i, p : LGP) elg += p * lgpm[i];
    for (int i = LGPORDER - 1; i > 0; i--) lgpm[i] = lgpm[i - 1];
    lgpm[0] = lgq_last - LGMEAN - elg;
    return lgq_last;
}

<*
 Update the gain quantizer memories during packet loss concealment, from the
 energy e of the concealed excitation.
 @require lgeqm.len >= GPO && lgqm.len == 2
*>
fn void gainplc(Float e, Float[] lgeqm, Float[] lgqm) @private
{
    Float pe = INVFRSZ * e;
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
