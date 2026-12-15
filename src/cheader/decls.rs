//! What the C headers declare, in their order, with what Rust does not
//! express (see the module documentation). The types come from the
//! wrappers' signatures and the state types' fields.

use super::{member, p, pa, sig_of, CName, Define, Func, Member, Struct};
use crate::floating::bv16::{
    bv16cnst as c16, bv16decoder as dec16, bv16encoder as enc16, bv16plc as plc16,
};
use crate::floating::bv32::{
    bv32cnst as c32, bv32decoder as dec32, bv32encoder as enc32, bv32plc as plc32,
};
use crate::floating::common::bvcommon::LPCO;
use alloc::vec;
use alloc::vec::Vec;
use dec16::Bv16DecodeState;
use dec32::Bv32DecodeState;
use enc16::Bv16EncodeState;
use enc32::Bv32EncodeState;

/// The doc comment of `*_init`
macro_rules! init_doc {
    ($new:literal) => {
        &[
            "Initialise the state in s, which the caller provides and keeps owning.",
            "With s == NULL the state is allocated instead, except in a library built",
            concat!("with Safe C, where ", $new, "() must be used for that."),
        ]
    };
}

/// The doc comment of `*_new`
macro_rules! new_doc {
    ($free:literal) => {
        &[concat!(
            "Allocate and initialise a state; release it with ",
            $free,
            "()."
        )]
    };
}

