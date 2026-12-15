// Ported from src/floating/bv16/bv16cnst.h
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
  bv16cnst.h : BV16 constants

  $Log: bv16cnst.h,v $
  Revision 1.1.1.1  2009/11/19 12:10:48  steveu
  Start from Broadcom's code

  Revision 1.1.1.1  2009/11/17 14:06:02  steveu
  start

******************************************************************************/

/* ----- Basic Codec Parameters ----- */
const FRSZ = 40; /* frame size */
const WINSZ = 160; /* lpc analysis WINdow SiZe  */
const MAXPP = 137; /* MAXimum Pitch Period         		  */
const MINPP = 10; /* MINimum Pitch Period          		  */
const PWSZ = 120; /* Pitch analysis Window SiZe   */
const MAXPP1 = (MAXPP+1); /* MAXimum Pitch Period + 1  	  */

/* Quantization parameters */
const VDIM = 4; /* excitation vector dimension */
const CBSZ = 16; /* excitation codebook size */
const PPCBSZ = 32; /* pitch predictor codebook size */
const LGPORDER = 8; /* Log-Gain Predictor OODER */
const LGPECBSZ = 16; /* Log-Gain Prediction Error CodeBook SiZe */
const LSPPORDER = 8; /* LSP MA Predictor ORDER */
const LSPECBSZ1 = 128; /* codebook size of 1st-stage LSP VQ */
const LSPECBSZ2 = 64; /* codebook size of 2nd-stage LSP VQ; 1-bit for sign */

const INVFRSZ = (1.0/(Float)FRSZ);

/* Excitation gain quantization */
const LGMEAN = 11.45752; /* log2-gain mean               */
const GPO = 8; /* order of MA prediction       */
const NG = 18; /* number of relative gain bins */
const GLB = (-24.0); /* lower relative gain bound    */
const NGC = 12; /* number of gain change bins   */
const GCLB = (-8.0); /* lower gain change bound      */
const MINLG = 0.0; /* minimum log-gain             */
const TMINLG = 1.0; /* minimum linear gain          */
const LGCBSZ = 16; /* size of codebook             */

/* Definitions for periodicity to gain scaling mapping */
const SCPLCGMIN = 0.1;
const SCPLCGMAX = 0.9;
const PEPLCGMIN = 0.5;
const PEPLCGMAX = 0.9;
const SCPLCG_B = ((SCPLCGMIN-SCPLCGMAX)/(PEPLCGMAX-PEPLCGMIN));
const SCPLCG_A = (SCPLCGMIN-SCPLCG_B*PEPLCGMAX);
const HOLDPLCG = 8;
const ATTNPLCG = 50;
const ATTNFACPLCG = (1.0/(Float)ATTNPLCG);

/* Level Estimation */
const ESTL_ALPHA = (4095.0/4096.0);
const ESTL_ALPHA1 = (255.0/256.0);
const ESTL_BETA = (511.0/512.0);
const ESTL_BETA1 = (1.0-ESTL_BETA);
const ESTL_A = (255.0/256);
const ESTL_A1 = (1-ESTL_A);
const ESTL_TH = 0.2;
const NFDM = 100; /* Max number of frames with fast decay of Lmin */

/* Log-Gain Limitation */
const LGLB = (-24); /* Relative (to input level) Log-Gain Lower Bound */
const LGCLB = (-8); /* Log-Gain Change Lower Bound */
const NGB = 18; /* Number of Gain Bins */
const NGCB = 12; /* Number of Gain Change Bins */

/* Buffer offsets and sizes */
const XOFF = MAXPP1; /* offset for x() frame      */
const LX = (XOFF+FRSZ); /* Length of x() buffer      */
const XQOFF = (MAXPP1); /* xq() offset before current subframe */
const LXQ = (XQOFF+FRSZ); /* Length of xq() buffer */
const LTMOFF = (MAXPP1); /* Long-Term filter Memory OFFset */

/* Long-term postfilter */
const DPPQNS = 4; /* Delta pitch period for search             */
const NINT = 20; /* length of filter interpolation            */
const ATHLD1 = 0.55; /* threshold on normalized pitch correlation */
const ATHLD2 = 0.80; /* threshold on normalized pitch correlation */
const SCLTPF = 0.3; /* scaling of LTPF coefficient               */

/* coarse pitch search */
const CPP_QVALUE = 2;
const CPP_SCALE = (1<<CPP_QVALUE);
const MAX_NPEAKS = 7;
const MPTH4 = 0.3; /* value to use for MPTH[] with index >= 4 */
const DEVTH = 0.25; /* pitch period DEViation THreshold 	*/
const TH1 = 0.73; /* first threshold for cor*cor/energy 	*/
const TH2 = 0.4; /* second threshold for cor*cor/energy 	*/
const LPTH1 = 0.79; /* Last Pitch cor*cor/energy THreshold 1 */
const LPTH2 = 0.43; /* Last Pitch cor*cor/energy THreshold 2 */
const MPDTH = 0.065; /* Multiple Pitch Deviation THreshold */
const SMDTH = 0.095; /* Sub-Multiple pitch Deviation THreshold */
const SMDTH1 = (1.0-SMDTH);
const SMDTH2 = (1.0+SMDTH);
const MPR1 = (1.0-MPDTH); /* Multiple Pitch Range lower threshold */
const MPR2 = (1.0+MPDTH); /* Multiple Pitch Range upper threshold */

/* Decimation parameters */
const DECF = 4; /* DECimation Factor for coarse pitch period search   */
const FRSZD = (FRSZ/DECF); /* FRame SiZe in DECF:1 lowband domain        */
const MAXPPD = (MAXPP/DECF); /* MAX Pitch in DECF:1, if MAXPP!=4n, ceil()  */
const MINPPD = ((int) (MINPP/DECF)); /* MINimum Pitch Period in DECF:1     */
const PWSZD = (PWSZ/DECF); /* Pitch ana. Window SiZe in DECF:1 domain    */
const DFO = 4;
const MAXPPD1 = (MAXPPD + 1);
const LXD = (MAXPPD1 + PWSZD);
const XDOFF = (LXD - FRSZD);
const HMAXPPD = (MAXPPD/2);
const M1 = (MINPPD - 1);
const M2 = MAXPPD1;
const HDECF = (DECF/2);
const INVDECF = (1.0f/(float)(DECF)); /* INVerse of DECF (decimation factor) */

/* Front-end 150 Hz highpass filter */
const HPO = 2; /* High-pass filter order */

/* LPC weighting filter */
const LTWFL = 0.5;

/* pole-zero NFC shaping filter */
const NSTORDER = 8;

