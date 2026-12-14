/*
 * broadvoice - a library for the BroadVoice 16 and 32 codecs
 *
 * bv32externs.h - 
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
 * $Id: bv32externs.h,v 1.1.1.1 2009/11/19 12:10:48 steveu Exp $
 */

#include "typedef.h"
#include "bv32cnst.h"
#include "bvcommon.h"

/* Pointers */
extern const Float bv32_winl[160];
extern const Float bv32_sstwin[9];
extern const int bv32_idxord[32];
extern const Float bv32_hpfa[3];
extern const Float bv32_hpfb[3];
extern const Float bv32_adf[5];
extern const Float bv32_bdf[5];
extern const Float bv32_x[4];
extern const Float bv32_x2[4];
extern const Float bv32_MPTH[4];


/* LSP Quantization */
extern const Float bv32_lspecb1[LSPECBSZ1*LPCO];
extern const Float bv32_lspecb21[LSPECBSZ21*SVD1];
extern const Float bv32_lspecb22[LSPECBSZ22*SVD2];
extern const Float bv32_lspmean[LPCO];
extern const Float bv32_lspp[LSPPORDER*LPCO];

/* Pitch Predictor Codebook */
extern const Float bv32_pp9cb[288];

/* Log-Gain Quantization */
extern const Float bv32_lgpecb[LGPECBSZ];
extern const Float bv32_lgp[LGPORDER];
extern const Float bv32_lgmean;

/* Log-Gain Limitation */
extern const Float bv32_lgclimit[198];

/* Excitation Codebook */
extern const Float bv32_cccb[CBSZ*VDIM];

extern const Float bv32_lgpecb_nh[31];
extern const Float bv32_a_pre[2];
extern const Float bv32_b_pre[2];

/* Function Prototypes */

extern Float bv32_estlevel(Float lg,
                           Float *BV_BIDI_INDEXABLE level,
                           Float *BV_BIDI_INDEXABLE lmax,
                           Float *BV_BIDI_INDEXABLE lmin,
                           Float *BV_BIDI_INDEXABLE lmean,
                           Float *BV_BIDI_INDEXABLE x1);

extern void bv32_excdec_w_LT_synth(Float *BV_BIDI_INDEXABLE ltsymd,  /* long-term synthesis filter memory at decoder*/
                                   int16_t *BV_BIDI_INDEXABLE idx,   /* excitation codebook index array for current subframe */
                                   Float *BV_BIDI_INDEXABLE gainq,   /* quantized linear gains for sub-subframes */
                                   Float *BV_BIDI_INDEXABLE b,       /* coefficient of 3-tap pitch predictor */
                                   int16_t pp,     /* pitch period (# of 8 kHz samples) */
                                   Float *BV_BIDI_INDEXABLE EE);

extern Float bv32_gaindec(Float *BV_BIDI_INDEXABLE lgq,
                          int16_t gidx,
                          Float *BV_BIDI_INDEXABLE lgpm,
                          Float *BV_BIDI_INDEXABLE prevlg,
                          Float level,
                          int16_t *BV_BIDI_INDEXABLE nclglim,
                          int16_t lctimer);

extern void bv32_gainplc(Float E,
                         Float *BV_BIDI_INDEXABLE lgeqm,
                         Float *BV_BIDI_INDEXABLE lgqm);

extern void bv32_lspdec(Float *BV_BIDI_INDEXABLE lspq,
                        int16_t *BV_BIDI_INDEXABLE lspidx,
                        Float *BV_BIDI_INDEXABLE lsppm,
                        Float *BV_BIDI_INDEXABLE lspq_last);

extern void bv32_lspplc(Float *BV_BIDI_INDEXABLE lspq,
                        Float *BV_BIDI_INDEXABLE lsppm);

extern int bv32_coarsepitch(Float *BV_BIDI_INDEXABLE xw,
                            Float *BV_BIDI_INDEXABLE xwd,
                            Float *BV_BIDI_INDEXABLE dfm,
                            int cpplast);


extern int bv32_refinepitch(Float *BV_BIDI_INDEXABLE x,
                            int cpp,
                            Float *BV_BIDI_INDEXABLE ppt);

extern int bv32_pitchtapquan(Float *BV_BIDI_INDEXABLE x,
                             int pp,
                             Float *BV_BIDI_INDEXABLE b);

extern void bv32_excquan(
        Float *BV_BIDI_INDEXABLE qv,    /* output quantized excitation signal vector */
        int16_t *BV_BIDI_INDEXABLE idx,   /* quantizer codebook index for uq[] vector */
        Float *BV_BIDI_INDEXABLE d,     /* input prediction residual signal vector */
        Float *BV_BIDI_INDEXABLE h,     /* noise feedback filter coefficient array */
        Float *BV_BIDI_INDEXABLE b,     /* coefficient of 3-tap pitch predictor */
        Float beta,   /* coefficient of weighted 3-tap pitch predictor */
        Float *BV_BIDI_INDEXABLE ltsym, /* long-term synthesis filter memory */
        Float *BV_BIDI_INDEXABLE ltnfm, /* long-term noise feedback filter memory */
        Float *BV_BIDI_INDEXABLE stnfm, /* short-term noise feedback filter memory */
        Float *BV_BIDI_INDEXABLE cb,    /* scalar quantizer codebook */
        int pp);    /* pitch period (# of 8 kHz samples) */

extern int bv32_gainquan(Float *BV_BIDI_INDEXABLE gainq,
                         Float lg,
                         Float *BV_BIDI_INDEXABLE lgpm,
                         Float *BV_BIDI_INDEXABLE prevlg,
                         Float level);

extern void bv32_lspquan(Float *BV_BIDI_INDEXABLE lspq,
                         int16_t *BV_BIDI_INDEXABLE lspidx,
                         Float *BV_BIDI_INDEXABLE lsp,
                         Float *BV_BIDI_INDEXABLE lsppm);

extern void bv32_pp3dec(int16_t idx, Float *BV_BIDI_INDEXABLE b);
