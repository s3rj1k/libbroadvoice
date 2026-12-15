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

fn void BitstreamState.init(&self)
{
    *self = {};
}

<*
 Append the low bits of value, most significant bit first.
 @require bits > 0 && bits <= 32
*>
fn void BitstreamState.put(&self, char[] buf, uint value, int bits)
{
    if (bits < 32) value &= (1U << bits) - 1U;
    if (bits > 24)
    {
        // more than fits in one go: split the operation
        bits -= 8;
        self.bitstream = (self.bitstream << bits) | (value >> 8);
        self.residue += bits;
        while (self.residue >= 8)
        {
            self.residue -= 8;
            buf[self.pos++] = (char)((self.bitstream >> self.residue) & 0xFF);
        }
        bits = 8;
        value &= 0xFF;
    }
    self.bitstream = (self.bitstream << bits) | value;
    self.residue += bits;
    while (self.residue >= 8)
    {
        self.residue -= 8;
        buf[self.pos++] = (char)((self.bitstream >> self.residue) & 0xFF);
    }
}

<*
 Read the next field of the given width.
 @require bits > 0 && bits <= 32
*>
fn uint BitstreamState.get(&self, char[] buf, int bits)
{
    if (bits > 24)
    {
        // more than fits in one go: split the operation
        while (self.residue < 24)
        {
            self.bitstream = (self.bitstream << 8) | (uint)buf[self.pos++];
            self.residue += 8;
        }
        self.residue -= 24;
        bits -= 24;
        uint x = ((self.bitstream >> self.residue) & 0xFFFFFF) << bits;
        while (self.residue < bits)
        {
            self.bitstream = (self.bitstream << 8) | (uint)buf[self.pos++];
            self.residue += 8;
        }
        self.residue -= bits;
        return x | ((self.bitstream >> self.residue) & ((1U << bits) - 1U));
    }
    while (self.residue < bits)
    {
        self.bitstream = (self.bitstream << 8) | (uint)buf[self.pos++];
        self.residue += 8;
    }
    self.residue -= bits;
    return (self.bitstream >> self.residue) & ((1U << bits) - 1U);
}

<*
 Write out a partial last byte, padded with zero bits.
*>
fn void BitstreamState.flush(&self, char[] buf)
{
    if (self.residue > 0)
    {
        buf[self.pos++] = (char)((self.bitstream << (8 - self.residue)) & 0xFF);
        self.residue = 0;
    }
}
