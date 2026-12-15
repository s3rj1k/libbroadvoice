// broadvoice - a library for the BroadVoice 16 and 32 codecs
//
// g192.c3 - ITU-T G.192 and packed bitstream files
//
// This program is free software; you can redistribute it and/or modify
// it under the terms of the GNU Lesser General Public License version 2.1,
// as published by the Free Software Foundation.
//
// This program is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
// GNU Lesser General Public License for more details.
//
// You should have received a copy of the GNU Lesser General Public
// License along with this program; if not, write to the Free Software
// Foundation, Inc., 675 Mass Ave, Cambridge, MA 02139, USA.

<*
 A G.192 frame is a sync word (0x6B21, or 0x6B20 for an erased frame), the
 number of bits, then one 16-bit word per bit (0x7F zero, 0x81 one), all
 native-endian. A packed frame is just the bytes.
*>
module g192;
import std::io;

enum Format
{
    PACKED,
    G192,
}

const short FRAME_ERASURE = 0x6B20;
const short FRAME_SYNC_1 = 0x6B21;
const short FRAME_SYNC_15 = 0x6B2F;
const short HARD_ZERO = 0x7F;
const short HARD_ONE = 0x81;

const int MAX_BITS = 8 * 20;

<*
 Write one frame of bits (a whole number of bytes from data).
 @require bits > 0 && bits <= MAX_BITS && data.len * 8 >= bits
*>
fn void? write(File* f, char[] data, int bits, Format format)
{
    int bytes = (bits + 7) / 8;
    if (format == PACKED)
    {
        f.write(data[:bytes])!;
        return;
    }
    short[2 + MAX_BITS + 7] words @noinit;
    int j = 0;
    words[j++] = FRAME_SYNC_1;
    words[j++] = (short)bits;
    foreach (c : data[:bytes])
    {
        for (int bit = 7; bit >= 0; bit--) words[j++] = ((c >> bit) & 1) != 0 ? HARD_ONE : HARD_ZERO;
    }
    f.write(((char*)&words)[:(usz)(bits + 2) * short::size])!;
}

<*
 Write a G.192 erased frame of the given size.
 @require bits > 0 && bits <= MAX_BITS
*>
fn void? write_erasure(File* f, int bits)
{
    short[2 + MAX_BITS] words @noinit;
    words[0] = FRAME_ERASURE;
    words[1] = (short)bits;
    words[2 : bits] = HARD_ZERO;
    f.write(((char*)&words)[:(usz)(bits + 2) * short::size])!;
}

<*
 Read up to `bits` bits of one frame into data. Returns the number of bits
 read, or -1 at the end of a G.192 file. *frame_error is set for an erased
 frame, a bad sync word, an oversized or truncated frame, or bad bit words.
 @require bits > 0 && bits <= MAX_BITS && data.len * 8 >= bits
*>
fn int? read(File* f, char[] data, bool* frame_error, int bits, Format format)
{
    *frame_error = false;
    if (format == PACKED) return (int)read_fully(f, data[:bits / 8])! * 8;

    short[2 + MAX_BITS] words @noinit;
    if (read_words(f, words[:2])! < 2) return -1;
    if (words[0] < FRAME_ERASURE || words[0] > FRAME_SYNC_15)
    {
        *frame_error = true;
        return 0;
    }
    bool erased = words[0] == FRAME_ERASURE;
    int len = words[1];
    if (len > bits)
    {
        *frame_error = true;
        return 0;
    }
    int n = (int)read_words(f, words[:len])!;
    if (n != len)
    {
        *frame_error = true;
        return n;
    }
    for (int i = 0; i < n / 8; i++)
    {
        char packed = 0;
        for (int bit = 7; bit >= 0; bit--)
        {
            short w = words[i * 8 + 7 - bit];
            if (w >= 0x81 && w <= 0xFF)
            {
                packed |= (char)(1 << bit);
            }
            else if (w < 0 || w > 0x7F)
            {
                *frame_error = true;        // neither a zero nor a one
            }
        }
        data[i] = packed;
    }
    if (erased) *frame_error = true;
    return n;
}

<*
 Read whole 16-bit words; an odd trailing byte is consumed but not counted.
*>
fn usz? read_words(File* f, short[] words) @private
{
    return read_fully(f, ((char*)words.ptr)[:words.len * short::size])! / short::size;
}

fn usz? read_fully(File* f, char[] buf) @private
{
    usz total = 0;
    while (total < buf.len)
    {
        usz n = (usz)f.read(buf[total..])!;
        if (n == 0) break;
        total += n;
    }
    return total;
}
