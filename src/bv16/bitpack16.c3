// Ported from src/bitpack16.c
module broadvoice::bv16;
/*
 * broadvoice - a library for the BroadVoice 16 and 32 codecs
 *
 * bitpack16.c - 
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
 */

//  Bit allocation of a BV16 frame (80 bits):
//      2 LSP indices (7, 7), pitch lag (7), pitch gain (5), excitation
//      log-gain (4), 10 excitation vector indices (5 each)

<*
 Pack the frame parameters into out. Returns the number of bytes written.
 @require out.len >= BYTES_PER_FRAME
*>
fn usz BitStream.pack(&self, char[] out)
{
    BitstreamState bs;
    bs.init();
    bs.put(out, (uint)self.lspidx[0], 7);
    bs.put(out, (uint)self.lspidx[1], 7);
    bs.put(out, (uint)self.ppidx, 7);
    bs.put(out, (uint)self.bqidx, 5);
    bs.put(out, (uint)self.gidx, 4);
    foreach (q : self.qvidx) bs.put(out, (uint)q, 5);
    bs.flush(out);
    return (usz)bs.pos;
}

<*
 Unpack the frame parameters from in.
 @require in.len >= BYTES_PER_FRAME
*>
fn void BitStream.unpack(&self, char[] in)
{
    BitstreamState bs;
    bs.init();
    self.lspidx[0] = (short)bs.get(in, 7);
    self.lspidx[1] = (short)bs.get(in, 7);
    self.ppidx = (short)bs.get(in, 7);
    self.bqidx = (short)bs.get(in, 5);
    self.gidx = (short)bs.get(in, 4);
    foreach (&q : self.qvidx) *q = (short)bs.get(in, 5);
}
