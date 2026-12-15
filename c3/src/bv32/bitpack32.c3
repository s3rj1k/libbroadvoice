// Ported from src/bitpack32.c
module broadvoice::bv32;
/*
 * broadvoice - a library for the BroadVoice 16 and 32 codecs
 *
 * bitpack32.c - 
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

//  Bit allocation of a BV32 frame (160 bits):
//      3 LSP indices (7, 5, 5), pitch lag (8), pitch gain (5), 2 excitation
//      log-gains (5, 5), 20 excitation vector indices (6 each)

<*
 Pack the frame parameters into out. Returns the number of bytes written.
 @require out.len >= BYTES_PER_FRAME
*>
fn usz BitStream.pack(&self, char[] out)
{
    BitstreamState bs;
    bs.init();
    bs.put(out, (uint)self.lspidx[0], 7);
    bs.put(out, (uint)self.lspidx[1], 5);
    bs.put(out, (uint)self.lspidx[2], 5);
    bs.put(out, (uint)self.ppidx, 8);
    bs.put(out, (uint)self.bqidx, 5);
    bs.put(out, (uint)self.gidx[0], 5);
    bs.put(out, (uint)self.gidx[1], 5);
    foreach (q : self.qvidx) bs.put(out, (uint)q, 6);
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
    self.lspidx[1] = (short)bs.get(in, 5);
    self.lspidx[2] = (short)bs.get(in, 5);
    self.ppidx = (short)bs.get(in, 8);
    self.bqidx = (short)bs.get(in, 5);
    self.gidx[0] = (short)bs.get(in, 5);
    self.gidx[1] = (short)bs.get(in, 5);
    foreach (&q : self.qvidx) *q = (short)bs.get(in, 6);
}
