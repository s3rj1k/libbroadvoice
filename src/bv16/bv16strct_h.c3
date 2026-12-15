// Ported from src/floating/bv16/bv16strct.h
module broadvoice::bv16;
/*****************************************************************************/

// The decoder and encoder states keep the layout of the C structs in
// broadvoice/private/broadvoice.h, which tools/gen_headers.c3 writes from
// them (the @tag("c_...") attributes give the C names): C callers may
// provide their storage. layout.c3 checks the layout at compile time.

struct Decoder @tag("c_struct", "bv16_decode_state_s") @tag("c_typedef", "bv16_decode_state_t")
{
    Float[LPCO] stsym @tag("c_len", "LPCO");
    Float[LTMOFF] ltsym @tag("c_len", "BV16_LTMOFF");
    Float[LPCO * LSPPORDER] lsppm @tag("c_len", "LPCO*BV16_LSPPORDER");
    Float[LGPORDER] lgpm @tag("c_len", "BV16_LGPORDER");
    Float[LPCO] lsplast @tag("c_len", "LPCO");
    Float[2] prevlg;
    Float lmax; /* level-adaptation */
    Float lmin;
    Float lmean;
    Float x1;
    Float level;
    short pp_last;
    short ngfae;
    Float[3] bq_last;
    short nggalgc;
    Float estl_alpha_min;
    short cfecount;
    uint idum;
    Float e @tag("c_name", "E");
    Float per;
    Float[LPCO + 1] atplc @tag("c_len", "LPCO + 1");
    Float ma_a;
    Float[2] b_prv;
    Float[XQOFF] xq @tag("c_len", "BV16_XQOFF");
    int pp_prv;
}

struct Encoder @tag("c_struct", "bv16_encode_state_s") @tag("c_typedef", "bv16_encode_state_t")
{
    Float[XOFF] x @tag("c_len", "BV16_XOFF"); /* 8kHz down-sampled signal memory */
    Float[XDOFF] xwd @tag("c_len", "BV16_XDOFF"); /* memory of DECF:1 decimated version of xw() */
    Float[XOFF] dq @tag("c_len", "BV16_XOFF"); /* quantized short-term pred error */
    Float[DFO] dfm @tag("c_len", "DFO"); /* decimated xwd() filter memory */
    Float[LPCO] stpem @tag("c_len", "LPCO"); /* ST Pred. Error filter memory */
    Float[LPCO] stwpm @tag("c_len", "LPCO"); /* ST Weighting all-Pole Memory */
    Float[LPCO] stsym @tag("c_len", "LPCO"); /* ST Synthesis filter Memory */
    Float[MAXPP1 + FRSZ] ltsym @tag("c_len", "BV16_MAXPP + 1 + BV16_FRSZ"); /* long-term synthesis filter memory */
    Float[MAXPP1 + FRSZ] ltnfm @tag("c_len", "BV16_MAXPP + 1 + BV16_FRSZ"); /* long-term noise feedback filter memory */
    Float[LPCO] lsplast @tag("c_len", "LPCO");
    Float[LPCO * LSPPORDER] lsppm @tag("c_len", "LPCO*BV16_LSPPORDER"); /* LSP Predictor Memory */
    Float[LGPORDER] lgpm @tag("c_len", "BV16_LGPORDER");
    Float[HPO] hpfzm @tag("c_len", "HPO");
    Float[HPO] hpfpm @tag("c_len", "HPO");
    Float[2] prevlg;
    Float lmax; /* level-adaptation */
    Float lmin;
    Float lmean;
    Float x1;
    Float level;
    int cpplast; /* pitch period pf the previous frame */
    Float[LPCO + 1] old_a @tag("c_name", "old_A") @tag("c_len", "LPCO + 1");
    Float[NSTORDER] stnfz @tag("c_len", "BV16_NSTORDER");
    Float[NSTORDER] stnfp @tag("c_len", "BV16_NSTORDER");
}

struct BitStream
{
    short[2] lspidx;
    short ppidx;
    short bqidx;
    short gidx;
    short[FRSZ / VDIM] qvidx;
}
