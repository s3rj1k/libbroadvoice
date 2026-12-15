// C ABI: internal shared routines the C library also exported, with its
// signatures (src/floating/common/bvcommon.h, src/bitstream.h). Not in the
// public header.
module broadvoice;

fn void c_apfilter(Float* a, int m, Float* x, Float* y, int lg, Float* mem, short update) @export("apfilter")
{
    apfilter(a[:m + 1], x[:lg], y[:lg], mem[:m], update != 0);
}

fn void c_azfilter(Float* a, int m, Float* x, Float* y, int lg, Float* mem, short update) @export("azfilter")
{
    azfilter(a[:m + 1], x[:lg], y[:lg], mem[:m], update != 0);
}

fn void c_levinson(Float* r, Float* a, Float* old_a, int m) @export("Levinson")
{
    levinson(r[:m + 1], a[:m + 1], old_a[:m + 1]);
}

fn void c_a2lsp(Float* pc, Float* lsp, Float* old_lsp) @export("a2lsp")
{
    a2lsp(pc[:LPCO + 1], lsp[:LPCO], old_lsp[:LPCO]);
}

fn void c_stblz_lsp(Float* lsp, int order) @export("stblz_lsp")
{
    stblz_lsp(lsp[:order]);
}

fn int c_stblchck(Float* x, int vdim) @export("stblchck")
{
    return stblchck(x[:vdim]) ? 1 : 0;
}

// The C bitstream API has no buffer length: allow the bytes one call can touch.
const int MAX_FIELD_BYTES @local = 5;

fn BitstreamState* c_bitstream_init(BitstreamState* s) @export("bitstream_init")
{
    if (s == null) return null;
    s.init();
    return s;
}

fn void c_bitstream_put(BitstreamState* s, char* c, uint value, int bits) @export("bitstream_put")
{
    s.put(c[:s.pos + MAX_FIELD_BYTES], value, bits);
}

fn uint c_bitstream_get(BitstreamState* s, char* c, int bits) @export("bitstream_get")
{
    return s.get(c[:s.pos + MAX_FIELD_BYTES], bits);
}

fn void c_bitstream_flush(BitstreamState* s, char* c) @export("bitstream_flush")
{
    s.flush(c[:s.pos + 1]);
}
