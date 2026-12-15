module broadvoice::bv16;

// Names from the shared broadvoice module, used unqualified as in the C code.

const LPCO = broadvoice::LPCO;
const NGRD = broadvoice::NGRD;
const LSPMIN = broadvoice::LSPMIN;
const LSPMAX = broadvoice::LSPMAX;
const DLSPMIN = broadvoice::DLSPMIN;
const STBLDIM = broadvoice::STBLDIM;
const BWEL = broadvoice::BWEL;
const STWAL = broadvoice::STWAL;

const OUT_OF_MEMORY = broadvoice::OUT_OF_MEMORY;

alias apfilter = broadvoice::apfilter;
alias azfilter = broadvoice::azfilter;
alias autocor = broadvoice::autocor;
alias levinson = broadvoice::levinson;
alias a2lsp = broadvoice::a2lsp;
alias lsp2a = broadvoice::lsp2a;
alias stblz_lsp = broadvoice::stblz_lsp;
alias stblchck = broadvoice::stblchck;
alias f2s = broadvoice::f2s;

alias log = broadvoice::log;
alias pow = broadvoice::pow;
alias sqrt = broadvoice::sqrt;
alias fabs = broadvoice::fabs;
alias abs = broadvoice::abs;
alias malloc = broadvoice::malloc;
alias free = broadvoice::free;
alias printf = broadvoice::printf;
