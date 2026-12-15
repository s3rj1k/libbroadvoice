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

/*! \file */

/*
 *  The following is the bit table within the bit structure for
 *  BroadVoice16
 *
 *  int16_t  bit_table[] =
 *  {
 *        7, 7,                           // LSP
 *        7,                              // Pitch Lag
 *        5,                              // Pitch Gain
 *        4,                              // Excitation Vector Log-Gain
 *        5, 5, 5, 5, 5, 5, 5, 5, 5, 5    // Excitation Vector
 *  };
 */

fn int bv16_bitpack(char* packedStream, Bv16BitStream* bitStruct) @export("bv16_bitpack")
{
    BitstreamState bs;
    int i;

    bitstream_init(&bs);
    bitstream_put(&bs, packedStream, (uint) bitStruct.lspidx[0], 7);
    bitstream_put(&bs, packedStream, (uint) bitStruct.lspidx[1], 7);
    bitstream_put(&bs, packedStream, (uint) bitStruct.ppidx, 7);
    bitstream_put(&bs, packedStream, (uint) bitStruct.bqidx, 5);
    bitstream_put(&bs, packedStream, (uint) bitStruct.gidx, 4);
    
    for (i = 0;  i < 10;  i++)
    {
        bitstream_put(&bs, packedStream, (uint) bitStruct.qvidx[i], 5);
    }
    bitstream_flush(&bs, packedStream);
    return bs.pos;
}

fn void bv16_bitunpack(char* packedStream, Bv16BitStream* bitStruct) @export("bv16_bitunpack")
{
    BitstreamState bs;
    int i;

    bitstream_init(&bs);

    bitStruct.lspidx[0] = (short) bitstream_get(&bs, packedStream, 7);
    bitStruct.lspidx[1] = (short) bitstream_get(&bs, packedStream, 7);
    bitStruct.ppidx = (short) bitstream_get(&bs, packedStream, 7);
    bitStruct.bqidx = (short) bitstream_get(&bs, packedStream, 5);
    bitStruct.gidx = (short) bitstream_get(&bs, packedStream, 4);

    for (i = 0;  i < 10;  i++)
    {
        bitStruct.qvidx[i] = (short) bitstream_get(&bs, packedStream, 5);
    }
}
