// broadvoice - a library for the BroadVoice 16 and 32 codecs
//
// gen_headers.c3 - write the C headers from the C3 library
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

// Built with the library sources, it writes on stdout:
//
//   gen_headers public    broadvoice/broadvoice.h, the public API
//   gen_headers private   broadvoice/private/broadvoice.h, the state structs
//   gen_headers check     a C file of _Static_asserts: the C compiler's layout
//                         of the generated structs is the C3 layout, and
//                         each c_len macro is the array's length
//
// Prototypes and structs come from compile-time reflection of the C3
// declarations, so they cannot drift from the library. What C3 does not
// express is given by @tag attributes on the declarations:
//
//   struct    c_struct "name"         C struct tag
//             c_typedef "name"        C typedef name (used for pointers to it)
//   member    c_name "name"           C name, if not the C3 name
//             c_len "expression"      array length as private header macros
//   function  c_doc "text"            doc comment ("\n" separates lines)
//             c_returns_owned true    BV_OWNED on the returned pointer
//             c_returns_nullable true BV_NULLABLE on the returned pointer
//   parameter c_const true            const pointee
//             c_owned true            BV_OWNED
//             c_nullable true         BV_NULLABLE
//             c_counted_by "n"        BV_COUNTED_BY(n)
//
// The C name of a function is its @export name. Only the lists below (the
// functions, structs and macros to declare) are written here by hand.
module gen_headers;

import std::io;
import broadvoice;
import broadvoice::bv16;
import broadvoice::bv32;

const String LICENSE = `/*
 * broadvoice - a library for the BroadVoice 16 and 32 codecs
 *
 * %s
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
 * Generated from the C3 library by c3/tools/gen_headers.c3: do not edit.
 */
`;

// ---- C spelling of C3 types ----------------------------------------------

// The C name of a non-pointer type: integers with their exact C width, Float
// (double) as the private header's Float, state structs by their typedef.
macro String @c_type($Type) @const
{
    $switch $Type:
        $case void: return "void";
        $case char: return "uint8_t";
        $case short: return "int16_t";
        $case int: return "int";
        $case uint: return "uint32_t";
        $case double: return "Float";
        $default:
            $assert $Type::kind == STRUCT &&& $Type::has_tag("c_typedef") : "no C spelling for this type";
            return $Type::get_tag("c_typedef");
    $endswitch
}

// "type *ANNOTATIONS" for a pointer, "type" otherwise. $annotations is
// " BV_OWNED BV_NULLABLE"-style text (leading space) or "".
macro String @c_decl($type, String $annotations, bool $is_const) @const
{
    $if $type.kind == POINTER:
        return ($is_const ??? "const " : "") +++ @c_type($Typefrom($type.inner)) +++ " *"
               +++ ($annotations == "" ??? "" : $annotations[1..] +++ " ");
    $else
        return @c_type($Typefrom($type)) +++ " ";
    $endif
}

macro String @tag_flag($decl, String $tag, String $text) @const
{
    $if $decl.has_tag($tag):
        return " " +++ $text;
    $else
        return "";
    $endif
}

macro String @counted_by($p) @const
{
    $if $p.has_tag("c_counted_by"):
        return " BV_COUNTED_BY(" +++ $p.get_tag("c_counted_by") +++ ")";
    $else
        return "";
    $endif
}

// ---- Public header --------------------------------------------------------

