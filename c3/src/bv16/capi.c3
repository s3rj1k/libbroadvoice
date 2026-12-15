// C ABI: the public API of src/broadvoice/broadvoice.h, plus the internal
// functions the C test suite calls, with the C library's signatures.
module broadvoice::bv16;

// ---- Public API (src/broadvoice/broadvoice.h) ----------------------------

fn Encoder* bv16_encode_init(Encoder* s) @export("bv16_encode_init")
{
    if (s == null)
    {
        s = (Encoder*)malloc(Encoder::size);
        if (s == null) return null;
    }
    return s.init();
}

fn Encoder* bv16_encode_new() @export("bv16_encode_new")
{
    Encoder*? s = new_encoder();
    if (catch s) return null;
    return s;
}

fn int bv16_encode(Encoder* s, char* out, short* amp, int len) @export("bv16_encode")
{
    return (int)s.encode(out[:len / 4], amp[:len]);
}

fn int bv16_encode_release(Encoder* s) @export("bv16_encode_release")
{
    return 0;
}

fn int bv16_encode_free(Encoder* s) @export("bv16_encode_free")
{
    s.free();
    return 0;
}

fn Decoder* bv16_decode_init(Decoder* s) @export("bv16_decode_init")
{
    if (s == null)
    {
        s = (Decoder*)malloc(Decoder::size);
        if (s == null) return null;
    }
    return s.init();
}

fn Decoder* bv16_decode_new() @export("bv16_decode_new")
{
    Decoder*? s = new_decoder();
    if (catch s) return null;
    return s;
}

fn int bv16_decode(Decoder* s, short* amp, char* in, int len) @export("bv16_decode")
{
    return (int)s.decode(amp[:len * 4], in[:len]);
}

fn int bv16_fillin(Decoder* s, short* amp, int len) @export("bv16_fillin")
{
    return (int)s.fillin(amp[:FRSZ]);       // always one frame
}

fn int bv16_decode_release(Decoder* s) @export("bv16_decode_release")
{
    return 0;
}

fn int bv16_decode_free(Decoder* s) @export("bv16_decode_free")
{
    s.free();
    return 0;
}

// ---- Internal functions the C test suite calls (tests/test_faults.c) -----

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
