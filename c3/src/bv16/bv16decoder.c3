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

<*
 Reset the decoder to its initial state. Returns self.

 Not inlined: in new_decoder() LLVM would merge malloc() and the zeroing into
 calloc(), which the allocation failure tests cannot intercept.
*>
fn Decoder* Decoder.init(&self) @noinline
{
    *self = {};
    for (int i = 0; i < LPCO; i++) self.lsplast[i] = (Float)(i + 1) / (Float)(LPCO + 1);
    self.pp_last = 50;
    self.ngfae = LGPORDER + 1;
    self.lmax = -100.0;
    self.lmin = 100.0;
    self.lmean = 12.5;
    self.x1 = 17.0;
    self.level = 17.0;
    self.nggalgc = NFDM + 1;
    self.estl_alpha_min = ESTL_ALPHA;
    self.b_prv[0] = 1.0;
    self.pp_prv = 100;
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

 @param [out] amp : "the decoded 8 kHz speech"
 @param [in] code : "the encoded frames"
 @require code.len % BYTES_PER_FRAME == 0 : "only whole frames can be decoded"
 @require amp.len >= code.len / BYTES_PER_FRAME * FRSZ
*>
fn usz Decoder.decode(&self, short[] amp, char[] code)
{
    Float[LXQ] xq @noinit;              /* quantized 8 kHz signal */
    Float[LTMOFF + FRSZ] ltsym @noinit;
    Float[LPCO + 1] a @noinit;
    Float[LPCO] lspq @noinit;
    Float[3] bq @noinit;
    Float[FRSZ] xpf @noinit;
    BitStream bs;
    usz outlen = 0;

    for (usz ii = 0; ii < code.len; ii += BYTES_PER_FRAME)
    {
        bs.unpack(code[ii:BYTES_PER_FRAME]);

        // count good frames after an erasure
        if (self.cfecount != 0)
        {
            self.ngfae = 1;
        }
        else
        {
            self.ngfae++;
            if (self.ngfae > LGPORDER) self.ngfae = LGPORDER + 1;
        }
        self.cfecount = 0;

        int pp = bs.ppidx + MINPP;

        // spectral information
        lspdec(&lspq, &bs.lspidx, &self.lsppm, &self.lsplast);
        lsp2a(&lspq, &a);
        self.lsplast[..] = lspq[..];

        // pitch taps and gain
        pp3dec(bs.bqidx, &bq);
        Float lgq;
        Float lg_el;
        Float gainq = gaindec(&lgq, bs.gidx, &self.lgpm, &self.prevlg, self.level, &self.nggalgc, &lg_el);

        // excitation, with long-term synthesis and codevector scaling
        ltsym[:LTMOFF] = self.ltsym[..];
        xq[:XQOFF] = self.xq[..];
        self.e = excdec_w_lt_synth(&ltsym, &bs.qvidx, gainq, &bq, pp);

        // LPC synthesis filter
        apfilter(&a, ltsym[LTMOFF:FRSZ], xq[XQOFF:FRSZ], &self.stsym, true);

        self.pp_last = (short)pp;
        self.xq[..] = xq[FRSZ:XQOFF];
        self.ltsym[..] = ltsym[FRSZ:LTMOFF];
        self.bq_last[..] = bq[..];

        estlevel(lg_el, &self.level, &self.lmax, &self.lmin, &self.lmean, &self.x1,
                 self.ngfae, self.nggalgc, &self.estl_alpha_min);

        // adaptive postfiltering
        postfilter(&xq, pp, &self.ma_a, &self.b_prv, &self.pp_prv, &xpf);
        f2s(amp[outlen:FRSZ], &xpf);

        // for packet loss concealment: the LPC filter and the periodicity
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
