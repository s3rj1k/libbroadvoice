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
// broadvoice/private/broadvoice.h, which tools/gen_headers.c3 writes from
// them (the @tag("c_...") attributes give the C names): C callers may
// provide their storage. layout.c3 checks the layout at compile time.

struct Decoder @tag("c_struct", "bv32_decode_state_s") @tag("c_typedef", "bv32_decode_state_t")
{
    Float[LPCO] stsym @tag("c_len", "LPCO");
    Float[LTMOFF] ltsym @tag("c_len", "BV32_LTMOFF");
    Float[LPCO * LSPPORDER] lsppm @tag("c_len", "LPCO*BV32_LSPPORDER");
    Float[LGPORDER] lgpm @tag("c_len", "BV32_LGPORDER");
    Float[LPCO] lsplast @tag("c_len", "LPCO");
    Float[PFO] dezfm @tag("c_len", "BV32_PFO");
    Float[PFO] depfm @tag("c_len", "BV32_PFO");
    short cfecount;
    uint idum;
    Float e @tag("c_name", "E");
    Float scplcg;
    Float per;
    Float[LPCO + 1] atplc @tag("c_len", "LPCO + 1");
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

struct Encoder @tag("c_struct", "bv32_encode_state_s") @tag("c_typedef", "bv32_encode_state_t")
{
    Float[XOFF] x @tag("c_len", "BV32_XOFF");
    Float[XDOFF] xwd @tag("c_len", "BV32_XDOFF"); /* memory of DECF:1 decimated version of xw() */
    Float[XOFF] dq @tag("c_len", "BV32_XOFF"); /* quantized short-term pred error */
    Float[DFO] dfm @tag("c_len", "DFO"); /* decimated xwd() filter memory */
    Float[LPCO] stpem @tag("c_len", "LPCO"); /* ST Pred. Error filter memory, low-band */
    Float[LPCO] stwpm @tag("c_len", "LPCO"); /* ST Weighting all-Pole Memory, low-band */
    Float[LPCO] stnfm @tag("c_len", "LPCO"); /* ST Noise Feedback filter Memory, Lowband */
    Float[LPCO] stsym @tag("c_len", "LPCO"); /* ST Synthesis filter Memory, Lowband */
    Float[MAXPP1 + FRSZ] ltsym @tag("c_len", "BV32_MAXPP + 1 + BV32_FRSZ"); /* long-term synthesis filter memory */
    Float[MAXPP1 + FRSZ] ltnfm @tag("c_len", "BV32_MAXPP + 1 + BV32_FRSZ"); /* long-term noise feedback filter memory */
    Float[LPCO] lsplast @tag("c_len", "LPCO");
    Float[LPCO * LSPPORDER] lsppm @tag("c_len", "LPCO*BV32_LSPPORDER"); /* LSP Predictor Memory */
    Float[LGPORDER] lgpm @tag("c_len", "BV32_LGPORDER");
    Float[HPO] hpfzm @tag("c_len", "HPO");
    Float[HPO] hpfpm @tag("c_len", "HPO");
    Float[2] prevlg;
    Float lmax; /* level-adaptation */
    Float lmin;
    Float lmean;
    Float x1;
    Float level;
    int cpplast; /* pitch period pf the previous frame */
    Float[LPCO + 1] allast @tag("c_len", "LPCO + 1");
}

struct BitStream
{
    short[3] lspidx;
    short ppidx;
    short bqidx;
    short[2] gidx;
    short[NVPSF] qvidx;
}
