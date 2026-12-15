// Ported from src/floating/common/a2lsp.c
module broadvoice;
/*
 * broadvoice - a library for the BroadVoice 16 and 32 codecs
 *
 * a2lsp.c -
 *
 * Adapted by Steve Underwood <steveu@coppice.org> from code which is
 * Copyright 2000-2009 Broadcom Corporation
 *
 * All rights reserved.
 *
 * This program is free software; you can redistribute it and/or modify
 * it under the terms of the GNU Lesser General Public License version 2.1,
 * as published by the Free Software Foundation.
 *
 * This program is distributed in the hope that it will be useful,
 * but WITHOUT ANY WARRANTY; without even the implied warranty of
 * MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
 * GNU Lesser General Public License for more details.
 *
 * You should have received a copy of the GNU Lesser General Public
 * License along with this program; if not, write to the Free Software
 * Foundation, Inc., 675 Mass Ave, Cambridge, MA 02139, USA.
 *
 * $Id: a2lsp.c,v 1.1.1.1 2009/11/19 12:10:48 steveu Exp $
 */

const Float PI @local = 3.14159265358979;
const int NAB @local = (LPCO >> 1) + 1;
const int NBIS @local = 4;          /* number of bisections */

/*----------------------------------------------------------------------------
 * a2lsp - Convert predictor coefficients to line spectral pairs
 *
 * The prediction error filter polynomial is split into a symmetric and an
 * antisymmetric polynomial whose roots lie on the unit circle and interlace;
 * those roots are the line spectral pairs. Both polynomials are expressed as
 * series of Chebyshev polynomials T(n, x) with x = cos(w), and their roots are
 * found by sampling on a trained grid, bisecting each interval with a sign
 * change, and interpolating linearly. If not all LPCO roots are found (the
 * filter is not minimum phase), the previous frame's LSPs are kept.
 *---------------------------------------------------------------------------*/
<*
 @param [in] pc : "the LPCO + 1 predictor coefficients"
 @param [inout] lsp : "the LPCO line spectral pairs"
 @param [inout] old_lsp : "the previous frame's LSPs (used if no solution)"
 @require pc.len == LPCO + 1 && lsp.len == LPCO && old_lsp.len == LPCO
*>
fn void a2lsp(Float[] pc, Float[] lsp, Float[] old_lsp)
{
    Float[NAB] fa @noinit;
    Float[NAB] fb @noinit;
    Float[NAB] ta @noinit;
    Float[NAB] tb @noinit;

    // Ga(D) and Gb(D), less the trivial roots at D = +1 and -1
    fa[0] = 1.0;
    fb[0] = 1.0;
    for (int i = 1, int j = LPCO; i <= LPCO / 2; i++, j--)
    {
        fa[i] = pc[i] + pc[j] - fa[i - 1];
        fb[i] = pc[i] - pc[j] + fb[i - 1];
    }

    // Chebyshev series coefficients: ta(0) = fa(Nc-1), ta(n) = 2 fa(Nc-1-n)
    ta[0] = fa[NAB - 1];
    tb[0] = fb[NAB - 1];
    for (int i = 1, int j = NAB - 2; i < NAB; i++, j--)
    {
        ta[i] = 2.0 * fa[j];
        tb[i] = 2.0 * fb[j];
    }

    // The roots alternate between Ta(x) and Tb(x): search them in turn
    bool on_a = true;
    int nf = 0;
    Float xroot = 2.0;
    int ngrd = 0;
    Float xlow = GRID[0];
    Float ylow = cheb_eval(xlow, &ta);

    while (ngrd < NGRD - 1 && nf < LPCO)
    {
        // next trial point
        ngrd++;
        Float xhigh = xlow;
        Float yhigh = ylow;
        xlow = GRID[ngrd];
        ylow = cheb_eval(xlow, on_a ? &ta : &tb);

        if (ylow * yhigh <= 0.0)
        {
            // bisect the interval containing the sign change
            Float dx = xhigh - xlow;
            Float xmid;
            for (int i = 1; i <= NBIS; i++)
            {
                dx = 0.5 * dx;
                xmid = xlow + dx;
                Float ymid = cheb_eval(xmid, on_a ? &ta : &tb);
                if (ylow * ymid <= 0.0)
                {
                    yhigh = ymid;
                }
                else
                {
                    ylow = ymid;
                    xlow = xmid;
                }
            }

            // linear interpolation in the subinterval with the sign change
            // (take care if yhigh = ylow = 0)
            if (yhigh != ylow)
            {
                xmid = xlow + dx * ylow / (ylow - yhigh);
            }
            else
            {
                xmid = xlow + dx;
            }

            lsp[nf] = acos(xmid) / PI;
            nf++;

            // Continue with the other polynomial from this root. If both
            // polynomials have a root here, step past it so as not to find
            // the same root again.
            if (xmid >= xroot) xmid = xlow - dx;
            xroot = xmid;
            on_a = !on_a;
            xlow = xmid;
            ylow = cheb_eval(xlow, on_a ? &ta : &tb);
        }
    }

    if (nf != LPCO)
    {
        printf("\nWARNING: a2lsp failed to find all lsp nf=%d LPCO=%d\n", nf, LPCO);
        lsp[..] = old_lsp[..];
    }
    else
    {
        old_lsp[..] = lsp[..];
    }
}

<*
 Evaluate a Chebyshev series sum(c[n]*T(n, x), n = 0 .. nd2) with the
 Clenshaw recurrence, where nd2 = c.len - 1.
*>
fn Float cheb_eval(Float x, Float[] c) @private
{
    Float[NAB] b @noinit;
    int nd2 = (int)c.len - 1;

    Float t = x * 2;
    b[0] = c[nd2];
    b[1] = c[nd2 - 1] + t * b[0];
    for (int i = 2; i < nd2; i++) b[i] = c[nd2 - i] - b[i - 2] + t * b[i - 1];
    return c[0] - b[nd2 - 2] + x * b[nd2 - 1];
}
