//! The C headers, generated from the Rust declarations (`make headers`,
//! through `src/bin/gen_headers.rs`).
//!
//! The types come from the Rust compiler, so the headers cannot drift from
//! the library:
//!
//! - a prototype's parameter and return types from the signature of the
//!   `extern "C"` wrapper it declares (the wrapper cast to a function
//!   pointer type with inferred types, mapped through `CType`);
//! - a struct's members from the `#[repr(C)]` state type: each member's C
//!   type and array length from the Rust field's type, its offset from
//!   `offset_of!`.
//!
//! What Rust does not express is given next to each declaration in
//! `decls.rs`: the C names of the parameters, their bounds, nullability and
//! ownership annotations, doc comments, array lengths as the C macros, and
//! comments. The `check` output is a C file of `_Static_assert`s that the C
//! compiler lays the structs out as Rust does and that each macro, and
//! each array length expression, has the Rust value. The fixed text of the
//! headers is in `text.rs`.

mod decls;
mod text;

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;
use core::ffi::c_int;
use core::fmt::Write;

// ---- C types of Rust types --------------------------------------------------

/// A C type, as declared: a named type, or a pointer to one
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum CTy {
    Base(&'static str),
    Ptr { konst: bool, to: &'static str },
}

/// A Rust type's C name, for the types that are pointed to or held
pub trait CName {
    const NAME: &'static str;
}

/// A Rust type's C type, as a parameter, return value or struct member
pub trait CType {
    const TY: CTy;
}

macro_rules! c_names {
    ($($t:ty => $c:literal),* $(,)?) => {$(
        impl CName for $t {
            const NAME: &'static str = $c;
        }
        impl CType for $t {
            const TY: CTy = CTy::Base($c);
        }
    )*};
}

c_names! {
    c_int => "int",
    i16 => "int16_t",
    u8 => "uint8_t",
    u32 => "uint32_t",
    f64 => "Float",
    crate::floating::bv16::bv16encoder::Bv16EncodeState => "bv16_encode_state_t",
    crate::floating::bv16::bv16decoder::Bv16DecodeState => "bv16_decode_state_t",
    crate::floating::bv32::bv32encoder::Bv32EncodeState => "bv32_encode_state_t",
    crate::floating::bv32::bv32decoder::Bv32DecodeState => "bv32_decode_state_t",
}

impl<T: CName> CType for *mut T {
    const TY: CTy = CTy::Ptr {
        konst: false,
        to: T::NAME,
    };
}

impl<T: CName> CType for *const T {
    const TY: CTy = CTy::Ptr {
        konst: true,
        to: T::NAME,
    };
}

/// The C types of a function pointer type's parameters and result
pub trait CSig {
    const PARAMS: &'static [CTy];
    const RET: CTy;
}

macro_rules! c_sig {
    ($($a:ident),*) => {
        impl<R: CType, $($a: CType),*> CSig for unsafe extern "C" fn($($a),*) -> R {
            const PARAMS: &'static [CTy] = &[$($a::TY),*];
            const RET: CTy = R::TY;
        }
    };
}

c_sig!();
c_sig!(A);
c_sig!(A, B);
c_sig!(A, B, C);
c_sig!(A, B, C, D);

/// The C types of `f`'s signature
fn sig_of<F: CSig>(_f: F) -> (&'static [CTy], CTy) {
    (F::PARAMS, F::RET)
}

/// The C element type and array length (None for a scalar) of a struct
/// member's Rust type
pub trait CMember {
    const ELEM: &'static str;
    const LEN: Option<usize>;
}

impl<T: CName> CMember for T {
    const ELEM: &'static str = T::NAME;
    const LEN: Option<usize> = None;
}

impl<T: CName, const N: usize> CMember for [T; N] {
    const ELEM: &'static str = T::NAME;
    const LEN: Option<usize> = Some(N);
}

// ---- Declarations -----------------------------------------------------------

/// A parameter: its C name and annotations (`BV_COUNTED_BY(len)`, ...)
pub struct Param {
    name: &'static str,
    ann: &'static str,
}

/// A parameter without annotations
const fn p(name: &'static str) -> Param {
    Param { name, ann: "" }
}

/// A parameter with annotations, as C writes them after the `*`
const fn pa(name: &'static str, ann: &'static str) -> Param {
    Param { name, ann }
}

/// A function of the public API
pub struct Func {
    name: &'static str,
    params: &'static [CTy],
    ret: CTy,
    names: Vec<Param>,
    /// Annotations of the returned pointer
    ret_ann: &'static str,
    /// Doc comment lines
    doc: &'static [&'static str],
}

impl Func {
    fn new(name: &'static str, sig: (&'static [CTy], CTy), names: Vec<Param>) -> Self {
        assert_eq!(sig.0.len(), names.len(), "{name}: parameters");
        Func {
            name,
            params: sig.0,
            ret: sig.1,
            names,
            ret_ann: "",
            doc: &[],
        }
    }

    fn ret_ann(self, ret_ann: &'static str) -> Self {
        Func { ret_ann, ..self }
    }

    fn doc(self, doc: &'static [&'static str]) -> Self {
        Func { doc, ..self }
    }
}

