// Ported from src/floating/bv32/bv32encoder.c
module broadvoice::bv32;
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

fn Bv32EncodeState* bv32_encode_init(Bv32EncodeState* s) @export("bv32_encode_init")
{
    int k;

    if (s == null)
    {
        if ((s = (Bv32EncodeState*) malloc(Bv32EncodeState::size)) == null)
        {
            return null;
        }
    }
    fzero(&s.lgpm[0], LGPORDER);
    s.allast[0] = 1.0;
    fzero(&s.allast[0] + 1, LPCO);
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
    fzero(&s.stnfm[0], LPCO);
    fzero(&s.stsym[0], LPCO);
    fzero(&s.ltsym[0], MAXPP1 + FRSZ);
    fzero(&s.ltnfm[0], MAXPP1 + FRSZ);
    s.cpplast = 12*CPP_SCALE;
    fzero(&s.hpfzm[0],HPO);
    fzero(&s.hpfpm[0],HPO);
    s.prevlg[0] = MINE;
    s.prevlg[1] = MINE;
    s.lmax = -100.0;
    s.lmin = 100.0;
    s.lmean = 8.0;
    s.x1 = 13.5;
    s.level = 13.5;
    return s;
}

fn int bv32_encode(Bv32EncodeState* cs,
                   char* out,
                   short* amp,
                   int len) @export("bv32_encode")
{
    Float[LX] x;
    Float[LX] dq;
    Float[FRSZ] xw;
    Float[LPCO + 1] r;
    Float[LPCO + 1] a;
    Float[LPCO + 1] aw;
    Float[LPCO] lsp;
    Float[LPCO] lspq;
    Float[VDIM * CBSZ] cbs;
    Float[SFRSZ] qv;
    Float[3] bq;
    Float beta;
    Float[2] gainq;
    Float lg;
    Float e;
    Float ee;
    Float ppt;
    int pp;
    int cpp;
    int i;
    int issf;
    Float* fp0;
    Float* fp1;
    Bv32BitStream bs;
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

        /* High pass filtering & pre-emphasis filtering */
        azfilter(&bv32_hpfb[0], HPO, &x[0] + XOFF, &x[0] + XOFF, FRSZ, &cs.hpfzm[0], 1);
        apfilter(&bv32_hpfa[0], HPO, &x[0] + XOFF, &x[0] + XOFF, FRSZ, &cs.hpfpm[0], 1);

        /* Copy to coder state */
        fcopy(&cs.x[0], &x[0] + FRSZ, XOFF);

        /* Perform lpc analysis with asymmetrical window */
        autocor(&r[0], &x[0] + LX - WINSZ, &bv32_winl[0], WINSZ, LPCO);	/* get autocorrelation lags */

        for (i = 0;  i <= LPCO;  i++)
        {
            r[i] *= bv32_sstwin[i];	/* apply spectral smoothing */
        }
        levinson(&r[0], &a[0], &cs.allast[0], LPCO); 			/* Levinson-Durbin recursion */
        for (i = 0;  i <= LPCO;  i++)
        {
            a[i] *= bwel[i];
        }

        a2lsp(&a[0], &lsp[0], &cs.lsplast[0]);

        bv32_lspquan(&lspq[0], &bs.lspidx[0], &lsp[0], &cs.lsppm[0]);

        lsp2a(&lspq[0], &a[0]);

        /* Calculate LPC prediction residual */
        fcopy(&dq[0], &cs.dq[0], XOFF); 			/* copy dq() state to buffer */
        azfilter(&a[0], LPCO, &x[0] + XOFF, &dq[0] + XOFF, FRSZ, &cs.stpem[0], 1);

        /* Use weighted version of LPC filter as noise feedback filter */
        for (i = 0;  i <= LPCO;  i++)
        {
            aw[i] = stwal[i]*a[i];
        }

        /* Get perceptually weighted version of speech */
        apfilter(&aw[0], LPCO, &dq[0] + XOFF, &xw[0], FRSZ, &cs.stwpm[0], 1);

        /* Get the coarse version of pitch period using 8:1 decimation */
        cpp = bv32_coarsepitch(&xw[0], &cs.xwd[0], &cs.dfm[0], cs.cpplast);
        cs.cpplast = cpp;

        /* Refine the pitch period in the neighborhood of coarse pitch period
           also calculate the pitch predictor tap for single-tap predictor */
        pp = bv32_refinepitch(&dq[0], cpp, &ppt);
        bs.ppidx = (short) (pp - MINPP);

        /* vq 3 pitch predictor taps with minimum residual energy */
        bs.bqidx = (short) bv32_pitchtapquan(&dq[0], pp, &bq[0]);

        /* get coefficients for long-term noise feedback filter */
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

        /* Loop over excitation sub-frames */
        for (issf = 0;  issf < NSF;  issf++)
        {
            /* Calculate pitch prediction residual */
            fp0 = &dq[0] + XOFF + issf*SFRSZ;
            fp1 = &dq[0] + XOFF + issf*SFRSZ - (sz)(pp - 2) - 1;
            ee = 0.0;
            for (i = 0;  i < SFRSZ;  i++)
            {
                e = *fp0++ - bq[0]*fp1[0] - bq[1] * fp1[-1] - bq[2] * fp1[-2];
                fp1++;
                ee += e*e;
            }

            /* Log-gain quantization within each sub-frame */
            lg = (ee < TMINE)  ?  MINE  :  log(ee/SFRSZ)/log(2.0);
            bs.gidx[issf] = (short) bv32_gainquan(&gainq[0] + issf, lg, &cs.lgpm[0], &cs.prevlg[0], cs.level);

            /* Level Estimation */
            bv32_estlevel(cs.prevlg[0], &cs.level, &cs.lmax, &cs.lmin, &cs.lmean, &cs.x1);

            /* Scale the excitation codebook */
            for (i = 0;  i < (VDIM*CBSZ);  i++)
            {
                cbs[i] = gainq[issf]*bv32_cccb[i];
            }

            /* Perform noise feedback coding of the excitation signal */
            bv32_excquan(&qv[0], &bs.qvidx[0] + issf*NVPSSF, &dq[0] + XOFF + issf*SFRSZ, &aw[0], &bq[0], beta, &cs.ltsym[0], &cs.ltnfm[0], &cs.stnfm[0], &cbs[0], pp);

            /* Update quantized short-term prediction residual buffer */
            fcopy(&dq[0] + XOFF + issf*SFRSZ, &qv[0], SFRSZ);
        }

        /* update state memory */
        fcopy(&cs.dq[0], &dq[0] + FRSZ, XOFF);
        fcopy(&cs.lsplast[0], &lspq[0], LPCO);
        i = bv32_bitpack(outp, &bs);
        outp += i;
        outlen += i;
    }
    return outlen;
}
/*- End of function --------------------------------------------------------*/

fn Bv32EncodeState* bv32_encode_new() @export("bv32_encode_new")
{
    Bv32EncodeState* s;

    s = (Bv32EncodeState*) malloc(Bv32EncodeState::size);
    if (s == null)
    {
        return null;
    }
    bv32_encode_init(s);
    return s;
}
/*- End of function --------------------------------------------------------*/

fn int bv32_encode_release(Bv32EncodeState* s) @export("bv32_encode_release")
{
    (void) s;
    return 0;
}
/*- End of function --------------------------------------------------------*/

fn int bv32_encode_free(Bv32EncodeState* s) @export("bv32_encode_free")
{
    free(s);
    return 0;
}
/*- End of function --------------------------------------------------------*/
/*- End of file ------------------------------------------------------------*/
