// Ported from src/floating/bv32/bv32decoder.c
module broadvoice::bv32;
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
 * $Id: bv32decoder.c,v 1.1.1.1 2009/11/19 12:10:48 steveu Exp $
 */

<*
 Reset the decoder to its initial state. Returns self.

 Not inlined: in new_decoder() LLVM would merge malloc() and the zeroing into
 calloc(), which the allocation failure tests cannot intercept.
*>
fn Decoder* Decoder.init(&self) @noinline
{
    *self = {};
    for (int i = 0; i < LPCO; i++) self.lsplast[i] = (Float)(i + 1) / (Float)(LPCO + 1);
    self.scplcg = 1.0;
    self.pp_last = 100;
    self.prevlg[0] = MINE;
    self.prevlg[1] = MINE;
    self.lgq_last = MINE;
    self.lmax = -100.0;
    self.lmin = 100.0;
    self.lmean = 8.0;
    self.x1 = 13.5;
    self.level = 13.5;
    return self;
}

<*
 Allocate and initialize a decoder; release it with free().
*>
fn Decoder*? new_decoder()
{
    Decoder* s = (Decoder*)malloc(Decoder::size);
    if (s == null) return OUT_OF_MEMORY~;
    return s.init();
}

fn void Decoder.free(&self)
{
    free(self);
}

<*
 Decode whole encoded frames. Returns the number of samples written to amp:
 FRSZ per BYTES_PER_FRAME bytes.

 @param [out] amp : "the decoded 16 kHz speech"
 @param [in] code : "the encoded frames"
 @require code.len % BYTES_PER_FRAME == 0 : "only whole frames can be decoded"
 @require amp.len >= code.len / BYTES_PER_FRAME * FRSZ
*>
fn usz Decoder.decode(&self, short[] amp, char[] code)
{
    Float[FRSZ] xq @noinit;
    Float[LTMOFF + FRSZ] ltsym @noinit;
    Float[LPCO + 1] a @noinit;
    Float[LPCO] lspq @noinit;
    Float[3] bq @noinit;
    Float[NSF] gainq @noinit;
    Float[NSF] lgq @noinit;
    BitStream bs;
    usz outlen = 0;

    for (usz ii = 0; ii < code.len; ii += BYTES_PER_FRAME)
    {
        bs.unpack(code[ii:BYTES_PER_FRAME]);
        self.cfecount = 0;

        // spectral information
        lspdec(&lspq, &bs.lspidx, &self.lsppm, &self.lsplast);
        lsp2a(&lspq, &a);

        // pitch period and taps
        int pp = bs.ppidx + MINPP;
        pp3dec(bs.bqidx, &bq);

        // subframe gains, with level estimation
        for (int i = 0; i < NSF; i++)
        {
            gainq[i] = gaindec(&lgq[i], bs.gidx[i], &self.lgpm, &self.prevlg, self.level,
                               &self.nclglim, self.lctimer);
            if (self.lctimer > 0) self.lctimer = self.lctimer - 1;
            if (self.nclglim == NCLGLIM_TRAPPED) self.lctimer = LEVEL_CONVERGENCE_TIME;
            estlevel(self.prevlg[0], &self.level, &self.lmax, &self.lmin, &self.lmean, &self.x1);
        }

        // excitation, with long-term synthesis, then LPC synthesis
        ltsym[:LTMOFF] = self.ltsym[..];
        self.e = excdec_w_lt_synth(&ltsym, &bs.qvidx, &gainq, &bq, pp);
        apfilter(&a, ltsym[LTMOFF:FRSZ], &xq, &self.stsym, true);

        self.pp_last = (short)pp;
        self.ltsym[..] = ltsym[FRSZ:LTMOFF];
        self.bq_last[..] = bq[..];
        self.lgq_last = 0.5 * (lgq[0] + lgq[1]);

        // de-emphasis
        azfilter(&A_PRE, &xq, &xq, &self.dezfm, true);
        apfilter(&B_PRE, &xq, &xq, &self.depfm, true);
        f2s(amp[outlen:FRSZ], &xq);

        // for packet loss concealment: the LSPs, LPC filter and periodicity
        self.lsplast[..] = lspq[..];
        self.atplc[..] = a[..];
        Float bss = bq[0] + bq[1] + bq[2];
        if (bss > 1.0)
        {
            bss = 1.0;
        }
        else if (bss < 0.0)
        {
            bss = 0.0;
        }
        self.per = 0.5 * self.per + 0.5 * bss;
        outlen += FRSZ;
    }
    return outlen;
}
