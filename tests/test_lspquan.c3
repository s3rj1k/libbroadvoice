// broadvoice - a library for the BroadVoice 16 and 32 codecs
//
// test_lspquan.c3 - LSP quantization of coincident LSPs, whose weights are
//                   infinite
//
// This program is free software; you can redistribute it and/or modify
// it under the terms of the GNU Lesser General Public License version 2.1,
// as published by the Free Software Foundation.
//
// This program is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
// GNU Lesser General Public License for more details.
//
// You should have received a copy of the GNU Lesser General Public
// License along with this program; if not, write to the Free Software
// Foundation, Inc., 675 Mass Ave, Cambridge, MA 02139, USA.

// For each adjacent pair made coincident, and for all LSPs equal, every
// stage must still choose a codevector inside its codebook, and the
// quantized LSPs must be finite.

module bvtest::lspquan_support;
import std::math;
import broadvoice;

const short IDX_SENTINEL = -12345;      // exposes an index never written

<*
 Evenly spread LSPs with lsp[dup] == lsp[dup + 1], or all equal for dup < 0.
*>
fn Float[broadvoice::LPCO] coincident_lsps(int dup)
{
    Float[broadvoice::LPCO] lsp;
    foreach (i, &v : lsp) *v = (Float)(i + 1) / (broadvoice::LPCO + 1);
    if (dup < 0)
    {
        lsp[..] = 0.5;
    }
    else
    {
        lsp[dup + 1] = lsp[dup];
    }
    return lsp;
}

<*
 Check the indices (against the codebook sizes) and the quantized LSPs.
*>
fn void check_quantized(int bits, int dup, short[] lspidx, int[] sizes, Float[] lspq)
{
    foreach (i, idx : lspidx)
    {
        test::@check(idx != IDX_SENTINEL, "BV%d dup %d: stage %d chose no codevector", bits, dup, i);
        test::@check(idx >= 0 && idx < sizes[i], "BV%d dup %d: stage %d index %d outside codebook [0, %d)",
                     bits, dup, i, idx, sizes[i]);
    }
    foreach (i, v : lspq)
    {
        test::@check(math::is_finite(v), "BV%d dup %d: quantized lsp[%d] is not finite", bits, dup, i);
    }
}

module broadvoice::bv16;
import bvtest::lspquan_support;

fn void lspquan_coincident_lsps() @test
{
    // Stage 2 carries a sign bit, so its index covers half the codebook
    int[2] sizes = { 128, 128 };
    for (int dup = -1; dup < LPCO - 1; dup++)
    {
        Float[LPCO] lsp = lspquan_support::coincident_lsps(dup);
        Float[LPCO] lspq;
        Float[LPCO * LSPPORDER] lsppm;
        short[2] lspidx = { lspquan_support::IDX_SENTINEL, lspquan_support::IDX_SENTINEL };
        lspquan(&lspq, &lspidx, &lsp, &lsppm);
        lspquan_support::check_quantized(16, dup, &lspidx, &sizes, &lspq);
    }
}

module broadvoice::bv32;
import bvtest::lspquan_support;

fn void lspquan_coincident_lsps() @test
{
    int[3] sizes = { 128, 32, 32 };
    for (int dup = -1; dup < LPCO - 1; dup++)
    {
        Float[LPCO] lsp = lspquan_support::coincident_lsps(dup);
        Float[LPCO] lspq;
        Float[LPCO * LSPPORDER] lsppm;
        short[3] lspidx = { lspquan_support::IDX_SENTINEL, lspquan_support::IDX_SENTINEL, lspquan_support::IDX_SENTINEL };
        lspquan(&lspq, &lspidx, &lsp, &lsppm);
        lspquan_support::check_quantized(32, dup, &lspidx, &sizes, &lspq);
    }
}
