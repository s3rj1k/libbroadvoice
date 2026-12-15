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

const usz BYTES_PER_FRAME = 10;         /* encoded size of one frame */

<*
 Reset the encoder to its initial state. Returns self.

 Not inlined: in new_encoder() LLVM would merge malloc() and the zeroing into
 calloc(), which the allocation failure tests cannot intercept.
*>
fn Encoder* Encoder.init(&self) @noinline
{
    *self = {};
    self.old_a[0] = 1.0;
    for (int k = 0; k < LPCO; k++) self.lsplast[k] = (Float)(k + 1) / (Float)(LPCO + 1);
    self.cpplast = 12 * CPP_SCALE;
    self.lmax = -100.0;
    self.lmin = 100.0;
    self.lmean = 12.5;
    self.x1 = 17.0;
    self.level = 17.0;
    return self;
}

<*
 Allocate and initialize an encoder; release it with free().
*>
fn Encoder*? new_encoder()
{
    Encoder* s = (Encoder*)malloc(Encoder::size);
    if (s == null) return OUT_OF_MEMORY~;
    return s.init();
}

fn void Encoder.free(&self)
{
    free(self);
}

<*
 Encode whole frames of 8 kHz 16-bit speech. Returns the number of bytes
 written to out: BYTES_PER_FRAME per FRSZ samples.

 @param [out] out : "the encoded frames"
 @param [in] amp : "the speech samples"
 @require amp.len % FRSZ == 0 : "only whole frames can be encoded"
 @require out.len >= amp.len / FRSZ * BYTES_PER_FRAME
*>
fn usz Encoder.encode(&self, char[] out, short[] amp)
{
    Float[LX] x @noinit;                /* signal buffer */
    Float[LX] dq @noinit;               /* quantized short-term prediction error */
    Float[FRSZ] xw @noinit;             /* perceptually weighted signal */
    Float[NSTORDER + 1] r @noinit;
    Float[LPCO + 1] a @noinit;
    Float[LPCO + 1] aw @noinit;
    Float[NSTORDER + 1] fsz @noinit;
    Float[NSTORDER + 1] fsp @noinit;
    Float[LPCO] lsp @noinit;
    Float[LPCO] lspq @noinit;
    Float[VDIM * CBSZ] cbs @noinit;
    Float[3] bq @noinit;
    BitStream bs;
    usz outlen = 0;

    for (usz ii = 0; ii < amp.len; ii += FRSZ)
    {
        x[:XOFF] = self.x[..];
        for (usz i = 0; i < FRSZ; i++) x[XOFF + i] = (Float)amp[ii + i];

        // 150 Hz high-pass filter
        azfilter(&HPFB, x[XOFF:FRSZ], x[XOFF:FRSZ], &self.hpfzm, true);
        apfilter(&HPFA, x[XOFF:FRSZ], x[XOFF:FRSZ], &self.hpfpm, true);
        self.x[..] = x[FRSZ:XOFF];

        // LPC analysis with an asymmetrical window, with spectral smoothing
        autocor(&r, x[LX - WINSZ:WINSZ], &WINL);
        for (int i = 0; i <= NSTORDER; i++) r[i] *= SSTWIN[i];
        levinson(&r, &a, &self.old_a);

        // pole-zero noise feedback filter
        for (int i = 0; i <= NSTORDER; i++)
        {
            fsz[i] = a[i] * GFSZ[i];
            fsp[i] = a[i] * GFSP[i];
        }

        // bandwidth expansion, LSP conversion and quantization
        for (int i = 0; i <= LPCO; i++) a[i] *= BWEL[i];
        a2lsp(&a, &lsp, &self.lsplast);
        lspquan(&lspq, &bs.lspidx, &lsp, &self.lsppm);
        lsp2a(&lspq, &a);

        // LPC prediction residual
        dq[:XOFF] = self.dq[..];
        azfilter(&a, x[XOFF:FRSZ], dq[XOFF:FRSZ], &self.stpem, true);

        // perceptually weighted speech
        for (int i = 0; i <= LPCO; i++) aw[i] = STWAL[i] * a[i];
        apfilter(&aw, dq[XOFF:FRSZ], &xw, &self.stwpm, true);

        // pitch: coarse estimate with 4:1 decimation, then refined, with the
        // single-tap predictor coefficient
        int cpp = coarsepitch(&xw, &self.xwd, &self.dfm, self.cpplast);
        self.cpplast = cpp;
        Float ppt;
        int pp = refinepitch(&dq, cpp, &ppt);
        bs.ppidx = (short)(pp - MINPP);

        // 3 pitch predictor taps with minimum residual energy
        Float lg;
        bs.bqidx = (short)pitchtapquan(&dq, pp, &bq, &lg);

        // long-term noise feedback filter coefficient
        Float beta;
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
            beta = LTWFL * ppt;
        }

        // gain quantization and level estimation
        lg = (lg < FRSZ) ? 0 : log(lg / FRSZ) / log(2.0);
        Float gainq;
        bs.gidx = (short)gainquan(&gainq, lg, &self.lgpm, &self.prevlg, self.level);
        Float dummy = ESTL_ALPHA;
        estlevel(self.prevlg[0], &self.level, &self.lmax, &self.lmin, &self.lmean, &self.x1,
                 LGPORDER + 1, NFDM + 1, &dummy);

        // noise feedback coding of the excitation with the scaled codebook
        for (int i = 0; i < VDIM * CBSZ; i++) cbs[i] = gainq * CCCB[i];
        excquan(&bs.qvidx, x[XOFF:FRSZ], &a, &fsz, &fsp, &bq, beta, &self.stsym,
                &self.ltsym, &self.ltnfm, &self.stnfz, &self.stnfp, &cbs, pp);

        dq[XOFF:FRSZ] = self.ltsym[MAXPP1:FRSZ];
        self.dq[..] = dq[FRSZ:XOFF];
        outlen += bs.pack(out[outlen:BYTES_PER_FRAME]);
    }
    return outlen;
}
