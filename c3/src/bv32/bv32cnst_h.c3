// Ported from src/floating/bv32/bv32cnst.h
module broadvoice::bv32;
/*
 * broadvoice - a library for the BroadVoice 16 and 32 codecs
 *
 * bv32cnst.h - 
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
 * $Id: bv32cnst.h,v 1.1.1.1 2009/11/19 12:10:48 steveu Exp $
 */

/* ----- Basic Codec Parameters ----- */
const SF = 16; /* input Sampling Frequency (in kHz) */
const FRSZ = 80; /* the FRame SiZe */
const MAXPP = 265; /* MAXimum Pitch Period */
const MINPP = 10; /* Half of MINimum Pitch Period */
const NSF = 2; /* number of subframes per frame */
const PWSZ = 240; /* Pitch analysis Window SiZe for 8kHz lowband */
const SFRSZ = 40; /* SubFrame SiZe: FRSZ/NSF */
const WINSZ = 160; /* Half of LPC analysis WINdow SiZe	*/
const MAXPP1 = (MAXPP+1); /* Half of MAXimum Pitch Period + 1a */

/* NFC VQ coding parameters */
const VDIM = 4; /* excitation vector dimension */
const CBSZ = 32; /* codebook size */
const PPCBSZ = 32;
const LGPORDER = 16; /* Log-Gain Predictor OODER */
const LGPECBSZ = 32; /* Log-Gain Prediction Error CodeBook SiZe */
const LSPPORDER = 8; /* LSP MA Predictor ORDER */
const LSPECBSZ1 = 128; /* codebook size of 1st-stage LSP VQ */
const SVD1 = 3; /* split VQ dimension 1 */
const LSPECBSZ21 = 32; /* codebook size of 2nd-stage LSP split VQ */
const SVD2 = 5; /* split VQ dimension 2 */
const LSPECBSZ22 = 32; /* codebook size of 2nd stage LSP split VQ */

const NVPSF = (FRSZ/VDIM);
const NVPSSF = (SFRSZ/VDIM);

/* Packetloss Concealment */
const SCPLCGMIN = 0.1;
const SCPLCGMAX = 0.9;
const PEPLCGMIN = 0.5;
const PEPLCGMAX = 0.9;
const SCPLCG_B = ((SCPLCGMIN - SCPLCGMAX)/(PEPLCGMAX - PEPLCGMIN));
const SCPLCG_A = (SCPLCGMIN - SCPLCG_B*PEPLCGMAX);
const HOLDPLCG = 8;
const ATTNPLCG = 50;
const ATTNFACPLCG = (1.0/(Float)ATTNPLCG);

/* Pre-emphasis filter coefficients */
const PEAPFC = 0.75;
const PEAZFC = 0.5;

const INVSFRSZ = (1.0/(Float)SFRSZ);
const FECNSF = 2; /* number of FEC subframes per frame */

const MINLG = (-2.0); /* minimum log-gain */
const TMINLG = 0.25; /* minimum linear gain */
const GPO = 16; /* order of MA prediction */

/* Level Estimation */
const ESTL_ALPHA = (8191.0/8192.0);
const ESTL_BETA = (1023.0/1024.0);
const ESTL_BETA1 = (1.0 - ESTL_BETA);
const ESTL_A = (511.0/512.0);
const ESTL_A1 = (1 - ESTL_A);
const ESTL_TH = 0.2;

/* Log-Gain Limitation */
const LGLB = (-24); /* Log-Gain Lower Bound */
const GCLB = (-8); /* Log-Gain Change Lower Bound */
const NGB = 18; /* Number of Gain Bins */
const NGCB = 11; /* Number of Gain Change Bins */
const MINE = (-2.0);

const PFO = 1; /* preemphasis filter order */

const LTMOFF = MAXPP1; /* Long-Term filter Memory OFFset */

/* Parameters related to the gain decoder trap */
const NCLGLIM_TRAPPED = 50; /* 0.125 sec */
const LEVEL_CONVERGENCE_TIME = 100; /* 0.25 sec */

/* front-end highpass filter */
const HPO = 2; /* High-pass filter order */

/* LPC weighting filter */
const LTWFL = 0.5;

/* Minimum gain threshold */
const TMINE = (SFRSZ*0.25);

/* coarse pitch search */
const CPP_QVALUE = 3;
const CPP_SCALE = (1<<CPP_QVALUE);

/* ------ Decimation Parameters ----- */
const DECF = 8; /* DECimation Factor for coarse pitch period search   */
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

/* coarse pitch */
const MPTH4 = 0.3; /* value to use for MPTH[] with index >= 4 */
const DEVTH = 0.25; /* pitch period DEViation THreshold 	*/
const TH1 = 0.73; /* first threshold for cor*cor/energy 	*/
const TH2 = 0.4; /* second threshold for cor*cor/energy 	*/
const LPTH1 = 0.78; /* Last Pitch cor*cor/energy THreshold 1 */
const LPTH2 = 0.43; /* Last Pitch cor*cor/energy THreshold 2 */
const MPDTH = 0.06; /* Multiple Pitch Deviation THreshold */
const SMDTH = 0.095; /* Sub-Multiple pitch Deviation THreshold */
const SMDTH1 = (1.0 - SMDTH);
const SMDTH2 = (1.0 + SMDTH);
const MPR1 = (1.0 - MPDTH); /* Multiple Pitch Range lower threshold */
const MPR2 = (1.0 + MPDTH); /* Multiple Pitch Range upper threshold */
const MAX_NPEAKS = 7;

/* buffer offset and length */
const XOFF = MAXPP1; /* offset for x() frame      */
const LX = (XOFF+FRSZ); /* Length of x() buffer      */

