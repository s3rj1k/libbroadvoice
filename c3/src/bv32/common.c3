// Names from the shared broadvoice module, used unqualified as in the C code.
module broadvoice::bv32;

const LPCO = broadvoice::LPCO;
const NGRD = broadvoice::NGRD;
const LSPMIN = broadvoice::LSPMIN;
const LSPMAX = broadvoice::LSPMAX;
const DLSPMIN = broadvoice::DLSPMIN;
const STBLDIM = broadvoice::STBLDIM;

alias grid = broadvoice::grid;
alias bwel = broadvoice::bwel;
alias stwal = broadvoice::stwal;

alias apfilter = broadvoice::apfilter;
alias azfilter = broadvoice::azfilter;
alias autocor = broadvoice::autocor;
alias levinson = broadvoice::levinson;
alias a2lsp = broadvoice::a2lsp;
alias lsp2a = broadvoice::lsp2a;
alias stblz_lsp = broadvoice::stblz_lsp;
alias stblchck = broadvoice::stblchck;
alias fcopy = broadvoice::fcopy;
alias fzero = broadvoice::fzero;
alias f2s = broadvoice::f2s;
alias bitstream_init = broadvoice::bitstream_init;
alias bitstream_put = broadvoice::bitstream_put;
alias bitstream_get = broadvoice::bitstream_get;
alias bitstream_flush = broadvoice::bitstream_flush;

alias cos = broadvoice::cos;
alias acos = broadvoice::acos;
alias log = broadvoice::log;
alias exp = broadvoice::exp;
alias pow = broadvoice::pow;
alias sqrt = broadvoice::sqrt;
alias fabs = broadvoice::fabs;
alias ceil = broadvoice::ceil;
alias abs = broadvoice::abs;
alias malloc = broadvoice::malloc;
alias free = broadvoice::free;
alias printf = broadvoice::printf;
