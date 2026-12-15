// Generated from the C headers of the original C library (by a script
// removed with it): the original C layout, frozen. tools/gen_headers.c3
// writes the private header from the structs; these checks keep C callers,
// which allocate and pass them, working if a struct changes by mistake.
module broadvoice::bv16;

$assert(Encoder::size == 6656);
$assert(Encoder::members.len == 24);
$assert(Encoder::members[0].offset == 0); // x
$assert(Encoder::members[1].offset == 1104); // xwd
$assert(Encoder::members[2].offset == 1544); // dq
$assert(Encoder::members[3].offset == 2648); // dfm
$assert(Encoder::members[4].offset == 2680); // stpem
$assert(Encoder::members[5].offset == 2744); // stwpm
$assert(Encoder::members[6].offset == 2808); // stsym
$assert(Encoder::members[7].offset == 2872); // ltsym
$assert(Encoder::members[8].offset == 4296); // ltnfm
$assert(Encoder::members[9].offset == 5720); // lsplast
$assert(Encoder::members[10].offset == 5784); // lsppm
$assert(Encoder::members[11].offset == 6296); // lgpm
$assert(Encoder::members[12].offset == 6360); // hpfzm
$assert(Encoder::members[13].offset == 6376); // hpfpm
$assert(Encoder::members[14].offset == 6392); // prevlg
$assert(Encoder::members[15].offset == 6408); // lmax
$assert(Encoder::members[16].offset == 6416); // lmin
$assert(Encoder::members[17].offset == 6424); // lmean
$assert(Encoder::members[18].offset == 6432); // x1
$assert(Encoder::members[19].offset == 6440); // level
$assert(Encoder::members[20].offset == 6448); // cpplast
$assert(Encoder::members[21].offset == 6456); // old_A
$assert(Encoder::members[22].offset == 6528); // stnfz
$assert(Encoder::members[23].offset == 6592); // stnfp

$assert(Decoder::size == 3144);
$assert(Decoder::members.len == 25);
$assert(Decoder::members[0].offset == 0); // stsym
$assert(Decoder::members[1].offset == 64); // ltsym
$assert(Decoder::members[2].offset == 1168); // lsppm
$assert(Decoder::members[3].offset == 1680); // lgpm
$assert(Decoder::members[4].offset == 1744); // lsplast
$assert(Decoder::members[5].offset == 1808); // prevlg
$assert(Decoder::members[6].offset == 1824); // lmax
$assert(Decoder::members[7].offset == 1832); // lmin
$assert(Decoder::members[8].offset == 1840); // lmean
$assert(Decoder::members[9].offset == 1848); // x1
$assert(Decoder::members[10].offset == 1856); // level
$assert(Decoder::members[11].offset == 1864); // pp_last
$assert(Decoder::members[12].offset == 1866); // ngfae
$assert(Decoder::members[13].offset == 1872); // bq_last
$assert(Decoder::members[14].offset == 1896); // nggalgc
$assert(Decoder::members[15].offset == 1904); // estl_alpha_min
$assert(Decoder::members[16].offset == 1912); // cfecount
$assert(Decoder::members[17].offset == 1916); // idum
$assert(Decoder::members[18].offset == 1920); // E
$assert(Decoder::members[19].offset == 1928); // per
$assert(Decoder::members[20].offset == 1936); // atplc
$assert(Decoder::members[21].offset == 2008); // ma_a
$assert(Decoder::members[22].offset == 2016); // b_prv
$assert(Decoder::members[23].offset == 2032); // xq
$assert(Decoder::members[24].offset == 3136); // pp_prv

$assert(BitStream::size == 30);
$assert(BitStream::members.len == 5);
$assert(BitStream::members[0].offset == 0); // lspidx
$assert(BitStream::members[1].offset == 4); // ppidx
$assert(BitStream::members[2].offset == 6); // bqidx
$assert(BitStream::members[3].offset == 8); // gidx
$assert(BitStream::members[4].offset == 10); // qvidx