/// The public API, in groups (separated by two blank lines)
pub(super) fn functions() -> Vec<Vec<Func>> {
    type F0<R> = unsafe extern "C" fn() -> R;
    type F1<A, R> = unsafe extern "C" fn(A) -> R;
    type F3<A, B, C, R> = unsafe extern "C" fn(A, B, C) -> R;
    type F4<A, B, C, D, R> = unsafe extern "C" fn(A, B, C, D) -> R;
    vec![
        vec![
            Func::new(
                "bv16_encode_init",
                sig_of(enc16::c_encode_init as F1<_, _>),
                vec![pa("s", "BV_NULLABLE")],
            )
            .ret_ann("BV_NULLABLE")
            .doc(init_doc!("bv16_encode_new")),
            Func::new(
                "bv16_encode_new",
                sig_of(enc16::c_encode_new as F0<_>),
                vec![],
            )
            .ret_ann("BV_OWNED BV_NULLABLE")
            .doc(new_doc!("bv16_encode_free")),
            Func::new(
                "bv16_encode",
                sig_of(enc16::c_encode as F4<_, _, _, _, _>),
                vec![
                    p("cs"),
                    pa("out", "BV_COUNTED_BY(len/4)"),
                    pa("amp", "BV_COUNTED_BY(len)"),
                    p("len"),
                ],
            ),
            Func::new(
                "bv16_encode_release",
                sig_of(enc16::c_encode_release as F1<_, _>),
                vec![p("s")],
            ),
            Func::new(
                "bv16_encode_free",
                sig_of(enc16::c_encode_free as F1<_, _>),
                vec![pa("s", "BV_OWNED")],
            ),
        ],
        vec![
            Func::new(
                "bv16_decode_init",
                sig_of(dec16::c_decode_init as F1<_, _>),
                vec![pa("s", "BV_NULLABLE")],
            )
            .ret_ann("BV_NULLABLE")
            .doc(init_doc!("bv16_decode_new")),
            Func::new(
                "bv16_decode_new",
                sig_of(dec16::c_decode_new as F0<_>),
                vec![],
            )
            .ret_ann("BV_OWNED BV_NULLABLE")
            .doc(new_doc!("bv16_decode_free")),
            Func::new(
                "bv16_decode",
                sig_of(dec16::c_decode as F4<_, _, _, _, _>),
                vec![
                    p("s"),
                    pa("amp", "BV_COUNTED_BY(len*4)"),
                    pa("in", "BV_COUNTED_BY(len)"),
                    p("len"),
                ],
            ),
            Func::new(
                "bv16_fillin",
                sig_of(plc16::c_fillin as F3<_, _, _, _>),
                vec![p("s"), pa("amp", "BV_COUNTED_BY(BV16_FRAME_LEN)"), p("len")],
            ),
            Func::new(
                "bv16_decode_release",
                sig_of(dec16::c_decode_release as F1<_, _>),
                vec![p("s")],
            ),
            Func::new(
                "bv16_decode_free",
                sig_of(dec16::c_decode_free as F1<_, _>),
                vec![pa("s", "BV_OWNED")],
            ),
        ],
        vec![
            Func::new(
                "bv32_encode_init",
                sig_of(enc32::c_encode_init as F1<_, _>),
                vec![pa("s", "BV_NULLABLE")],
            )
            .ret_ann("BV_NULLABLE")
            .doc(init_doc!("bv32_encode_new")),
            Func::new(
                "bv32_encode_new",
                sig_of(enc32::c_encode_new as F0<_>),
                vec![],
            )
            .ret_ann("BV_OWNED BV_NULLABLE")
            .doc(new_doc!("bv32_encode_free")),
            Func::new(
                "bv32_encode",
                sig_of(enc32::c_encode as F4<_, _, _, _, _>),
                vec![
                    p("s"),
                    pa("out", "BV_COUNTED_BY(len/4)"),
                    pa("amp", "BV_COUNTED_BY(len)"),
                    p("len"),
                ],
            ),
            Func::new(
                "bv32_encode_release",
                sig_of(enc32::c_encode_release as F1<_, _>),
                vec![p("s")],
            ),
            Func::new(
                "bv32_encode_free",
                sig_of(enc32::c_encode_free as F1<_, _>),
                vec![pa("s", "BV_OWNED")],
            ),
        ],
        vec![
            Func::new(
                "bv32_decode_init",
                sig_of(dec32::c_decode_init as F1<_, _>),
                vec![pa("s", "BV_NULLABLE")],
            )
            .ret_ann("BV_NULLABLE")
            .doc(init_doc!("bv32_decode_new")),
            Func::new(
                "bv32_decode_new",
                sig_of(dec32::c_decode_new as F0<_>),
                vec![],
            )
            .ret_ann("BV_OWNED BV_NULLABLE")
            .doc(new_doc!("bv32_decode_free")),
            Func::new(
                "bv32_decode",
                sig_of(dec32::c_decode as F4<_, _, _, _, _>),
                vec![
                    p("s"),
                    pa("amp", "BV_COUNTED_BY(len*4)"),
                    pa("in", "BV_COUNTED_BY(len)"),
                    p("len"),
                ],
            ),
            Func::new(
                "bv32_fillin",
                sig_of(plc32::c_fillin as F3<_, _, _, _>),
                vec![
                    p("ds"),
                    pa("amp", "BV_COUNTED_BY(BV32_FRAME_LEN)"),
                    p("len"),
                ],
            ),
            Func::new(
                "bv32_decode_release",
                sig_of(dec32::c_decode_release as F1<_, _>),
                vec![p("s")],
            ),
            Func::new(
                "bv32_decode_free",
                sig_of(dec32::c_decode_free as F1<_, _>),
                vec![pa("s", "BV_OWNED")],
            ),
        ],
    ]
}

/// The state structs' C tags and typedef names, in the public header's
/// order
pub(super) fn typedefs() -> [(&'static str, &'static str); 4] {
    [
        ("bv16_encode_state_s", Bv16EncodeState::NAME),
        ("bv16_decode_state_s", Bv16DecodeState::NAME),
        ("bv32_encode_state_s", Bv32EncodeState::NAME),
        ("bv32_decode_state_s", Bv32DecodeState::NAME),
    ]
}

