// Ported from src/floating/common/utility.c
module broadvoice;
/*
 * broadvoice - a library for the BroadVoice 16 and 32 codecs
 *
 * utility.c -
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
 * $Id: utility.c,v 1.1.1.1 2009/11/19 12:10:48 steveu Exp $
 */

<*
 Convert to 16-bit samples, rounding to nearest and saturating.
 @require s.len == f.len
*>
fn void f2s(short[] s, Float[] f)
{
    foreach (i, t : f)
    {
        // rounding
        if (t >= 0)
        {
            t += 0.5;
        }
        else
        {
            t -= 0.5;
        }
        if (t > 32767.0)
        {
            s[i] = 32767;
        }
        else if (t < -32768.0)
        {
            s[i] = -32768;
        }
        else
        {
            s[i] = (short)t;
        }
    }
}
