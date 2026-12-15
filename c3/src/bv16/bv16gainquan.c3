// Ported from src/floating/bv16/bv16gainquan.c
module broadvoice::bv16;
/*
 * broadvoice - a library for the BroadVoice 16 and 32 codecs
 *
 * bv16gainquan.c - Gain quantization based on inter-subframe
 *                  moving-average prediction of logarithmic gain.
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
 * $Id: bv16gainquan.c,v 1.1.1.1 2009/11/19 12:10:48 steveu Exp $
 */

<*
 Quantize the log-gain lg of a frame. Returns the gain codebook index.

 @param [out] gainq : "the quantized linear gain"
 @param lg : "the log-gain to quantize"
 @param [inout] lgpm : "log-gain predictor memory"
 @param [inout] prevlg : "log-gains of the last two frames"
 @param level : "estimated input level"
 @require lgpm.len == LGPORDER && prevlg.len == 2
*>
fn int gainquan(Float* gainq, Float lg, Float[] lgpm, Float[] prevlg, Float level) @private
{
    // estimated log-gain
    Float elg = LGMEAN;
    foreach (i, p : LGP) elg += p * lgpm[i];

    // scalar quantization of the prediction error, codebook in IDXORD order
    Float lgpe = lg - elg;
    Float dmin = 1e30;
    int gidx = 0;
    foreach (i, idx : IDXORD)
    {
        Float d = lgpe - LGPECB[idx];
        if (d < 0.0) d = -d;
        if (d < dmin)
        {
            dmin = d;
            gidx = (int)i;
        }
    }
    Float q = LGPECB[IDXORD[gidx]] + elg;

    // step down while the log-gain change exceeds the limit
    Float limit = prevlg[0] + LGCLIMIT[lgclimit_index(prevlg, level)];
    while (q > limit && gidx > 0)
    {
        gidx -= 1;
        q = LGPECB[IDXORD[gidx]] + elg;
    }
    gidx = IDXORD[gidx];                // true codebook index

    prevlg[1] = prevlg[0];
    prevlg[0] = q;
    for (int i = LGPORDER - 1; i > 0; i--) lgpm[i] = lgpm[i - 1];
    lgpm[0] = LGPECB[gidx];

    // to the linear domain
    *gainq = pow(2.0, 0.5 * q);
    return gidx;
}