/// A struct member
pub struct Member {
    name: &'static str,
    elem: &'static str,
    len: Option<usize>,
    /// The array length as C writes it (macros)
    len_c: &'static str,
    offset: usize,
    comment: &'static str,
}

impl Member {
    fn len_c(self, len_c: &'static str) -> Self {
        Member { len_c, ..self }
    }

    fn comment(self, comment: &'static str) -> Self {
        Member { comment, ..self }
    }

    fn named(self, name: &'static str) -> Self {
        Member { name, ..self }
    }
}

/// The member `f` of the struct type `S`, with the Rust field's name
macro_rules! member {
    ($s:ty, $f:ident) => {
        $crate::cheader::member_of::<$s, _>(
            stringify!($f),
            core::mem::offset_of!($s, $f),
            |s: &$s| &s.$f,
        )
    };
}
pub(crate) use member;

/// A struct member from its accessor `_f`, which gives its Rust type
pub(crate) fn member_of<S, T: CMember>(
    name: &'static str,
    offset: usize,
    _f: fn(&S) -> &T,
) -> Member {
    Member {
        name,
        elem: T::ELEM,
        len: T::LEN,
        len_c: "",
        offset,
        comment: "",
    }
}

/// A state struct of the private header
pub struct Struct {
    /// The C struct tag
    tag: &'static str,
    size: usize,
    members: Vec<Member>,
}

/// A macro of the private header, with the value Rust has for it
pub struct Define {
    name: &'static str,
    value_c: &'static str,
    value: usize,
    comment: &'static str,
}

// ---- Rendering --------------------------------------------------------------

/// `line` with `comment` as a C comment starting at column `col`, or two
/// spaces after the line if it is longer
fn with_comment(line: String, comment: &str, col: usize) -> String {
    if comment.is_empty() {
        return line;
    }
    let pad = col.saturating_sub(line.len()).max(2);
    format!("{line}{:pad$}/* {comment} */", "")
}

/// `ty name` as a C declaration, with the pointer's annotations
fn declare(ty: CTy, ann: &str, name: &str) -> String {
    match ty {
        CTy::Base(t) => {
            assert!(ann.is_empty(), "{name}: annotations on a non-pointer");
            format!("{t} {name}")
        }
        CTy::Ptr { konst, to } => {
            let konst = if konst { "const " } else { "" };
            let ann = if ann.is_empty() {
                String::new()
            } else {
                format!("{ann} ")
            };
            format!("{konst}{to} *{ann}{name}")
        }
    }
}

fn prototype(f: &Func) -> String {
    let mut s = String::new();
    for line in f.doc.iter().enumerate().map(|(i, l)| {
        if i == 0 {
            format!("/*! {l}")
        } else {
            format!("    {l}")
        }
    }) {
        s.push_str(&line);
        s.push('\n');
    }
    if !f.doc.is_empty() {
        s.insert_str(s.len() - 1, " */");
    }
    let ret = declare(f.ret, f.ret_ann, "");
    let head = format!("BV_DECLARE({}) {}(", ret.trim_end(), f.name);
    if f.params.is_empty() {
        let _ = writeln!(s, "{head}void);");
        return s;
    }
    let params: Vec<String> = f
        .params
        .iter()
        .zip(&f.names)
        .map(|(&ty, p)| declare(ty, p.ann, p.name))
        .collect();
    let sep = format!(",\n{:1$}", "", head.len());
    let _ = writeln!(s, "{head}{});", params.join(&sep));
    s
}

/// broadvoice/broadvoice.h: the public API
pub fn public() -> String {
    let mut s = String::from(text::PUBLIC_HEAD);
    s.push_str("\n#if !defined(_BROADVOICE_BROADVOICE_H_)\n#define _BROADVOICE_BROADVOICE_H_\n\n");
    s.push_str(text::PUBLIC_DECLARE);
    s.push_str("\n#include <broadvoice/bounds.h>\n\n");
    for (tag, typedef) in decls::typedefs() {
        let _ = writeln!(s, "typedef struct {tag} {typedef};");
    }
    s.push('\n');
    for (name, value) in decls::frame_lens() {
        let _ = writeln!(s, "{:<28}{value}", format!("#define {name}"));
    }
    s.push_str("\n#if defined(__cplusplus)\nextern \"C\"\n{\n#endif\n");
    for (i, group) in decls::functions().into_iter().enumerate() {
        if i > 0 {
            s.push('\n');
        }
        for f in group {
            s.push('\n');
            s.push_str(&prototype(&f));
        }
    }
    s.push_str("\n#if defined(__cplusplus)\n}\n#endif\n\n#endif\n");
    s.push_str(text::END);
    s
}

