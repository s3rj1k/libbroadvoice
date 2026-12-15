// Ported from src/floating/bv16/bv16strct.h
module broadvoice::bv16;
/*****************************************************************************/

// The decoder and encoder states keep the layout of the C structs in
// src/broadvoice/private/broadvoice.h: C callers may provide their storage.
// layout.c3 checks this at compile time.

struct Decoder
{
    Float[LPCO] stsym;
    Float[LTMOFF] ltsym;
    Float[LPCO * LSPPORDER] lsppm;
    Float[LGPORDER] lgpm;
    Float[LPCO] lsplast;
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
    Float e;
    Float per;
    Float[LPCO + 1] atplc;
    Float ma_a;
    Float[2] b_prv;
    Float[XQOFF] xq;
    int pp_prv;
}

struct Encoder
{
    Float[XOFF] x; /* 8kHz down-sampled signal memory */
    Float[XDOFF] xwd; /* memory of DECF:1 decimated version of xw() */
    Float[XOFF] dq; /* quantized short-term pred error */
    Float[DFO] dfm; /* decimated xwd() filter memory */
    Float[LPCO] stpem; /* ST Pred. Error filter memory */
    Float[LPCO] stwpm; /* ST Weighting all-Pole Memory */
    Float[LPCO] stsym; /* ST Synthesis filter Memory */
    Float[MAXPP1 + FRSZ] ltsym; /* long-term synthesis filter memory */
    Float[MAXPP1 + FRSZ] ltnfm; /* long-term noise feedback filter memory */
    Float[LPCO] lsplast;
    Float[LPCO * LSPPORDER] lsppm; /* LSP Predictor Memory */
    Float[LGPORDER] lgpm;
    Float[HPO] hpfzm;
    Float[HPO] hpfpm;
    Float[2] prevlg;
    Float lmax; /* level-adaptation */
    Float lmin;
    Float lmean;
    Float x1;
    Float level;
    int cpplast; /* pitch period pf the previous frame */
    Float[LPCO + 1] old_a;
    Float[NSTORDER] stnfz;
    Float[NSTORDER] stnfp;
}

struct BitStream
{
    short[2] lspidx;
    short ppidx;
    short bqidx;
    short gidx;
    short[FRSZ / VDIM] qvidx;
}
