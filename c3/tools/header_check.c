/*
 * broadvoice - a library for the BroadVoice 16 and 32 codecs
 *
 * header_check.c - the public C header must agree with the C3 library
 *
 * Compiled, not run, by "make abi". It includes the header c3c itself
 * generates for the C3 library (generated.h) and then the public header
 * that tools/gen_headers.c3 generates (copied to public.h without "const":
 * C3 has no const pointees). Any public function whose parameter or return
 * types differ from the C3 export is a conflicting declaration, and the
 * compiler rejects it: an independent check of gen_headers' type mapping.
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

#include <stdint.h>

/* The C3 state structs under the public names: the struct tags of the
   public header, and its typedef names (a repeated identical typedef is
   valid C11). */
#define broadvoice_bv16__Encoder__  bv16_encode_state_s
#define broadvoice_bv16__Decoder__  bv16_decode_state_s
#define broadvoice_bv32__Encoder__  bv32_encode_state_s
#define broadvoice_bv32__Decoder__  bv32_decode_state_s
#define broadvoice_bv16__Encoder    bv16_encode_state_t
#define broadvoice_bv16__Decoder    bv16_decode_state_t
#define broadvoice_bv32__Encoder    bv32_encode_state_t
#define broadvoice_bv32__Decoder    bv32_decode_state_t

#include "generated.h"
#include "public.h"