/// broadvoice/private/broadvoice.h: the state structs
pub fn private() -> String {
    let mut s = String::from(text::PRIVATE_HEAD);
    s.push_str("\n/*! \\file */\n\n#if !defined(_BROADVOICE_PRIVATE_BROADVOICE_H_)\n");
    s.push_str("#define _BROADVOICE_PRIVATE_BROADVOICE_H_\n\ntypedef double Float;\n");
    for group in decls::defines() {
        s.push('\n');
        let lines: Vec<String> = group
            .iter()
            .map(|d| format!("#define {:<15} {}", d.name, d.value_c))
            .collect();
        // The group's comments in one column: 44, or past its longest
        // commented line
        let col = lines
            .iter()
            .zip(&group)
            .filter(|(_, d)| !d.comment.is_empty())
            .map(|(l, _)| l.len() + 2)
            .fold(44, usize::max);
        for (line, d) in lines.into_iter().zip(&group) {
            s.push_str(&with_comment(line, d.comment, col));
            s.push('\n');
        }
    }
    for st in decls::structs() {
        let _ = write!(s, "\nstruct {}\n{{\n", st.tag);
        for m in &st.members {
            let line = match m.len {
                Some(_) => format!("    {} {}[{}];", m.elem, m.name, m.len_c),
                None => format!("    {} {};", m.elem, m.name),
            };
            s.push_str(&with_comment(line, m.comment, 36));
            s.push('\n');
        }
        s.push_str("};\n");
    }
    s.push_str("\n#endif\n");
    s.push_str(text::END);
    s
}

/// broadvoice/bounds.h: the annotation macros
pub fn bounds() -> String {
    String::from(text::BOUNDS)
}

/// broadvoice.h, the header C programs include, for the target `host` (a
/// target triple): 32-bit ARM gets BROADVOICE_USE_FIXED_POINT and
/// BROADVOICE_MISALIGNED_ACCESS_FAILS, as the C library's configure did
/// (nothing uses them)
pub fn umbrella(host: &str) -> String {
    let arm32 = ["arm-", "armv", "armbe-", "armeb-", "armle-"]
        .iter()
        .any(|p| host.starts_with(p));
    let def = |name: &str| {
        if arm32 {
            format!("#define {name} 1")
        } else {
            format!("#undef {name}")
        }
    };
    let mut s = String::from(text::UMBRELLA_HEAD);
    s.push_str("\n/*! \\file */\n\n#if !defined(_BROADVOICE_H_)\n#define _BROADVOICE_H_\n\n");
    let _ = write!(
        s,
        "{}\n{}\n\n#define BROADVOICE_USE_EXPORT_CAPABILITY 1\n\n",
        def("BROADVOICE_USE_FIXED_POINT"),
        def("BROADVOICE_MISALIGNED_ACCESS_FAILS")
    );
    s.push_str(
        "#include <stdlib.h>\n#include <inttypes.h>\n#include <string.h>\n#include <limits.h>\n",
    );
    s.push_str(
        "#include <time.h>\n#include <math.h>\n\n#include <broadvoice/broadvoice.h>\n\n#endif\n\n",
    );
    s.push_str("#if defined(BROADVOICE_EXPOSE_INTERNAL_STRUCTURES)\n#include <broadvoice/private/broadvoice.h>\n#endif\n");
    s.push_str(text::END);
    s
}

/// broadvoice/version.h: the build's date (YYYYMMDD) and time (HHMMSS), UTC
pub fn version(date: &str, time: &str) -> String {
    let mut s = String::from(text::VERSION_HEAD);
    s.push_str("\n#if !defined(_BROADVOICE_VERSION_H_)\n#define _BROADVOICE_VERSION_H_\n\n");
    s.push_str("/* The date and time of the version are in UTC form. */\n\n");
    let _ = write!(
        s,
        "#define BROADVOICE_RELEASE_DATE    {date}\n#define BROADVOICE_RELEASE_TIME    {time}\n"
    );
    s.push_str("\n#endif\n");
    s.push_str(text::END);
    s
}

/// A C file of compile-time checks against the generated headers: the C
/// compiler's layout of each struct is the Rust one, each array length
/// expression and each macro has the Rust value
pub fn check() -> String {
    let mut s = String::from(
        "/* Generated by gen_headers check: the C headers against the Rust library */\n\n\
         #define BROADVOICE_EXPOSE_INTERNAL_STRUCTURES\n#include <stddef.h>\n#include <broadvoice.h>\n\n",
    );
    for d in decls::defines().iter().flatten() {
        let _ = writeln!(
            s,
            "_Static_assert({} == {}, \"{}\");",
            d.name, d.value, d.name
        );
    }
    for st in decls::structs() {
        let t = format!("struct {}", st.tag);
        let _ = writeln!(
            s,
            "\n_Static_assert(sizeof({t}) == {}, \"size of {t}\");",
            st.size
        );
        for m in &st.members {
            let _ = writeln!(
                s,
                "_Static_assert(offsetof({t}, {0}) == {1}, \"offset of {0}\");",
                m.name, m.offset
            );
            let n = m.len.unwrap_or(1);
            let _ = writeln!(
                s,
                "_Static_assert(sizeof(((({t} *) 0)->{0})) == {n}*sizeof({1}), \"length of {0}\");",
                m.name, m.elem
            );
        }
    }
    s
}

/// The functions the public header declares, for comparing with the
/// library's exports
pub fn function_names() -> Vec<&'static str> {
    decls::functions()
        .iter()
        .flatten()
        .map(|f| f.name)
        .collect()
}
