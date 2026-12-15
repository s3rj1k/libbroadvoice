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

/*! \file */

/*
 *  The following is the bit table within the bit structure for
 *  BroadVoice32
 *
 *  int16_t  bit_table[] =
 *  {
 *      7, 5, 5,                      // LSP
 *      8,                            // Pitch Lag
 *      5,                            // Pitch Gain
 *      5, 5,                         // Excitation Vector Log-Gain
 *      6, 6, 6, 6, 6, 6, 6, 6, 6, 6, // Excitation Vector 1st subframe
 *      6, 6, 6, 6, 6, 6, 6, 6, 6, 6  // Excitation Vector 2nd subframe
 *  };
 */

fn int bv32_bitpack(char* packedStream, Bv32BitStream* bitStruct) @export("bv32_bitpack")
{
    BitstreamState bs;
    int i;

    bitstream_init(&bs);
    bitstream_put(&bs, packedStream, (uint) bitStruct.lspidx[0], 7);
    bitstream_put(&bs, packedStream, (uint) bitStruct.lspidx[1], 5);
    bitstream_put(&bs, packedStream, (uint) bitStruct.lspidx[2], 5);
    bitstream_put(&bs, packedStream, (uint) bitStruct.ppidx, 8);
    bitstream_put(&bs, packedStream, (uint) bitStruct.bqidx, 5);
    bitstream_put(&bs, packedStream, (uint) bitStruct.gidx[0], 5);
    bitstream_put(&bs, packedStream, (uint) bitStruct.gidx[1], 5);
    for (i = 0;  i < 20;  i++)
    {
        bitstream_put(&bs, packedStream, (uint) bitStruct.qvidx[i], 6);
    }
    bitstream_flush(&bs, packedStream);
    return bs.pos;
}

fn void bv32_bitunpack(char* packedStream, Bv32BitStream* bitStruct) @export("bv32_bitunpack")
{
    BitstreamState bs;
    int i;

    bitstream_init(&bs);

    bitStruct.lspidx[0] = (short) bitstream_get(&bs, packedStream, 7);
    bitStruct.lspidx[1] = (short) bitstream_get(&bs, packedStream, 5);
    bitStruct.lspidx[2] = (short) bitstream_get(&bs, packedStream, 5);

    bitStruct.ppidx = (short) bitstream_get(&bs, packedStream, 8);
    bitStruct.bqidx = (short) bitstream_get(&bs, packedStream, 5);
    bitStruct.gidx[0] = (short) bitstream_get(&bs, packedStream, 5);
    bitStruct.gidx[1] = (short) bitstream_get(&bs, packedStream, 5);

    for (i = 0;  i < 20;  i++)
    {
        bitStruct.qvidx[i] = (short) bitstream_get(&bs, packedStream, 6);
    }
}
