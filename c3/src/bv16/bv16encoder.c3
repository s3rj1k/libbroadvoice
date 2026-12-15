// Ported from src/floating/bv16/bv16encoder.c
module broadvoice::bv16;
/*
 * broadvoice - a library for the BroadVoice 16 and 32 codecs
 *
 * encoder.c -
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
 */

/*! \file */

fn Bv16EncodeState* bv16_encode_init(Bv16EncodeState* s) @export("bv16_encode_init")
{
    int k;

    if (s == null)
    {
        if ((s = (Bv16EncodeState*) malloc(Bv16EncodeState::size)) == null)
        {
            return null;
        }
    }
    fzero(&s.lgpm[0], LGPORDER);
    s.old_A[0] = 1.0;
    fzero(&s.old_A[0] + 1, LPCO);
    for (k = 0;  k < LPCO;  k++)
    {
        s.lsplast[k] = (Float) (k + 1)/(Float)(LPCO + 1);
    }
    fzero(&s.lsppm[0], LPCO*LSPPORDER);
    fzero(&s.x[0], XOFF);
    fzero(&s.xwd[0], XDOFF);
    fzero(&s.dq[0], XOFF);
    fzero(&s.stpem[0], LPCO);
    fzero(&s.stwpm[0], LPCO);
    fzero(&s.dfm[0], DFO);
    fzero(&s.stsym[0], LPCO);
    fzero(&s.stnfz[0], NSTORDER);
    fzero(&s.stnfp[0], NSTORDER);
    fzero(&s.ltsym[0], MAXPP1 + FRSZ);
    fzero(&s.ltnfm[0], MAXPP1 + FRSZ);
    fzero(&s.hpfzm[0], HPO);
    fzero(&s.hpfpm[0], HPO);
    fzero(&s.prevlg[0], 2);
    s.cpplast = 12*CPP_SCALE;
    s.lmax = -100.0;
    s.lmin = 100.0;
    s.lmean = 12.5;
    s.x1 = 17.0;
    s.level = 17.0;
    return s;
}
/*- End of function --------------------------------------------------------*/

fn Bv16EncodeState* bv16_encode_new() @export("bv16_encode_new")
{
    Bv16EncodeState* s;

    s = (Bv16EncodeState*) malloc(Bv16EncodeState::size);
    if (s == null)
    {
        return null;
    }
    bv16_encode_init(s);
    return s;
}
/*- End of function --------------------------------------------------------*/

