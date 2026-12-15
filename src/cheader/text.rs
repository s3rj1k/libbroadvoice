//! The fixed text of the C headers: their comment blocks (license and
//! authors) and the parts no Rust declaration describes. Taken from the
//! hand-written headers in include/, which the generated ones must equal.

/// broadvoice/broadvoice.h: the comment block
pub(super) const PUBLIC_HEAD: &str = r#"/*
 * broadvoice - a library for the BroadVoice 16 and 32 codecs
 *
 * broadvoice.h -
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
 * $Id: broadvoice.h,v 1.1.1.1 2009/11/19 12:10:48 steveu Exp $
 */
"#;

/// broadvoice/broadvoice.h: the BV_DECLARE macros
pub(super) const PUBLIC_DECLARE: &str = r#"#if defined(_M_IX86)  ||  defined(_M_X64)
#if defined(BROADVOICE_EXPORTS)
#define BV_DECLARE(type)                __declspec(dllexport) type __stdcall
#define BV_DECLARE_NONSTD(type)          __declspec(dllexport) type __cdecl
#define BV_DECLARE_DATA                 __declspec(dllexport)
#else
#define BV_DECLARE(type)                __declspec(dllimport) type __stdcall
#define BV_DECLARE_NONSTD(type)         __declspec(dllimport) type __cdecl
#define BV_DECLARE_DATA                 __declspec(dllimport)
#endif
#elif defined(BROADVOICE_USE_EXPORT_CAPABILITY)  &&  (defined(__GNUC__)  ||  defined(__SUNCC__))
#define BV_DECLARE(type)                __attribute__((visibility("default"))) type
#define BV_DECLARE_NONSTD(type)         __attribute__((visibility("default"))) type
#define BV_DECLARE_DATA                 __attribute__((visibility("default")))
#else
#define BV_DECLARE(type)                /**/ type
#define BV_DECLARE_NONSTD(type)         /**/ type
#define BV_DECLARE_DATA                 /**/
#endif
"#;

/// broadvoice/private/broadvoice.h: the comment block
pub(super) const PRIVATE_HEAD: &str = r#"/*
 * broadvoice - a library for the BroadVoice 16 and 32 codecs
 *
 * broadvoice.h - The head guy amongst the headers
 *
 * Written by Steve Underwood <steveu@coppice.org>
 *
 * Copyright (C) 2009 Steve Underwood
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
 * $Id: broadvoice.h,v 1.1.1.1 2009/11/19 12:10:48 steveu Exp $
 */
"#;

/// broadvoice.h: the comment block
pub(super) const UMBRELLA_HEAD: &str = r#"/*
 * broadvoice - a library for the BroadVoice 16 and 32 codecs
 *
 * broadvoice.h - The head guy amongst the headers
 *
 * Written by Steve Underwood <steveu@coppice.org>
 *
 * Copyright (C) 2009 Steve Underwood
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
 * $Id: broadvoice.h.in,v 1.1.1.1 2009/11/19 12:10:48 steveu Exp $
 */
"#;

/// broadvoice/version.h: the comment block
pub(super) const VERSION_HEAD: &str = r#"/*
 * broadvoice - a library for the BroadVoice 16 and 32 codecs
 *
 * version.h.in - A tag file, so the exact installed revision can be assertained.
 *
 * Written by Steve Underwood <steveu@coppice.org>
 *
 * Copyright (C) 2009 Steve Underwood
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
 * $Id: version.h.in,v 1.1.1.1 2009/11/19 12:10:48 steveu Exp $
 */
"#;

/// broadvoice/bounds.h: all of it (annotation macros only)
pub(super) const BOUNDS: &str = r#"/*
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
"#;

/// The last line of every header
pub(super) const END: &str = r#"/*- End of file ------------------------------------------------------------*/
"#;
