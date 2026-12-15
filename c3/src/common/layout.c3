// Generated from the C headers of the original C library (by a script
// removed with it): the original C layout, frozen. tools/gen_headers.c3
// writes the private header from the structs; these checks keep C callers,
// which allocate and pass them, working if a struct changes by mistake.
module broadvoice;

$assert(BitstreamState::size == 12);
$assert(BitstreamState::members.len == 3);
$assert(BitstreamState::members[0].offset == 0); // bitstream
$assert(BitstreamState::members[1].offset == 4); // residue
$assert(BitstreamState::members[2].offset == 8); // pos
