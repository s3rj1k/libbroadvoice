// Ported from src/floating/bv16/bv16strct.h
module broadvoice::bv16;
/*****************************************************************************/
/* BroadVoice(R)16 (BV16) Floating-Point ANSI-C Source Code                  */
/* Revision Date: August 19, 2009                                            */
/* Version 1.0                                                               */
/*****************************************************************************/

/*****************************************************************************/
/* Copyright 2000-2009 Broadcom Corporation                                  */
/*                                                                           */
/* This software is provided under the GNU Lesser General Public License,    */
/* version 2.1, as published by the Free Software Foundation ("LGPL").       */
/* This program is distributed in the hope that it will be useful, but       */
/* WITHOUT ANY SUPPORT OR WARRANTY; without even the implied warranty of     */
/* MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the LGPL for     */
/* more details.  A copy of the LGPL is available at                         */
/* http://www.broadcom.com/licenses/LGPLv2.1.php,                            */
/* or by writing to the Free Software Foundation, Inc.,                      */
/* 59 Temple Place - Suite 330, Boston, MA  02111-1307, USA.                 */
/*****************************************************************************/

/*****************************************************************************
  bv16strct.h : BV16 data structures

  $Log: bv16strct.h,v $
  Revision 1.1.1.1  2009/11/19 12:10:48  steveu
  Start from Broadcom's code

  Revision 1.1.1.1  2009/11/17 14:06:02  steveu
  start

******************************************************************************/

struct Bv16DecodeState
{
    Float[LPCO] stsym;
    Float[LTMOFF] ltsym;
    Float[LPCO * LSPPORDER] lsppm;
    Float[LGPORDER] lgpm;
    Float[LPCO] lsplast;
    Float[2] prevlg;
    Float lmax; /* level-adaptation */
    Float lmin;
    Float lmean;
    Float x1;
    Float level;
    short pp_last;
    short ngfae;
    Float[3] bq_last;
    short nggalgc;
    Float estl_alpha_min;
    short cfecount;
    uint idum;
    Float e_;
    Float per;
    Float[LPCO + 1] atplc;
    Float ma_a;
    Float[2] b_prv;
    Float[XQOFF] xq;
    int pp_prv;
}

struct Bv16EncodeState
{
    Float[XOFF] x; /* 8kHz down-sampled signal memory */
    Float[XDOFF] xwd; /* memory of DECF:1 decimated version of xw() */
    Float[XOFF] dq; /* quantized short-term pred error */
    Float[DFO] dfm; /* decimated xwd() filter memory */
    Float[LPCO] stpem; /* ST Pred. Error filter memory */
    Float[LPCO] stwpm; /* ST Weighting all-Pole Memory */
    Float[LPCO] stsym; /* ST Synthesis filter Memory */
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
    Float[LPCO + 1] old_A;
    Float[NSTORDER] stnfz;
    Float[NSTORDER] stnfp;
}

struct Bv16BitStream
{
    short[2] lspidx;
    short ppidx;
    short bqidx;
    short gidx;
    short[FRSZ / VDIM] qvidx;
}