/// The frame lengths of the public header
pub(super) fn frame_lens() -> [(&'static str, usize); 2] {
    [
        ("BV16_FRAME_LEN", crate::bv16::FRAME_LEN),
        ("BV32_FRAME_LEN", crate::bv32::FRAME_LEN),
    ]
}

const fn d(
    name: &'static str,
    value_c: &'static str,
    value: usize,
    comment: &'static str,
) -> Define {
    Define {
        name,
        value_c,
        value,
        comment,
    }
}

/// The macros of the private header, in groups (separated by a blank line)
pub(super) fn defines() -> Vec<Vec<Define>> {
    vec![
        vec![
            d("LPCO", "8", LPCO, "LPC Order"),
            d(
                "HPO",
                "2",
                c16::HPO,
                "Front end 150Hz high-pass filter order",
            ),
            d("DFO", "4", c16::DFO, ""),
        ],
        vec![
            d("BV16_FRSZ", "40", c16::FRSZ, "Frame size"),
            d("BV16_MAXPP", "137", c16::MAXPP, "MAXimum Pitch Period"),
            d("BV16_PWSZ", "120", c16::PWSZ, "Pitch analysis Window SiZe"),
            d(
                "BV16_XQOFF",
                "(BV16_MAXPP + 1)",
                c16::XQOFF,
                "xq() offset before current subframe",
            ),
            d(
                "BV16_XOFF",
                "(BV16_MAXPP + 1)",
                c16::XOFF,
                "Offset for x() frame",
            ),
            d(
                "BV16_LTMOFF",
                "(BV16_MAXPP + 1)",
                c16::LTMOFF,
                "Long-Term filter Memory OFFset",
            ),
            d(
                "BV16_LSPPORDER",
                "8",
                c16::LSPPORDER,
                "LSP MA Predictor ORDER",
            ),
            d(
                "BV16_NSTORDER",
                "8",
                c16::NSTORDER,
                "Pole-zero NFC shaping filter",
            ),
            d(
                "BV16_LGPORDER",
                "8",
                c16::LGPORDER,
                "Log-Gain Predictor OODER",
            ),
            d(
                "BV16_DECF",
                "4",
                c16::DECF,
                "DECimation Factor for coarse pitch period search",
            ),
            d("BV16_XDOFF", "(BV16_LXD - BV16_FRSZD)", c16::XDOFF, ""),
        ],
        vec![
            d(
                "BV16_FRSZD",
                "(BV16_FRSZ/BV16_DECF)",
                c16::FRSZD,
                "FRame SiZe in DECF:1 lowband domain",
            ),
            d(
                "BV16_PWSZD",
                "(BV16_PWSZ/BV16_DECF)",
                c16::PWSZD,
                "Pitch ana. Window SiZe in DECF:1 domain",
            ),
            d(
                "BV16_MAXPPD",
                "(BV16_MAXPP/BV16_DECF)",
                c16::MAXPPD,
                "MAX Pitch in DECF:1, if MAXPP!=4n, ceil()",
            ),
            d("BV16_LXD", "(BV16_MAXPPD + 1 + BV16_PWSZD)", c16::LXD, ""),
        ],
        vec![
            d("BV32_FRSZ", "80", c32::FRSZ, "Frame size"),
            d("BV32_MAXPP", "265", c32::MAXPP, "MAXimum Pitch Period"),
            d(
                "BV32_PWSZ",
                "240",
                c32::PWSZ,
                "Pitch analysis Window SiZe for 8kHz lowband",
            ),
            d(
                "BV32_XOFF",
                "(BV32_MAXPP + 1)",
                c32::XOFF,
                "offset for x() frame",
            ),
            d(
                "BV32_LTMOFF",
                "(BV32_MAXPP + 1)",
                c32::LTMOFF,
                "Long-Term filter Memory OFFset",
            ),
            d(
                "BV32_LSPPORDER",
                "8",
                c32::LSPPORDER,
                "LSP MA Predictor ORDER",
            ),
            d("BV32_PFO", "1", c32::PFO, "Preemphasis filter order"),
            d(
                "BV32_LGPORDER",
                "16",
                c32::LGPORDER,
                "Log-Gain Predictor OODER",
            ),
            d(
                "BV32_DECF",
                "8",
                c32::DECF,
                "DECimation Factor for coarse pitch period search",
            ),
            d("BV32_XDOFF", "(BV32_LXD - BV32_FRSZD)", c32::XDOFF, ""),
        ],
        vec![
            d(
                "BV32_FRSZD",
                "(BV32_FRSZ/BV32_DECF)",
                c32::FRSZD,
                "FRame SiZe in DECF:1 lowband domain",
            ),
            d(
                "BV32_PWSZD",
                "(BV32_PWSZ/BV32_DECF)",
                c32::PWSZD,
                "Pitch ana. Window SiZe in DECF:1 domain",
            ),
            d(
                "BV32_MAXPPD",
                "(BV32_MAXPP/BV32_DECF)",
                c32::MAXPPD,
                "MAX Pitch in DECF:1, if MAXPP!=4n, ceil()",
            ),
            d("BV32_LXD", "(BV32_MAXPPD + 1 + BV32_PWSZD)", c32::LXD, ""),
        ],
    ]
}

/// The level estimation members of a state, from its `lev` field
macro_rules! level {
    ($s:ty, $level:ty) => {{
        type Level = $level;
        let base = core::mem::offset_of!($s, lev);
        let f = |m: Member| Member {
            offset: base + m.offset,
            ..m
        };
        [
            f(member!(Level, lmax)).comment("level-adaptation"),
            f(member!(Level, lmin)),
            f(member!(Level, lmean)),
            f(member!(Level, x1)),
            f(member!(Level, level)),
        ]
    }};
}

/// The state structs, in the private header's order
pub(super) fn structs() -> Vec<Struct> {
    use core::mem::size_of;
    let mut v = Vec::new();

    type S16d = Bv16DecodeState;
    let mut m = vec![
        member!(S16d, stsym).len_c("LPCO"),
        member!(S16d, ltsym).len_c("BV16_LTMOFF"),
        member!(S16d, lsppm).len_c("LPCO*BV16_LSPPORDER"),
        member!(S16d, lgpm).len_c("BV16_LGPORDER"),
        member!(S16d, lsplast).len_c("LPCO"),
        member!(S16d, prevlg).len_c("2"),
    ];
    m.extend(level!(S16d, crate::floating::bv16::bv16levelest::Level));
    m.extend([
        member!(S16d, pp_last),
        member!(S16d, ngfae),
        member!(S16d, bq_last).len_c("3"),
        member!(S16d, nggalgc),
        member!(S16d, estl_alpha_min),
        member!(S16d, cfecount),
        member!(S16d, idum),
        member!(S16d, e).named("E"),
        member!(S16d, per),
        member!(S16d, atplc).len_c("LPCO + 1"),
        member!(S16d, ma_a),
        member!(S16d, b_prv).len_c("2"),
        member!(S16d, xq).len_c("BV16_XQOFF"),
        member!(S16d, pp_prv),
    ]);
    v.push(Struct {
        tag: "bv16_decode_state_s",
        size: size_of::<S16d>(),
        members: m,
    });

    type S16e = Bv16EncodeState;
    let mut m = vec![
        member!(S16e, x)
            .len_c("BV16_XOFF")
            .comment("8kHz down-sampled signal memory"),
        member!(S16e, xwd)
            .len_c("BV16_XDOFF")
            .comment("memory of DECF:1 decimated version of xw()"),
        member!(S16e, dq)
            .len_c("BV16_XOFF")
            .comment("quantized short-term pred error"),
        member!(S16e, dfm)
            .len_c("DFO")
            .comment("decimated xwd() filter memory"),
        member!(S16e, stpem)
            .len_c("LPCO")
            .comment("ST Pred. Error filter memory"),
        member!(S16e, stwpm)
            .len_c("LPCO")
            .comment("ST Weighting all-Pole Memory"),
        member!(S16e, stsym)
            .len_c("LPCO")
            .comment("ST Synthesis filter Memory"),
        member!(S16e, ltsym)
            .len_c("BV16_MAXPP + 1 + BV16_FRSZ")
            .comment("long-term synthesis filter memory"),
        member!(S16e, ltnfm)
            .len_c("BV16_MAXPP + 1 + BV16_FRSZ")
            .comment("long-term noise feedback filter memory"),
        member!(S16e, lsplast).len_c("LPCO"),
        member!(S16e, lsppm)
            .len_c("LPCO*BV16_LSPPORDER")
            .comment("LSP Predictor Memory"),
        member!(S16e, lgpm).len_c("BV16_LGPORDER"),
        member!(S16e, hpfzm).len_c("HPO"),
        member!(S16e, hpfpm).len_c("HPO"),
        member!(S16e, prevlg).len_c("2"),
    ];
    m.extend(level!(S16e, crate::floating::bv16::bv16levelest::Level));
    m.extend([
        member!(S16e, cpplast).comment("pitch period pf the previous frame"),
        member!(S16e, old_a).named("old_A").len_c("LPCO + 1"),
        member!(S16e, stnfz).len_c("BV16_NSTORDER"),
        member!(S16e, stnfp).len_c("BV16_NSTORDER"),
    ]);
    v.push(Struct {
        tag: "bv16_encode_state_s",
        size: size_of::<S16e>(),
        members: m,
    });

    type S32d = Bv32DecodeState;
    let mut m = vec![
        member!(S32d, stsym).len_c("LPCO"),
        member!(S32d, ltsym).len_c("BV32_LTMOFF"),
        member!(S32d, lsppm).len_c("LPCO*BV32_LSPPORDER"),
        member!(S32d, lgpm).len_c("BV32_LGPORDER"),
        member!(S32d, lsplast).len_c("LPCO"),
        member!(S32d, dezfm).len_c("BV32_PFO"),
        member!(S32d, depfm).len_c("BV32_PFO"),
        member!(S32d, cfecount),
        member!(S32d, idum),
        member!(S32d, e).named("E"),
        member!(S32d, scplcg),
        member!(S32d, per),
        member!(S32d, atplc).len_c("LPCO + 1"),
        member!(S32d, pp_last),
        member!(S32d, prevlg).len_c("2"),
        member!(S32d, lgq_last),
        member!(S32d, bq_last).len_c("3"),
    ];
    m.extend(level!(S32d, crate::floating::bv32::bv32levelest::Level));
    m.extend([member!(S32d, nclglim), member!(S32d, lctimer)]);
    v.push(Struct {
        tag: "bv32_decode_state_s",
        size: size_of::<S32d>(),
        members: m,
    });

    type S32e = Bv32EncodeState;
    let mut m = vec![
        member!(S32e, x).len_c("BV32_XOFF"),
        member!(S32e, xwd)
            .len_c("BV32_XDOFF")
            .comment("Memory of DECF:1 decimated version of xw()"),
        member!(S32e, dq)
            .len_c("BV32_XOFF")
            .comment("Quantized short-term pred error"),
        member!(S32e, dfm)
            .len_c("DFO")
            .comment("Decimated xwd() filter memory"),
        member!(S32e, stpem)
            .len_c("LPCO")
            .comment("ST Pred. Error filter memory, low-band"),
        member!(S32e, stwpm)
            .len_c("LPCO")
            .comment("ST Weighting all-Pole Memory, low-band"),
        member!(S32e, stnfm)
            .len_c("LPCO")
            .comment("ST Noise Feedback filter Memory, Lowband"),
        member!(S32e, stsym)
            .len_c("LPCO")
            .comment("ST Synthesis filter Memory, Lowband"),
        member!(S32e, ltsym)
            .len_c("BV32_MAXPP + 1 + BV32_FRSZ")
            .comment("Long-term synthesis filter memory"),
        member!(S32e, ltnfm)
            .len_c("BV32_MAXPP + 1 + BV32_FRSZ")
            .comment("Long-term noise feedback filter memory"),
        member!(S32e, lsplast).len_c("LPCO"),
        member!(S32e, lsppm)
            .len_c("LPCO*BV32_LSPPORDER")
            .comment("LSP Predictor Memory"),
        member!(S32e, lgpm).len_c("BV32_LGPORDER"),
        member!(S32e, hpfzm).len_c("HPO"),
        member!(S32e, hpfpm).len_c("HPO"),
        member!(S32e, prevlg).len_c("2"),
    ];
    m.extend(level!(S32e, crate::floating::bv32::bv32levelest::Level));
    m.extend([
        member!(S32e, cpplast).comment("pitch period pf the previous frame"),
        member!(S32e, allast).len_c("LPCO + 1"),
    ]);
    v.push(Struct {
        tag: "bv32_encode_state_s",
        size: size_of::<S32e>(),
        members: m,
    });
    v
}
