// Ported from src/floating/bv16/bv16decoder.c
module broadvoice::bv16;
/*
 * broadvoice - a library for the BroadVoice 16 and 32 codecs
 *
 * decoder.c -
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
 * $Id: bv16decoder.c,v 1.1.1.1 2009/11/19 12:10:48 steveu Exp $
 */

/*! \file */

fn Bv16DecodeState* bv16_decode_init(Bv16DecodeState* s) @export("bv16_decode_init")
{
    int i;

    if (s == null)
    {
        if ((s = (Bv16DecodeState*) malloc(Bv16DecodeState::size)) == null)
        {
            return null;
        }
    }
    for (i = 0;  i < LPCO;  i++)
    {
        s.lsplast[i] = (Float)(i + 1)/(Float)(LPCO + 1);
    }
    fzero(&s.stsym[0], LPCO);
    fzero(&s.ltsym[0], LTMOFF);
    fzero(&s.xq[0], XQOFF);
    fzero(&s.lgpm[0], LGPORDER);
    fzero(&s.lsppm[0], LPCO*LSPPORDER);
    fzero(&s.prevlg[0], 2);
    s.pp_last = 50;
    s.cfecount = 0;
    s.idum = 0;
    s.per = 0;
    s.e_ = 0.0;
    for (i = 0;  i < LPCO;  i++)
    {
        s.atplc[i + 1] = 0.0;
    }
    s.ngfae = LGPORDER + 1;
    s.lmax = -100.0;
    s.lmin = 100.0;
    s.lmean = 12.5;
    s.x1 = 17.0;
    s.level = 17.0;
    s.nggalgc = NFDM + 1;
    s.estl_alpha_min = ESTL_ALPHA;
    s.ma_a = 0.0;
    s.b_prv[0] = 1.0;
    s.b_prv[1] = 0.0;
    s.pp_prv = 100;
    return s;
}

fn int bv16_decode(Bv16DecodeState* ds,
                   short* amp,
                   char* in,
                   int len) @export("bv16_decode")
{
    Float[LXQ] xq;		/* quantized 8 kHz low-band signal */
    Float[LTMOFF + FRSZ] ltsym;
    Float[LPCO + 1] a;
    Float[LPCO] lspq;
    Float[3] bq;
    Float gainq;
    Float lgq;
    Float lg_el;
    Float[FRSZ] xpf;
    short pp;
    Float bss;
    Float e_;
    Bv16BitStream bs;
    int ii;
    int outlen;

    outlen = 0;
    for (ii = 0;  ii < len;  ii += 10)
    {
        bv16_bitunpack(&in[ii], &bs);
    
        /* Set frame erasure flags */
        if (ds.cfecount != 0)
        {
            ds.ngfae = 1;
        }
        else
        {
            ds.ngfae++;
            if (ds.ngfae > LGPORDER)
            {
                ds.ngfae = LGPORDER + 1;
            }
        }

        /* Reset frame erasure counter */
        ds.cfecount = 0;

        /* Decode pitch period */
        pp = bs.ppidx + MINPP;

        /* Decode spectral information */
        lspdec(&lspq[0], &bs.lspidx[0], &ds.lsppm[0], &ds.lsplast[0]);
        lsp2a(&lspq[0], &a[0]);
        fcopy(&ds.lsplast[0], &lspq[0], LPCO);

        /* Decode pitch taps */
        bv16_pp3dec(bs.bqidx, &bq[0]);

        /* Decode gain */
        gainq = gaindec(&lgq, bs.gidx, &ds.lgpm[0], &ds.prevlg[0], ds.level, &ds.nggalgc, &lg_el);

        /* Copy state memory to buffer */
        fcopy(&ltsym[0], &ds.ltsym[0], LTMOFF);
        fcopy(&xq[0], &ds.xq[0], XQOFF);

        /* Decode the excitation signal including long-term synthesis and codevector scaling */
        excdec_w_LT_synth(&ltsym[0], &bs.qvidx[0], gainq, &bq[0], pp, &bv16_cccb[0], &e_);

        ds.e_ = e_;

        /* LPC synthesis filtering of short-term excitation */
        apfilter(&a[0], LPCO, &ltsym[0] + LTMOFF, &xq[0] + XQOFF, FRSZ, &ds.stsym[0], 1);

        /* Update the remaining state memory */
        ds.pp_last = pp;
        fcopy(&ds.xq[0], &xq[0] + FRSZ, XQOFF);
        fcopy(&ds.ltsym[0], &ltsym[0] + FRSZ, LTMOFF);
        fcopy(&ds.bq_last[0], &bq[0], 3);

        /* Level estimation */
        estlevel(lg_el, &ds.level, &ds.lmax, &ds.lmin, &ds.lmean, &ds.x1, ds.ngfae, ds.nggalgc, &ds.estl_alpha_min);

        /* Adaptive postfiltering */
        postfilter(&xq[0], pp, &(ds.ma_a), &ds.b_prv[0], &(ds.pp_prv), &xpf[0]);
        f2s(&amp[outlen], &xpf[0], FRSZ);

        fcopy(&ds.atplc[0], &a[0], LPCO + 1);

        bss = bq[0] + bq[1] + bq[2];
        if (bss > 1.0)
        {
            bss = 1.0;
        }
        else if (bss < 0.0)
{
    bss = 0.0;
}
        ds.per = 0.5*ds.per + 0.5*bss;
        outlen += FRSZ;
    }
    return outlen;
}
/*- End of function --------------------------------------------------------*/

fn Bv16DecodeState* bv16_decode_new() @export("bv16_decode_new")
{
    Bv16DecodeState* s;

    s = (Bv16DecodeState*) malloc(Bv16DecodeState::size);
    if (s == null)
    {
        return null;
    }
    bv16_decode_init(s);
    return s;
}
/*- End of function --------------------------------------------------------*/

fn int bv16_decode_release(Bv16DecodeState* s) @export("bv16_decode_release")
{
    (void) s;
    return 0;
}
/*- End of function --------------------------------------------------------*/

fn int bv16_decode_free(Bv16DecodeState* s) @export("bv16_decode_free")
{
    free(s);
    return 0;
}
/*- End of function --------------------------------------------------------*/
/*- End of file ------------------------------------------------------------*/
