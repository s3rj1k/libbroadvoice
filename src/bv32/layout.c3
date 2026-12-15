// Generated from the C headers of the original C library (by a script
// removed with it): the original C layout, frozen. tools/gen_headers.c3
// writes the private header from the structs; these checks keep C callers,
// which allocate and pass them, working if a struct changes by mistake.
module broadvoice::bv32;

$assert(Encoder::size == 11384);
$assert(Encoder::members.len == 23);
$assert(Encoder::members[0].offset == 0); // x
$assert(Encoder::members[1].offset == 2128); // xwd
$assert(Encoder::members[2].offset == 2560); // dq
$assert(Encoder::members[3].offset == 4688); // dfm
$assert(Encoder::members[4].offset == 4720); // stpem
$assert(Encoder::members[5].offset == 4784); // stwpm
$assert(Encoder::members[6].offset == 4848); // stnfm
$assert(Encoder::members[7].offset == 4912); // stsym
$assert(Encoder::members[8].offset == 4976); // ltsym
$assert(Encoder::members[9].offset == 7744); // ltnfm
$assert(Encoder::members[10].offset == 10512); // lsplast
$assert(Encoder::members[11].offset == 10576); // lsppm
$assert(Encoder::members[12].offset == 11088); // lgpm
$assert(Encoder::members[13].offset == 11216); // hpfzm
$assert(Encoder::members[14].offset == 11232); // hpfpm
$assert(Encoder::members[15].offset == 11248); // prevlg
$assert(Encoder::members[16].offset == 11264); // lmax
$assert(Encoder::members[17].offset == 11272); // lmin
$assert(Encoder::members[18].offset == 11280); // lmean
$assert(Encoder::members[19].offset == 11288); // x1
$assert(Encoder::members[20].offset == 11296); // level
$assert(Encoder::members[21].offset == 11304); // cpplast
$assert(Encoder::members[22].offset == 11312); // allast

$assert(Decoder::size == 3120);
$assert(Decoder::members.len == 24);
$assert(Decoder::members[0].offset == 0); // stsym
$assert(Decoder::members[1].offset == 64); // ltsym
$assert(Decoder::members[2].offset == 2192); // lsppm
$assert(Decoder::members[3].offset == 2704); // lgpm
$assert(Decoder::members[4].offset == 2832); // lsplast
$assert(Decoder::members[5].offset == 2896); // dezfm
$assert(Decoder::members[6].offset == 2904); // depfm
$assert(Decoder::members[7].offset == 2912); // cfecount
$assert(Decoder::members[8].offset == 2916); // idum
$assert(Decoder::members[9].offset == 2920); // E
$assert(Decoder::members[10].offset == 2928); // scplcg
$assert(Decoder::members[11].offset == 2936); // per
$assert(Decoder::members[12].offset == 2944); // atplc
$assert(Decoder::members[13].offset == 3016); // pp_last
$assert(Decoder::members[14].offset == 3024); // prevlg
$assert(Decoder::members[15].offset == 3040); // lgq_last
$assert(Decoder::members[16].offset == 3048); // bq_last
$assert(Decoder::members[17].offset == 3072); // lmax
$assert(Decoder::members[18].offset == 3080); // lmin
$assert(Decoder::members[19].offset == 3088); // lmean
$assert(Decoder::members[20].offset == 3096); // x1
$assert(Decoder::members[21].offset == 3104); // level
$assert(Decoder::members[22].offset == 3112); // nclglim
$assert(Decoder::members[23].offset == 3114); // lctimer

$assert(BitStream::size == 54);
$assert(BitStream::members.len == 5);
$assert(BitStream::members[0].offset == 0); // lspidx
$assert(BitStream::members[1].offset == 6); // ppidx
$assert(BitStream::members[2].offset == 8); // bqidx
$assert(BitStream::members[3].offset == 10); // gidx
$assert(BitStream::members[4].offset == 14); // qvidx
