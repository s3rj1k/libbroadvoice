// C ABI: the public API of src/broadvoice/broadvoice.h, plus the internal
// functions the C test suite calls, with the C library's signatures.
module broadvoice::bv32;

// ---- Public API (src/broadvoice/broadvoice.h) ----------------------------

fn Encoder* bv32_encode_init(Encoder* s) @export("bv32_encode_init")
{
    if (s == null)
    {
        s = (Encoder*)malloc(Encoder::size);
        if (s == null) return null;
    }
    return s.init();
}

fn Encoder* bv32_encode_new() @export("bv32_encode_new")
{
    Encoder*? s = new_encoder();
    if (catch s) return null;
    return s;
}

fn int bv32_encode(Encoder* s, char* out, short* amp, int len) @export("bv32_encode")
{
    return (int)s.encode(out[:len / 4], amp[:len]);
}

fn int bv32_encode_release(Encoder* s) @export("bv32_encode_release")
{
    return 0;
}

fn int bv32_encode_free(Encoder* s) @export("bv32_encode_free")
{
    s.free();
    return 0;
}

fn Decoder* bv32_decode_init(Decoder* s) @export("bv32_decode_init")
{
    if (s == null)
    {
        s = (Decoder*)malloc(Decoder::size);
        if (s == null) return null;
    }
    return s.init();
}

fn Decoder* bv32_decode_new() @export("bv32_decode_new")
{
    Decoder*? s = new_decoder();
    if (catch s) return null;
    return s;
}

fn int bv32_decode(Decoder* s, short* amp, char* in, int len) @export("bv32_decode")
{
    return (int)s.decode(amp[:len * 4], in[:len]);
}

fn int bv32_fillin(Decoder* s, short* amp, int len) @export("bv32_fillin")
{
    return (int)s.fillin(amp[:FRSZ]);       // always one frame
}

fn int bv32_decode_release(Decoder* s) @export("bv32_decode_release")
{
    return 0;
}

fn int bv32_decode_free(Decoder* s) @export("bv32_decode_free")
{
    s.free();
    return 0;
}

// ---- Internal functions the C test suite calls (tests/test_faults.c) -----

fn Float c_gaindec(Float* lgq, short gidx, Float* lgpm, Float* prevlg, Float level, short* nclglim,
                   short lctimer) @export("bv32_gaindec")
{
    return gaindec(lgq, gidx, lgpm[:LGPORDER], prevlg[:2], level, nclglim, lctimer);
}

fn int c_gainquan(Float* gainq, Float lg, Float* lgpm, Float* prevlg, Float level) @export("bv32_gainquan")
{
    return gainquan(gainq, lg, lgpm[:LGPORDER], prevlg[:2], level);
}

fn void c_lspquan(Float* lspq, short* lspidx, Float* lsp, Float* lsppm) @export("bv32_lspquan")
{
    lspquan(lspq[:LPCO], lspidx[:3], lsp[:LPCO], lsppm[:LPCO * LSPPORDER]);
}

fn int c_bitpack(char* out, BitStream* bs) @export("bv32_bitpack")
{
    return (int)bs.pack(out[:BYTES_PER_FRAME]);
}
