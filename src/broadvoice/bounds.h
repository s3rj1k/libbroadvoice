/*
 * broadvoice - a library for the BroadVoice 16 and 32 codecs
 *
 * bounds.h - bounds and nullability annotations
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

#if !defined(_BROADVOICE_BOUNDS_H_)
#define _BROADVOICE_BOUNDS_H_

/* Bounds and nullability annotations for Safe C (clang -fsafe-c) and other
   compilers with -fbounds-safety. They state each buffer's length so that
   accesses can be checked. With any other compiler they expand to nothing,
   so the API and ABI are unchanged. */
#if defined(__has_feature)
#if __has_feature(bounds_safety)
#define BV_BOUNDS_SAFETY 1
#endif
#endif
#if defined(BV_BOUNDS_SAFETY)
#include <ptrcheck.h>
#define BV_COUNTED_BY(n)                __counted_by(n)
#define BV_BIDI_INDEXABLE               __bidi_indexable
#define BV_NULLABLE                     _Nullable
#else
#define BV_COUNTED_BY(n)                /**/
#define BV_BIDI_INDEXABLE               /**/
#define BV_NULLABLE                     /**/
#endif
/* Ownership (Safe C only): an owner pointer must be freed or passed on */
#if defined(BV_BOUNDS_SAFETY)  &&  defined(_Owned)
#define BV_OWNED                        _Owned
#else
#define BV_OWNED                        /**/
#endif

#endif
/*- End of file ------------------------------------------------------------*/