macro void @doc(#fn)
{
    $if $reflect(#fn).has_tag("c_doc"):
        String doc = $reflect(#fn).get_tag("c_doc");
        io::print("/*! ");
        foreach (c : doc)
        {
            if (c == '\n')
            {
                io::print("\n    ");
            }
            else
            {
                io::putchar(c);
            }
        }
        io::printn(" */");
    $endif
}

// BV_DECLARE(ret) name(params); with one parameter per line if more than one
macro void @prototype(#fn)
{
    var $Fn = $Typeof(&#fn);
    var $r = $reflect(#fn);
    String $ret = @c_decl($Fn::returns,
                          @tag_flag($r, "c_returns_owned", "BV_OWNED") +++ @tag_flag($r, "c_returns_nullable", "BV_NULLABLE"),
                          false);
    // "int " -> "int"; "T *BV_NULLABLE " -> "T *BV_NULLABLE"
    String head = "BV_DECLARE(" +++ $ret[..^2] +++ ") " +++ $r.cname +++ "(";
    @doc(#fn);
    io::print(head);
    $if $Fn::params.len == 0:
        io::print("void");
    $endif
    $foreach $i, $p : $Fn::params:
        $if $i > 0:
            io::printn(",");
            for (usz k = 0; k < head.len; k++) io::print(" ");
        $endif
        io::print(@c_decl($p.type,
                          @tag_flag($p, "c_owned", "BV_OWNED") +++ @tag_flag($p, "c_nullable", "BV_NULLABLE")
                          +++ @counted_by($p),
                          $p.has_tag("c_const")) +++ $p.name);
    $endforeach
    io::printn(");\n");
}

macro void @typedef($Type)
{
    io::printfn("typedef struct %s %s;", $Type::get_tag("c_struct"), $Type::get_tag("c_typedef"));
}

fn void public_header()
{
    io::printf(LICENSE, "broadvoice.h - the BroadVoice 16 and 32 API");
    io::printn(`
/*! \file */

#if !defined(_BROADVOICE_BROADVOICE_H_)
#define _BROADVOICE_BROADVOICE_H_

#if defined(_M_IX86)  ||  defined(_M_X64)
#if defined(BROADVOICE_EXPORTS)
#define BV_DECLARE(type)                __declspec(dllexport) type __stdcall
#define BV_DECLARE_NONSTD(type)         __declspec(dllexport) type __cdecl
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

#include <broadvoice/bounds.h>
`);
    @typedef(bv16::Encoder);
    @typedef(bv16::Decoder);
    @typedef(bv32::Encoder);
    @typedef(bv32::Decoder);
    io::printn();
    io::printfn("#define BV16_FRAME_LEN      %d", bv16::FRSZ);
    io::printfn("#define BV32_FRAME_LEN      %d", bv32::FRSZ);
    io::printn(`
#if defined(__cplusplus)
extern "C"
{
#endif
`);
    @prototype(bv16::bv16_encode_init);
    @prototype(bv16::bv16_encode_new);
    @prototype(bv16::bv16_encode);
    @prototype(bv16::bv16_encode_release);
    @prototype(bv16::bv16_encode_free);
    @prototype(bv16::bv16_decode_init);
    @prototype(bv16::bv16_decode_new);
    @prototype(bv16::bv16_decode);
    @prototype(bv16::bv16_fillin);
    @prototype(bv16::bv16_decode_release);
    @prototype(bv16::bv16_decode_free);
    @prototype(bv32::bv32_encode_init);
    @prototype(bv32::bv32_encode_new);
    @prototype(bv32::bv32_encode);
    @prototype(bv32::bv32_encode_release);
    @prototype(bv32::bv32_encode_free);
    @prototype(bv32::bv32_decode_init);
    @prototype(bv32::bv32_decode_new);
    @prototype(bv32::bv32_decode);
    @prototype(bv32::bv32_fillin);
    @prototype(bv32::bv32_decode_release);
    @prototype(bv32::bv32_decode_free);
    io::printn(`#if defined(__cplusplus)
}
#endif

#endif
/*- End of file ------------------------------------------------------------*/`);
}

// ---- Private header -------------------------------------------------------

macro String @member_name($m) @const
{
    $if $m.has_tag("c_name"):
        return $m.get_tag("c_name");
    $else
        return $m.name;
    $endif
}

macro void @struct($Type)
{
    io::printfn("struct %s\n{", $Type::get_tag("c_struct"));
    $foreach $m : $Type::members:
        $if $m.type.kind == ARRAY:
            $if $m.has_tag("c_len"):
                io::printfn("    %s %s[%s];", @c_type($Typefrom($m.type.inner)), @member_name($m), $m.get_tag("c_len"));
            $else
                io::printfn("    %s %s[%d];", @c_type($Typefrom($m.type.inner)), @member_name($m), $m.type.len);
            $endif
        $else
            io::printfn("    %s %s;", @c_type($Typefrom($m.type)), @member_name($m));
        $endif
    $endforeach
    io::printn("};\n");
}

macro void @define(String $name, $value)
{
    io::printfn("#define %-16s%d", $name, $value);
}

fn void private_header()
{
    io::printf(LICENSE, "private/broadvoice.h - the codec states, for callers that allocate them");
    io::printn(`
/*! \file */

#if !defined(_BROADVOICE_PRIVATE_BROADVOICE_H_)
#define _BROADVOICE_PRIVATE_BROADVOICE_H_

typedef double Float;
`);
    @define("LPCO", broadvoice::LPCO);
    @define("HPO", bv16::HPO);
    @define("DFO", bv16::DFO);
    io::printn();
    @define("BV16_FRSZ", bv16::FRSZ);
    @define("BV16_MAXPP", bv16::MAXPP);
    @define("BV16_PWSZ", bv16::PWSZ);
    @define("BV16_XQOFF", bv16::XQOFF);
    @define("BV16_XOFF", bv16::XOFF);
    @define("BV16_LTMOFF", bv16::LTMOFF);
    @define("BV16_LSPPORDER", bv16::LSPPORDER);
    @define("BV16_NSTORDER", bv16::NSTORDER);
    @define("BV16_LGPORDER", bv16::LGPORDER);
    @define("BV16_DECF", bv16::DECF);
    @define("BV16_XDOFF", bv16::XDOFF);
    @define("BV16_FRSZD", bv16::FRSZD);
    @define("BV16_PWSZD", bv16::PWSZD);
    @define("BV16_MAXPPD", bv16::MAXPPD);
    @define("BV16_LXD", bv16::LXD);
    io::printn();
    @define("BV32_FRSZ", bv32::FRSZ);
    @define("BV32_MAXPP", bv32::MAXPP);
    @define("BV32_PWSZ", bv32::PWSZ);
    @define("BV32_XOFF", bv32::XOFF);
    @define("BV32_LTMOFF", bv32::LTMOFF);
    @define("BV32_LSPPORDER", bv32::LSPPORDER);
    @define("BV32_PFO", bv32::PFO);
    @define("BV32_LGPORDER", bv32::LGPORDER);
    @define("BV32_DECF", bv32::DECF);
    @define("BV32_XDOFF", bv32::XDOFF);
    @define("BV32_FRSZD", bv32::FRSZD);
    @define("BV32_PWSZD", bv32::PWSZD);
    @define("BV32_MAXPPD", bv32::MAXPPD);
    @define("BV32_LXD", bv32::LXD);
    io::printn();
    @struct(bv16::Decoder);
    @struct(bv16::Encoder);
    @struct(bv32::Decoder);
    @struct(bv32::Encoder);
    io::printn(`#endif
/*- End of file ------------------------------------------------------------*/`);
}

// ---- Layout check ---------------------------------------------------------

macro void @check_struct($Type)
{
    String $s = "struct " +++ $Type::get_tag("c_struct");
    io::printfn("_Static_assert(sizeof(%s) == %d, \"%s size\");", $s, $Type::size, $s);
    $foreach $m : $Type::members:
        io::printfn("_Static_assert(offsetof(%s, %s) == %d && sizeof(((%s *) 0)->%s) == %d, \"%s.%s\");",
                    $s, @member_name($m), $m.offset, $s, @member_name($m), $Typefrom($m.type)::size,
                    $s, @member_name($m));
        $if $m.has_tag("c_len"):
            io::printfn("_Static_assert((%s) == %d, \"%s.%s length\");",
                        $m.get_tag("c_len"), $m.type.len, $s, @member_name($m));
        $endif
    $endforeach
}

fn void layout_check()
{
    io::printn(`/* Generated by c3/tools/gen_headers.c3: compiled, not run, by "make abi" */
#include <stddef.h>
#include <stdint.h>
#define BROADVOICE_EXPOSE_INTERNAL_STRUCTURES
#include <broadvoice.h>
`);
    @check_struct(bv16::Decoder);
    @check_struct(bv16::Encoder);
    @check_struct(bv32::Decoder);
    @check_struct(bv32::Encoder);
}

fn int main(String[] args)
{
    switch (args.len == 2 ? args[1] : "")
    {
        case "public": public_header();
        case "private": private_header();
        case "check": layout_check();
        default:
            io::eprintn("usage: gen_headers public|private|check");
            return 1;
    }
    return 0;
}
