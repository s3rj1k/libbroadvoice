// Ported from src/bitstream.c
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
 * $Id: bitstream.c,v 1.1.1.1 2009/11/19 12:10:48 steveu Exp $
 */

/*! \file */

fn void bitstream_put(BitstreamState* s,
                      char* c,
                      uint value,
                      int bits) @export("bitstream_put")
{
    if (bits < 32)
    {
        value &= ((1U << bits) - 1U);
    }
    if (bits > 24)
    {
        /* We can't deal with this many bits in one go. Split up the operation */
        bits -= 8;
        s.bitstream = (s.bitstream << bits) | (value >> 8);
        s.residue += bits;
        while (s.residue >= 8)
        {
            s.residue -= 8;
            c[s.pos++] = (char) ((s.bitstream >> s.residue) & 0xFF);
        }
        bits = 8;
        value &= 0xFF;
    }
    s.bitstream = (s.bitstream << bits) | value;
    s.residue += bits;
    while (s.residue >= 8)
    {
        s.residue -= 8;
        c[s.pos++] = (char) ((s.bitstream >> s.residue) & 0xFF);
    }
}
/*- End of function --------------------------------------------------------*/

fn uint bitstream_get(BitstreamState* s,
                      char* c,
                      int bits) @export("bitstream_get")
{
    uint x;

    if (bits > 24)
    {
        /* We can't deal with this many bits in one go. Split up the operation */
        while (s.residue < 24)
        {
            s.bitstream = (s.bitstream << 8) | ((uint) c[s.pos++]);
            s.residue += 8;
        }
        s.residue -= 24;
        bits -= 24;
        x = ((s.bitstream >> s.residue) & 0xFFFFFF) << bits;
        while (s.residue < bits)
        {
            s.bitstream = (s.bitstream << 8) | ((uint) c[s.pos++]);
            s.residue += 8;
        }
        s.residue -= bits;
        x |= (s.bitstream >> s.residue) & ((1U << bits) - 1U);
    }
    else
    {
        while (s.residue < bits)
        {
            s.bitstream = (s.bitstream << 8) | ((uint) c[s.pos++]);
            s.residue += 8;
        }
        s.residue -= bits;
        x = (s.bitstream >> s.residue) & ((1U << bits) - 1U);
    }
    return x;
}
/*- End of function --------------------------------------------------------*/

fn void bitstream_flush(BitstreamState* s, char* c) @export("bitstream_flush")
{
    if (s.residue > 0)
    {
        c[s.pos++] = (char) ((s.bitstream << (8 - s.residue)) & 0xFF);
        s.residue = 0;
    }
}
/*- End of function --------------------------------------------------------*/

fn BitstreamState* bitstream_init(BitstreamState* s) @export("bitstream_init")
{
    if (s == null)
    {
        return null;
    }
    s.bitstream = 0;
    s.residue = 0;
    s.pos = 0;
    return s;
}
/*- End of function --------------------------------------------------------*/
/*- End of file ------------------------------------------------------------*/
