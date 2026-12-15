// Generated from the C headers of the original C library (by a script
// removed with it). layout_check.py checks the installed private header.
// The C3 structs must keep the exact C layout, because C callers
// allocate and pass them (see broadvoice/private/broadvoice.h).
module broadvoice;

$assert(BitstreamState::size == 12);
$assert(BitstreamState::members.len == 3);
$assert(BitstreamState::members[0].offset == 0); // bitstream
$assert(BitstreamState::members[1].offset == 4); // residue
$assert(BitstreamState::members[2].offset == 8); // pos
