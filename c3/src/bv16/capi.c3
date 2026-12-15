// C ABI: the public API, plus the internal functions the C library also
// exported, with the C library's signatures. tools/gen_headers.c3 writes the
// public C header from the public API here; the @tag("c_...") attributes
// give what C3 cannot express (see c3/README.md, "C headers").
module broadvoice::bv16;

// ---- Public API (broadvoice/broadvoice.h) --------------------------------

fn Encoder* bv16_encode_init(Encoder* s @tag("c_nullable", true))
    @export("bv16_encode_init") @tag("c_returns_nullable", true)
    @tag("c_doc", "Initialise the state in s, which the caller provides and keeps owning.\n"
                  "With s == NULL the state is allocated instead; release it with\n"
                  "bv16_encode_free().")
{
    if (s == null)
    {
        s = (Encoder*)malloc(Encoder::size);
        if (s == null) return null;
    }
    return s.init();
}

fn Encoder* bv16_encode_new()
    @export("bv16_encode_new") @tag("c_returns_owned", true) @tag("c_returns_nullable", true)
    @tag("c_doc", "Allocate and initialise a state; release it with bv16_encode_free().")
{
    Encoder*? s = new_encoder();
    if (catch s) return null;
    return s;
}

fn int bv16_encode(Encoder* s,
                   char* out @tag("c_counted_by", "len/4"),
                   short* amp @tag("c_const", true) @tag("c_counted_by", "len"),
                   int len) @export("bv16_encode")
{
    return (int)s.encode(out[:len / 4], amp[:len]);
}

fn int bv16_encode_release(Encoder* s) @export("bv16_encode_release")
{
    return 0;
}

fn int bv16_encode_free(Encoder* s @tag("c_owned", true)) @export("bv16_encode_free")
{
    s.free();
    return 0;
}

fn Decoder* bv16_decode_init(Decoder* s @tag("c_nullable", true))
    @export("bv16_decode_init") @tag("c_returns_nullable", true)
    @tag("c_doc", "Initialise the state in s, which the caller provides and keeps owning.\n"
                  "With s == NULL the state is allocated instead; release it with\n"
                  "bv16_decode_free().")
{
    if (s == null)
    {
        s = (Decoder*)malloc(Decoder::size);
        if (s == null) return null;
    }
    return s.init();
}

fn Decoder* bv16_decode_new()
    @export("bv16_decode_new") @tag("c_returns_owned", true) @tag("c_returns_nullable", true)
    @tag("c_doc", "Allocate and initialise a state; release it with bv16_decode_free().")
{
    Decoder*? s = new_decoder();
    if (catch s) return null;
    return s;
}

fn int bv16_decode(Decoder* s,
                   short* amp @tag("c_counted_by", "len*4"),
                   char* in @tag("c_const", true) @tag("c_counted_by", "len"),
                   int len) @export("bv16_decode")
{
    return (int)s.decode(amp[:len * 4], in[:len]);
}

fn int bv16_fillin(Decoder* s, short* amp @tag("c_counted_by", "BV16_FRAME_LEN"), int len)
    @export("bv16_fillin")
{
    return (int)s.fillin(amp[:FRSZ]);       // always one frame
}

fn int bv16_decode_release(Decoder* s) @export("bv16_decode_release")
{
    return 0;
}

fn int bv16_decode_free(Decoder* s @tag("c_owned", true)) @export("bv16_decode_free")
{
    s.free();
    return 0;
}

// ---- Internal functions the C library also exported -----------------------

fn Float c_gaindec(Float* lgq, short gidx, Float* lgpm, Float* prevlg, Float level, short* nggalgc,
                   Float* lg_el) @export("gaindec")
{
    return gaindec(lgq, gidx, lgpm[:LGPORDER], prevlg[:2], level, nggalgc, lg_el);
}

fn Float c_gaindec_fe(Float lgq_last, Float* lgpm) @export("gaindec_fe")
{
    return gaindec_fe(lgq_last, lgpm[:LGPORDER]);
}

fn int c_gainquan(Float* gainq, Float lg, Float* lgpm, Float* prevlg, Float level) @export("gainquan")
{
    return gainquan(gainq, lg, lgpm[:LGPORDER], prevlg[:2], level);
}

fn void c_lspquan(Float* lspq, short* lspidx, Float* lsp, Float* lsppm) @export("lspquan")
{
    lspquan(lspq[:LPCO], lspidx[:2], lsp[:LPCO], lsppm[:LPCO * LSPPORDER]);
}
