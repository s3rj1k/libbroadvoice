// Ported from src/floating/bv32/bv32strct.h
module broadvoice::bv32;
/*
 * broadvoice - a library for the BroadVoice 16 and 32 codecs
 *
 * bv32strct.h - 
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
 * $Id: bv32strct.h,v 1.1.1.1 2009/11/19 12:10:48 steveu Exp $
 */

// The decoder and encoder states keep the layout of the C structs in
// src/broadvoice/private/broadvoice.h: C callers may provide their storage.
// layout.c3 checks this at compile time.

struct Decoder
{
    Float[LPCO] stsym;
    Float[LTMOFF] ltsym;
    Float[LPCO * LSPPORDER] lsppm;
    Float[LGPORDER] lgpm;
    Float[LPCO] lsplast;
    Float[PFO] dezfm;
    Float[PFO] depfm;
    short cfecount;
    uint idum;
    Float e;
    Float scplcg;
    Float per;
    Float[LPCO + 1] atplc;
    short pp_last;
    Float[2] prevlg;
    Float lgq_last;
    Float[3] bq_last;
    Float lmax; /* level-adaptation */
    Float lmin;
    Float lmean;
    Float x1;
    Float level;
    short nclglim;
    short lctimer;
}

struct Encoder
{
    Float[XOFF] x;
    Float[XDOFF] xwd; /* memory of DECF:1 decimated version of xw() */
    Float[XOFF] dq; /* quantized short-term pred error */
    Float[DFO] dfm; /* decimated xwd() filter memory */
    Float[LPCO] stpem; /* ST Pred. Error filter memory, low-band */
    Float[LPCO] stwpm; /* ST Weighting all-Pole Memory, low-band */
    Float[LPCO] stnfm; /* ST Noise Feedback filter Memory, Lowband */
    Float[LPCO] stsym; /* ST Synthesis filter Memory, Lowband */
    Float[MAXPP1 + FRSZ] ltsym; /* long-term synthesis filter memory */
    Float[MAXPP1 + FRSZ] ltnfm; /* long-term noise feedback filter memory */
    Float[LPCO] lsplast;
    Float[LPCO * LSPPORDER] lsppm; /* LSP Predictor Memory */
    Float[LGPORDER] lgpm;
    Float[HPO] hpfzm;
    Float[HPO] hpfpm;
    Float[2] prevlg;
    Float lmax; /* level-adaptation */
    Float lmin;
    Float lmean;
    Float x1;
    Float level;
    int cpplast; /* pitch period pf the previous frame */
    Float[LPCO + 1] allast;
}

struct BitStream
{
    short[3] lspidx;
    short ppidx;
    short bqidx;
    short[2] gidx;
    short[NVPSF] qvidx;
}
