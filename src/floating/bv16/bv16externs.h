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
  bv16externs.c : BV16 Fixed-Point externs

  $Log: bv16externs.h,v $
  Revision 1.1.1.1  2009/11/19 12:10:48  steveu
  Start from Broadcom's code

  Revision 1.1.1.1  2009/11/17 14:06:02  steveu
  start

******************************************************************************/

#include "typedef.h"
#include "bv16cnst.h"
#include "bvcommon.h"

/* POINTERS */
extern const Float bv16_winl[WINSZ];
extern const Float bv16_sstwin[1 + LPCO];
extern const Float bv16_gfsz[9];
extern const Float bv16_gfsp[9];
extern const int bv16_idxord[16];
extern const Float bv16_hpfa[3];
extern const Float bv16_hpfb[3];
extern const Float bv16_adf[5];
extern const Float bv16_bdf[5];
extern const Float bv16_x[2];
extern const Float bv16_x2[2];
extern const Float bv16_MPTH[4];

/* LSP Quantization */
extern const Float bv16_lspecb1[LSPECBSZ1*LPCO];
extern const Float bv16_lspecb2[LSPECBSZ2*LPCO];
extern const Float bv16_lspmean[LPCO];
extern const Float bv16_lspp[LSPPORDER*LPCO];

/* Pitch Predictor Codebook */
extern const Float bv16_pp9cb[PPCBSZ*9];

/* Log-Gain Quantization */
extern const Float bv16_lgpecb[LGPECBSZ];
extern const Float bv16_lgp[LGPORDER];
extern const Float bv16_lgmean;

/* Log-Gain Limitation */
extern const Float bv16_lgclimit[216];

/* Excitation Codebook */
extern const Float bv16_cccb[CBSZ*VDIM];

extern const Float bv16_lgpecb_nh[15];

/* Function Prototypes */
extern Float estlevel(Float lg,
                      Float *BV_BIDI_INDEXABLE level,
                      Float *BV_BIDI_INDEXABLE lmax,
                      Float *BV_BIDI_INDEXABLE lmin,
                      Float *BV_BIDI_INDEXABLE lmean,
                      Float *BV_BIDI_INDEXABLE x1,
                      int16_t ngfae,
                      int16_t nggalgc,
                      Float *BV_BIDI_INDEXABLE estl_alpha_min);

extern void excdec_w_LT_synth(
        Float *BV_BIDI_INDEXABLE ltsym, /* long-term synthesis filter memory at decoder*/
        int16_t *BV_BIDI_INDEXABLE idx,   /* excitation codebook index array for current subframe */
        Float gainq,  /* quantized linear gains for sub-subframes */
        Float *BV_BIDI_INDEXABLE b,     /* coefficient of 3-tap pitch predictor */
        int16_t pp,     /* pitch period */
        const Float *BV_BIDI_INDEXABLE cb,    /* scalar quantizer codebook */
        Float *BV_BIDI_INDEXABLE EE);

extern Float gaindec(Float *BV_BIDI_INDEXABLE lgq,
                     int16_t gidx,
                     Float *BV_BIDI_INDEXABLE lgpm,
                     Float *BV_BIDI_INDEXABLE prevlg,		/* previous log gains (last two frames) */
                     Float level,
                     int16_t *BV_BIDI_INDEXABLE nggalgc,
                     Float *BV_BIDI_INDEXABLE lg_el);

extern Float gaindec_fe(Float lgq_last,
                        Float *BV_BIDI_INDEXABLE lgpm);

void gainplc(Float E,
             Float *BV_BIDI_INDEXABLE lgeqm,
             Float *BV_BIDI_INDEXABLE lgqm);

extern void lspdec(
        Float *BV_BIDI_INDEXABLE lspq,
        int16_t *BV_BIDI_INDEXABLE lspidx,
        Float *BV_BIDI_INDEXABLE lsppm,
        Float *BV_BIDI_INDEXABLE lspq_last);

extern void lspplc(
        Float *BV_BIDI_INDEXABLE lspq,
        Float *BV_BIDI_INDEXABLE lsppm);

extern int coarsepitch(
        Float *BV_BIDI_INDEXABLE xw,
        Float *BV_BIDI_INDEXABLE xwd,
        Float *BV_BIDI_INDEXABLE dfm,
        int	cpplast);

extern int refinepitch(
        Float *BV_BIDI_INDEXABLE x,
        int cpp,
        Float *BV_BIDI_INDEXABLE ppt);

extern int pitchtapquan(
        Float *BV_BIDI_INDEXABLE x,
        int	pp,
        Float *BV_BIDI_INDEXABLE b,
        Float *BV_BIDI_INDEXABLE re);

extern void excquan(
        int16_t *BV_BIDI_INDEXABLE idx,   /* quantizer codebook index for uq[] vector */
        Float *BV_BIDI_INDEXABLE s,     /* input speech signal vector */
        Float *BV_BIDI_INDEXABLE aq,    /* short-term predictor coefficient array */
        Float *BV_BIDI_INDEXABLE fsz,   /* short-term noise feedback filter - numerator */
        Float *BV_BIDI_INDEXABLE fsp,   /* short-term noise feedback filter - denominator */
        Float *BV_BIDI_INDEXABLE b,     /* coefficient of 3-tap pitch predictor */
        Float beta,   /* coefficient of 1-tap LT noise feedback filter */
        Float *BV_BIDI_INDEXABLE stsym,  /* filter memory before filtering of current vector */
        Float *BV_BIDI_INDEXABLE ltsym, /* long-term synthesis filter memory */
        Float *BV_BIDI_INDEXABLE ltnfm, /* long-term noise feedback filter memory */
        Float *BV_BIDI_INDEXABLE stnfz,
        Float *BV_BIDI_INDEXABLE stnfp,
        Float *BV_BIDI_INDEXABLE cb,    /* scalar quantizer codebook */
        int pp);    /* pitch period (# of 8 kHz samples) */

extern int gainquan(
        Float *BV_BIDI_INDEXABLE gainq,
        Float lg,
        Float *BV_BIDI_INDEXABLE lgpm,
        Float *BV_BIDI_INDEXABLE prevlg,
        Float level);

extern void lspquan(
        Float *BV_BIDI_INDEXABLE lspq,
        int16_t *BV_BIDI_INDEXABLE lspidx,
        Float *BV_BIDI_INDEXABLE lsp,
        Float *BV_BIDI_INDEXABLE lsppm);

extern void bv16_pp3dec(int16_t idx, Float *BV_BIDI_INDEXABLE b);
