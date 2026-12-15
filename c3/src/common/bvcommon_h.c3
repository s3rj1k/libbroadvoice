// Ported from src/floating/common/bvcommon.h
module broadvoice;
/*
 * broadvoice - a library for the BroadVoice 16 and 32 codecs
 *
 * bvcommon.h -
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
 * $Id: bvcommon.h,v 1.1.1.1 2009/11/19 12:10:48 steveu Exp $
 */

/* ----- Basic Codec Parameters ----- */
const LPCO = 8; /* LPC Order  */
const NGRD = 60; /* LPC to LSP Conversion */

const LSPMIN = 0.00150; /* minimum LSP frequency,      6/12 Hz for BV16/BV32 */
const LSPMAX = 0.99775; /* maximum LSP frequency, 3991/7982 Hz for BV16/BV32 */
const DLSPMIN = 0.01250; /* minimum LSP spacing,      50/100 Hz for BV16/BV32 */
const STBLDIM = 3; /* dimension of stability enforcement */

/* Function Prototypes */

/* LPC to LSP Conversion */

/* LPC bandwidth expansion */

/* LPC WEIGHTING FILTER */