fn int bv16_encode(Bv16EncodeState* cs,
                   char* out,
                   short* amp,
                   int len) @export("bv16_encode")
{
    Float[LX] x;			/* Signal buffer */
    Float[LX] dq;		    /* Quantized int16_t term pred error, low-band */
    Float[FRSZ] xw;		    /* Perceptually weighted low-band signal */
    Float[NSTORDER + 1] r;
    Float[LPCO + 1] a;
    Float[LPCO + 1] aw;
    Float[1 + NSTORDER] fsz;
    Float[1 + NSTORDER] fsp;
    Float[LPCO] lsp;
    Float[LPCO] lspq;
    Float[VDIM * CBSZ] cbs;
    Float[3] bq;
    Float beta;
    Float gainq;
    Float lg;
    Float ppt;
    Float dummy;
    int pp;
    int cpp;
    int i;
    Bv16BitStream bs;
    int ii;
    int outlen;
    char* outp = out;

    outlen = 0;
    for (ii = 0;  ii < len;  ii += FRSZ)
    {
        /* Copy state memory to local memory buffers */
        fcopy(&x[0], &cs.x[0], XOFF);
        for (i = 0;  i < FRSZ;  i++)
        {
            x[XOFF + i] = (Float) amp[ii + i];
        }

        /* 150Hz high pass filtering */
        azfilter(&bv16_hpfb[0], HPO, &x[0] + XOFF, &x[0] + XOFF, FRSZ, &cs.hpfzm[0], 1);
        apfilter(&bv16_hpfa[0], HPO, &x[0] + XOFF, &x[0] + XOFF, FRSZ, &cs.hpfpm[0], 1);

        /* Update highpass filtered signal buffer */
        fcopy(&cs.x[0], &x[0] + FRSZ, XOFF);

        /* Perform lpc analysis with asymmetrical window */
        autocor(&r[0], &x[0] + LX - WINSZ, &bv16_winl[0], WINSZ, NSTORDER); /* get autocorrelation lags */
        for (i = 0;  i <= NSTORDER;  i++)
        {
            r[i] *= bv16_sstwin[i]; /* apply spectral smoothing */
        }
        levinson(&r[0], &a[0], &cs.old_A[0], LPCO); 			/* Levinson-Durbin recursion */

        /* Pole-zero noise feedback filter */
        for (i = 0;  i <= NSTORDER;  i++)
        {
            fsz[i] = a[i]*bv16_gfsz[i];
            fsp[i] = a[i]*bv16_gfsp[i];
        }

        /* Bandwidth expansion */
        for (i = 0;  i <= LPCO;  i++)
        {
            a[i] *= bwel[i];
        }

        /* LPC -> LSP Conversion */
        a2lsp(&a[0], &lsp[0], &cs.lsplast[0]);

        /* Spectral Quantization */
        lspquan(&lspq[0], &bs.lspidx[0], &lsp[0], &cs.lsppm[0]);

        lsp2a(&lspq[0], &a[0]);

        /* Calculate lpc prediction residual */
        fcopy(&dq[0], &cs.dq[0], XOFF); 			/* copy dq() state to buffer */
        azfilter(&a[0], LPCO, &x[0] + XOFF, &dq[0] + XOFF, FRSZ, &cs.stpem[0], 1);

        /* Weighted version of lpc filter to generate weighted speech */
        for (i = 0;  i <= LPCO;  i++)
        {
            aw[i] = stwal[i]*a[i];
        }

        /* Get perceptually weighted speech signal */
        apfilter(&aw[0], LPCO, &dq[0] + XOFF, &xw[0], FRSZ, &cs.stwpm[0], 1);

        /* Get the coarse version of pitch period using 4:1 decimation */
        cpp = coarsepitch(&xw[0], &cs.xwd[0], &cs.dfm[0], cs.cpplast);
        cs.cpplast = cpp;

        /* Refine the pitch period in the neighborhood of coarse pitch period
           also calculate the pitch predictor tap for single-tap predictor */
        pp = refinepitch(&dq[0], cpp, &ppt);
        bs.ppidx = (short) (pp - MINPP);

        /* Vector quantize 3 pitch predictor taps with minimum residual energy */
        bs.bqidx = (short) pitchtapquan(&dq[0], pp, &bq[0], &lg);

        /* Get coefficients of long-term noise feedback filter */
        if (ppt > 1.0)
        {
            beta = LTWFL;
        }
        else if (ppt < 0.0)
{
    beta = 0.0;
}
        else
        {
            beta = LTWFL*ppt;
        }

        /* Gain quantization */
        lg = (lg < FRSZ)  ?  0  :  log(lg/FRSZ)/log(2.0);
        bs.gidx = (short) gainquan(&gainq, lg, &cs.lgpm[0], &cs.prevlg[0], cs.level);

        /* Level estimation */
        dummy = ESTL_ALPHA;
        estlevel(cs.prevlg[0],
                 &cs.level,
                 &cs.lmax,
                 &cs.lmin,
                 &cs.lmean,
                 &cs.x1,
                 LGPORDER + 1,
                 NFDM + 1,
                 &dummy);

        /* Scale the scalar quantizer codebook */
        for (i = 0;  i < (VDIM*CBSZ);  i++)
        {
            cbs[i] = gainq*bv16_cccb[i];
        }

        /* Perform noise feedback coding of the excitation signal */
        excquan(&bs.qvidx[0], &x[0] + XOFF, &a[0], &fsz[0], &fsp[0], &bq[0], beta, &cs.stsym[0],
                &cs.ltsym[0], &cs.ltnfm[0], &cs.stnfz[0], &cs.stnfp[0], &cbs[0], pp);

        /* Update state memory */
        fcopy(&dq[0] + XOFF, &cs.ltsym[0] + MAXPP1, FRSZ);
        fcopy(&cs.dq[0], &dq[0] + FRSZ, XOFF);
        i = bv16_bitpack(outp, &bs);
        outp += i;
        outlen += i;
    }
    return outlen;
}
/*- End of function --------------------------------------------------------*/

fn int bv16_encode_release(Bv16EncodeState* s) @export("bv16_encode_release")
{
    (void) s;
    return 0;
}
/*- End of function --------------------------------------------------------*/

fn int bv16_encode_free(Bv16EncodeState* s) @export("bv16_encode_free")
{
    free(s);
    return 0;
}
/*- End of function --------------------------------------------------------*/
/*- End of file ------------------------------------------------------------*/
