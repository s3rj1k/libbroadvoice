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

/*! \file */

fn int bv32_fillin(Bv32DecodeState* ds,
                   short* amp,
                   int len) @export("bv32_fillin")
{
    int n;
    int i_sf;
    Float[SFRSZ] r;        /* random excitation */
    Float e_;
    Float gain;
    Float tmp;
    Float[SFRSZ] xq;
    Float[LTMOFF + FRSZ] d;	/* long-term synthesis filter memory */

    (void) len;   /* always produces exactly one frame */

    /************************************************************/
    /*                 Copy decoder state memory                */
    /************************************************************/
    fcopy(&d[0], &ds.ltsym[0], LTMOFF); /* excitation */

    /************************************************************/
    /*        Update counter of consecutive list frames         */
    /************************************************************/
    if (ds.cfecount < HOLDPLCG + ATTNPLCG - 1)
    {
        ds.cfecount++;
    }

    /* loop over subframes */
    for (i_sf = 0;  i_sf < FECNSF;  i_sf++)
    {
        /* Generate Unscaled Excitation */
        e_ = 0.0;
        for (n = 0;  n < SFRSZ;  n++)
        {
            ds.idum = (uint) (1664525L*ds.idum + 1013904223L);
            r[n] = (Float)(ds.idum >> 16) - 32767.0;
            e_ += r[n] * r[n];
        }

        /* Calculate Scaling */
        ds.scplcg = SCPLCG_A + SCPLCG_B * ds.per;
        if (ds.scplcg > SCPLCGMAX)
        {
            ds.scplcg = SCPLCGMAX;
        }
        else if (ds.scplcg < SCPLCGMIN)
{
    ds.scplcg = SCPLCGMIN;
}
        gain = ds.scplcg * sqrt(ds.e_/e_);

        /* Long-term synthesis filter */
        for (n = 0;  n < SFRSZ;  n++)
        {
            d[LTMOFF+i_sf*SFRSZ+n] = gain * r[n];
            d[LTMOFF+i_sf*SFRSZ+n] += ds.bq_last[0] * d[LTMOFF+i_sf*SFRSZ+n-ds.pp_last+1];
            d[LTMOFF+i_sf*SFRSZ+n] += ds.bq_last[1] * d[LTMOFF+i_sf*SFRSZ+n-ds.pp_last];
            d[LTMOFF+i_sf*SFRSZ+n] += ds.bq_last[2] * d[LTMOFF+i_sf*SFRSZ+n-ds.pp_last-1];
        }

        /************************************************************/
        /*                Short-term synthesis filter               */
        /************************************************************/
        apfilter(&ds.atplc[0], LPCO, &d[0]+i_sf*SFRSZ+LTMOFF, &xq[0], SFRSZ, &ds.stsym[0], 1);

        /**********************************************************/
        /*                    De-emphasis filter                  */
        /**********************************************************/
        for (n = 0;  n < SFRSZ;  n++)
        {
            tmp = xq[n] + PEAPFC*ds.dezfm[0] - PEAZFC*ds.depfm[0];
            ds.dezfm[0] = xq[n];
            ds.depfm[0] = tmp;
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
            amp[i_sf*SFRSZ + n] = (short) tmp;
        }

        /************************************************************/
        /*        Update memory of predictive gain quantizer        */
        /************************************************************/
        bv32_gainplc(ds.e_, &ds.lgpm[0], &ds.prevlg[0]);

        /* Estimate the signal level */
        bv32_estlevel(ds.prevlg[0], &ds.level, &ds.lmax, &ds.lmin, &ds.lmean, &ds.x1);
    }

    /************************************************************/
    /*                 Save decoder state memory                */
    /************************************************************/
    fcopy(&ds.ltsym[0], &d[0] + FRSZ, LTMOFF);

    /************************************************************/
    /*        Update memory of predictive LSP quantizer         */
    /************************************************************/
    bv32_lspplc(&ds.lsplast[0],&ds.lsppm[0]);

    /************************************************************/
    /*          Attenuation during long packet losses           */
    /************************************************************/
    if (ds.cfecount >= HOLDPLCG)
    {
        gain = 1.0 - ATTNFACPLCG*(Float) (ds.cfecount - (HOLDPLCG - 1));
        ds.bq_last[0] = gain*ds.bq_last[0];
        ds.bq_last[1] = gain*ds.bq_last[1];
        ds.bq_last[2] = gain*ds.bq_last[2];
        ds.e_ = gain*gain*ds.e_;
    }
    return FRSZ;
}
