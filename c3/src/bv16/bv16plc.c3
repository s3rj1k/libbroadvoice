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

/*! \file */

fn int bv16_fillin(Bv16DecodeState* ds,
                   short* amp,
                   int len) @export("bv16_fillin")
{
    int n;
    Float[FRSZ] r;        /* random excitation */
    Float e_;
    Float gain;
    Float scplcg;
    Float[LXQ] xq;
    Float[FRSZ] s;        /* enhanced short-term excitation */
    Float[LTMOFF + FRSZ] d;	/* long-term synthesis filter memory */
    Float* sq;

    (void) len;   /* always produces exactly one frame */

    /************************************************************/
    /*                 Copy decoder state memory                */
    /************************************************************/
    fcopy(&d[0], &ds.ltsym[0], LTMOFF); /* excitation */
    fcopy(&xq[0], &ds.xq[0], XQOFF);

    sq = &xq[0] + XQOFF;
    /************************************************************/
    /*        Update counter of consecutive list frames         */
    /************************************************************/
    if (ds.cfecount < HOLDPLCG + ATTNPLCG - 1)
    {
        ds.cfecount++;
    }
    ds.ngfae = 0;

    /************************************************************/
    /*                Generate Unscaled Excitation              */
    /************************************************************/
    e_ = 0.0;
    for (n = 0;  n < FRSZ;  n++)
    {
        ds.idum = (uint) (1664525L*ds.idum + 1013904223L);
        r[n] = (Float)(ds.idum >> 16) - 32767.0;
        e_ += r[n]*r[n];
    }

    /************************************************************/
    /*                      Calculate Scaling                   */
    /************************************************************/
    scplcg = SCPLCG_A + SCPLCG_B*ds.per;
    if (scplcg > SCPLCGMAX)
    {
        scplcg = SCPLCGMAX;
    }
    else if (scplcg < SCPLCGMIN)
{
    scplcg = SCPLCGMIN;
}
    gain = scplcg * sqrt(ds.e_/e_);

    /************************************************************/
    /*                  Long-term synthesis filter              */
    /************************************************************/
    for (n = 0;  n < FRSZ;  n++)
    {
        d[LTMOFF+n] = gain*r[n];
        d[LTMOFF+n] += ds.bq_last[0]*d[LTMOFF + n-ds.pp_last + 1];
        d[LTMOFF+n] += ds.bq_last[1]*d[LTMOFF + n-ds.pp_last];
        d[LTMOFF+n] += ds.bq_last[2]*d[LTMOFF + n-ds.pp_last - 1];
    }

    /************************************************************/
    /*                Short-term synthesis filter               */
    /************************************************************/
    apfilter(&ds.atplc[0], LPCO, &d[0]+LTMOFF, sq, FRSZ, &ds.stsym[0], 1);

    /************************************************************/
    /*                 Save decoder state memory                */
    /************************************************************/
    fcopy(&ds.ltsym[0], &d[0]+FRSZ, LTMOFF); /* excitation */

    /************************************************************/
    /*        Update memory of predictive LSP quantizer         */
    /************************************************************/
    lspplc(&ds.lsplast[0], &ds.lsppm[0]);

    /************************************************************/
    /*        Update memory of predictive gain quantizer        */
    /************************************************************/
    gainplc(ds.e_, &ds.lgpm[0], &ds.prevlg[0]);

    /************************************************************/
    /*                  Signal level estimation                 */
    /************************************************************/
    estlevel(ds.prevlg[0], &ds.level, &ds.lmax, &ds.lmin, &ds.lmean,
             &ds.x1, ds.ngfae, ds.nggalgc, &ds.estl_alpha_min);

    /************************************************************/
    /*          Attenuation during long packet losses           */
    /************************************************************/
    if (ds.cfecount >= HOLDPLCG)
    {
        gain = 1.0 - ATTNFACPLCG*(Float)(ds.cfecount - (HOLDPLCG - 1));
        ds.bq_last[0] = gain*ds.bq_last[0];
        ds.bq_last[1] = gain*ds.bq_last[1];
        ds.bq_last[2] = gain*ds.bq_last[2];
        ds.e_ = (gain*gain)*ds.e_;
    }

    /************************************************************/
    /*                   Adaptive Postfiltering                 */
    /************************************************************/
    postfilter(&xq[0], ds.pp_last, &(ds.ma_a), &ds.b_prv[0], &(ds.pp_prv), &s[0]);
    f2s(amp, &s[0], FRSZ);
    fcopy(&ds.xq[0], &xq[0] + FRSZ, XQOFF);

    return FRSZ;
}
