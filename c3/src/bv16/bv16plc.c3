// Ported from src/floating/bv16/bv16plc.c
module broadvoice::bv16;
/*
 * broadvoice - a library for the BroadVoice 16 and 32 codecs
 *
 * bv16plc.c - Packet loss concealment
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
 * $Id: bv16plc.c,v 1.1.1.1 2009/11/19 12:10:48 steveu Exp $
 */

<*
 Conceal a lost frame: synthesize one frame from noise shaped by the last
 good frame's pitch and LPC filters, fading out over long losses. Returns
 the number of samples written, FRSZ.

 @param [out] amp : "the concealment samples"
 @require amp.len >= FRSZ
*>
fn usz Decoder.fillin(&self, short[] amp)
{
    Float[FRSZ] r @noinit;              /* random excitation */
    Float[LXQ] xq @noinit;
    Float[FRSZ] s @noinit;              /* enhanced short-term excitation */
    Float[LTMOFF + FRSZ] d @noinit;     /* long-term synthesis filter memory */

    d[:LTMOFF] = self.ltsym[..];
    xq[:XQOFF] = self.xq[..];

    // count consecutive lost frames
    if (self.cfecount < HOLDPLCG + ATTNPLCG - 1) self.cfecount++;
    self.ngfae = 0;

    // unscaled excitation
    Float e = 0.0;
    for (int n = 0; n < FRSZ; n++)
    {
        self.idum = 1664525 * self.idum + 1013904223;
        r[n] = (Float)(self.idum >> 16) - 32767.0;
        e += r[n] * r[n];
    }

    // scaling
    Float scplcg = SCPLCG_A + SCPLCG_B * self.per;
    if (scplcg > SCPLCGMAX)
    {
        scplcg = SCPLCGMAX;
    }
    else if (scplcg < SCPLCGMIN)
    {
        scplcg = SCPLCGMIN;
    }
    Float gain = scplcg * sqrt(self.e / e);

    // long-term synthesis filter
    int pp = self.pp_last;
    for (int n = 0; n < FRSZ; n++)
    {
        d[LTMOFF + n] = gain * r[n];
        d[LTMOFF + n] += self.bq_last[0] * d[LTMOFF + n - pp + 1];
        d[LTMOFF + n] += self.bq_last[1] * d[LTMOFF + n - pp];
        d[LTMOFF + n] += self.bq_last[2] * d[LTMOFF + n - pp - 1];
    }

    // short-term synthesis filter
    apfilter(&self.atplc, d[LTMOFF:FRSZ], xq[XQOFF:FRSZ], &self.stsym, true);

    self.ltsym[..] = d[FRSZ:LTMOFF];

    // keep the predictive quantizers and the level estimate in step
    lspplc(&self.lsplast, &self.lsppm);
    gainplc(self.e, &self.lgpm, &self.prevlg);
    estlevel(self.prevlg[0], &self.level, &self.lmax, &self.lmin, &self.lmean, &self.x1,
             self.ngfae, self.nggalgc, &self.estl_alpha_min);

    // fade out during long losses
    if (self.cfecount >= HOLDPLCG)
    {
        gain = 1.0 - ATTNFACPLCG * (Float)(self.cfecount - (HOLDPLCG - 1));
        self.bq_last[0] = gain * self.bq_last[0];
        self.bq_last[1] = gain * self.bq_last[1];
        self.bq_last[2] = gain * self.bq_last[2];
        self.e = (gain * gain) * self.e;
    }

    // adaptive postfiltering
    postfilter(&xq, self.pp_last, &self.ma_a, &self.b_prv, &self.pp_prv, &s);
    f2s(amp[:FRSZ], &s);
    self.xq[..] = xq[FRSZ:XQOFF];
    return FRSZ;
}
