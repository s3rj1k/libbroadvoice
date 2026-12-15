// Ported from src/floating/bv32/bv32plc.c
module broadvoice::bv32;
/*
 * broadvoice - a library for the BroadVoice 16 and 32 codecs
 *
 * plc.c - Packet loss concealment.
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
 * $Id: bv32plc.c,v 1.1.1.1 2009/11/19 12:10:48 steveu Exp $
 */

<*
 Conceal a lost frame: synthesize each subframe from noise shaped by the
 last good frame's pitch and LPC filters, fading out over long losses.
 Returns the number of samples written, FRSZ.

 @param [out] amp : "the concealment samples"
 @require amp.len >= FRSZ
*>
fn usz Decoder.fillin(&self, short[] amp)
{
    Float[SFRSZ] r @noinit;             /* random excitation */
    Float[SFRSZ] xq @noinit;
    Float[LTMOFF + FRSZ] d @noinit;     /* long-term synthesis filter memory */

    d[:LTMOFF] = self.ltsym[..];

    // count consecutive lost frames
    if (self.cfecount < HOLDPLCG + ATTNPLCG - 1) self.cfecount++;

    int pp = self.pp_last;
    for (int i_sf = 0; i_sf < FECNSF; i_sf++)
    {
        // unscaled excitation
        Float e = 0.0;
        for (int n = 0; n < SFRSZ; n++)
        {
            self.idum = 1664525 * self.idum + 1013904223;
            r[n] = (Float)(self.idum >> 16) - 32767.0;
            e += r[n] * r[n];
        }

        // scaling
        self.scplcg = SCPLCG_A + SCPLCG_B * self.per;
        if (self.scplcg > SCPLCGMAX)
        {
            self.scplcg = SCPLCGMAX;
        }
        else if (self.scplcg < SCPLCGMIN)
        {
            self.scplcg = SCPLCGMIN;
        }
        Float gain = self.scplcg * sqrt(self.e / e);

        // long-term synthesis filter
        int o = LTMOFF + i_sf * SFRSZ;
        for (int n = 0; n < SFRSZ; n++)
        {
            d[o + n] = gain * r[n];
            d[o + n] += self.bq_last[0] * d[o + n - pp + 1];
            d[o + n] += self.bq_last[1] * d[o + n - pp];
            d[o + n] += self.bq_last[2] * d[o + n - pp - 1];
        }

        // short-term synthesis filter
        apfilter(&self.atplc, d[o:SFRSZ], &xq, &self.stsym, true);

        // de-emphasis, rounding and saturation to 16 bits
        for (int n = 0; n < SFRSZ; n++)
        {
            Float tmp = xq[n] + PEAPFC * self.dezfm[0] - PEAZFC * self.depfm[0];
            self.dezfm[0] = xq[n];
            self.depfm[0] = tmp;
            if (tmp >= 0)
            {
                tmp += 0.5;
            }
            else
            {
                tmp -= 0.5;
            }
            if (tmp > 32767.0)
            {
                tmp = 32767.0;
            }
            else if (tmp < -32768.0)
            {
                tmp = -32768.0;
            }
            amp[i_sf * SFRSZ + n] = (short)tmp;
        }

        // keep the gain quantizer and the level estimate in step
        gainplc(self.e, &self.lgpm, &self.prevlg);
        estlevel(self.prevlg[0], &self.level, &self.lmax, &self.lmin, &self.lmean, &self.x1);
    }

    self.ltsym[..] = d[FRSZ:LTMOFF];
    lspplc(&self.lsplast, &self.lsppm);

    // fade out during long losses
    if (self.cfecount >= HOLDPLCG)
    {
        Float gain = 1.0 - ATTNFACPLCG * (Float)(self.cfecount - (HOLDPLCG - 1));
        self.bq_last[0] = gain * self.bq_last[0];
        self.bq_last[1] = gain * self.bq_last[1];
        self.bq_last[2] = gain * self.bq_last[2];
        self.e = gain * gain * self.e;
    }
    return FRSZ;
}
