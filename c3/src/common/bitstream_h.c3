// Ported from src/bitstream.h
module broadvoice;
/*
 * broadvoice - a library for the BroadVoice 16 and 32 codecs
 *
 * bitstream.c - 
 *
 * Copyright 2009 by Steve Underwood <steveu@coppice.org>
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
 * $Id: bitstream.h,v 1.1.1.1 2009/11/19 12:10:48 steveu Exp $
 */

/*! Bitstream handler state */
struct BitstreamState
{
    uint bitstream; /*! The bit stream. */
    int residue; /*! The residual bits in bitstream. */
    int pos; /*! The number of bytes written to or read from the buffer so far. */
}

/*- End of file ------------------------------------------------------------*/
