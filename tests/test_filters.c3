// broadvoice - a library for the BroadVoice 16 and 32 codecs
//
// test_filters.c3 - the all-pole and all-zero filters against reference
//                   implementations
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
module broadvoice;
import std::math;

const ORDER @local = LPCO;
const LEN @local = 120;        // three chunks; within the filters' limit
const CHUNK @local = 40;

// A stable 8th order filter: poles at radius 0.8
const Float[ORDER + 1] COEFFS @local = { 1.0, -0.8, 0.32, -0.1, 0.05, -0.02, 0.01, -0.005, 0.002 };

fn void make_input(Float[] x) @local
{
    uint seed = 777;
    foreach (&v : x)
    {
        seed = seed * 1664525 + 1013904223;
        *v = (Float)((int)(seed >> 16) - 32768);
    }
}

fn void reference_allpole(Float[] a, Float[] x, Float[] y) @local
{
    for (int n = 0; n < x.len; n++)
    {
        y[n] = x[n];
        for (int i = 1; i <= ORDER && i <= n; i++) y[n] -= a[i] * y[n - i];
    }
}

fn void reference_allzero(Float[] a, Float[] x, Float[] y) @local
{
    for (int n = 0; n < x.len; n++)
    {
        y[n] = 0.0;
        for (int i = 0; i <= ORDER && i <= n; i++) y[n] += a[i] * x[n - i];
    }
}

fn void check_close(Float[] got, Float[] want, String what) @local
{
    foreach (n, w : want)
    {
        test::@check(math::abs(got[n] - w) <= 1e-9 * (1.0 + math::abs(w)),
                     "%s: sample %d is %.12g, expected %.12g", what, n, got[n], w);
    }
}

fn void allpole_matches_reference() @test
{
    Float[ORDER + 1] a = COEFFS;
    Float[LEN] x;
    Float[LEN] y;
    Float[LEN] want;
    Float[ORDER] mem;
    make_input(&x);
    reference_allpole(&a, &x, &want);
    apfilter(&a, &x, &y, &mem, true);
    check_close(&y, &want, "apfilter");
}

fn void allzero_matches_reference() @test
{
    Float[ORDER + 1] a = COEFFS;
    Float[LEN] x;
    Float[LEN] y;
    Float[LEN] want;
    Float[ORDER] mem;
    make_input(&x);
    reference_allzero(&a, &x, &want);
    azfilter(&a, &x, &y, &mem, true);
    check_close(&y, &want, "azfilter");
}

// Filtering in chunks, carrying the memory, must equal filtering in one go
fn void chunked_matches_one_shot() @test
{
    Float[ORDER + 1] a = COEFFS;
    Float[LEN] x;
    Float[LEN] y_ap;
    Float[LEN] y_az;
    Float[LEN] want_ap;
    Float[LEN] want_az;
    Float[ORDER] mem_ap;
    Float[ORDER] mem_az;
    make_input(&x);
    reference_allpole(&a, &x, &want_ap);
    reference_allzero(&a, &x, &want_az);
    for (int n = 0; n < LEN; n += CHUNK)
    {
        apfilter(&a, x[n:CHUNK], y_ap[n:CHUNK], &mem_ap, true);
        azfilter(&a, x[n:CHUNK], y_az[n:CHUNK], &mem_az, true);
    }
    check_close(&y_ap, &want_ap, "chunked apfilter");
    check_close(&y_az, &want_az, "chunked azfilter");
}

// update = false must give the same output but leave the memory untouched,
// so filtering the same chunk again gives the same result.
fn void no_update_preserves_memory() @test
{
    Float[ORDER + 1] a = COEFFS;
    Float[LEN] x;
    Float[CHUNK] y1;
    Float[CHUNK] y2;
    Float[ORDER] mem_ap;
    Float[ORDER] mem_az;
    make_input(&x);
    // Prime the memories with a first chunk
    apfilter(&a, x[:CHUNK], &y1, &mem_ap, true);
    azfilter(&a, x[:CHUNK], &y1, &mem_az, true);
    Float[ORDER] saved_ap = mem_ap;
    Float[ORDER] saved_az = mem_az;

    apfilter(&a, x[CHUNK:CHUNK], &y1, &mem_ap, false);
    test::@check(mem_ap == saved_ap, "apfilter changed its memory with update = false");
    apfilter(&a, x[CHUNK:CHUNK], &y2, &mem_ap, true);
    check_close(&y1, &y2, "apfilter update false vs true");

    azfilter(&a, x[CHUNK:CHUNK], &y1, &mem_az, false);
    test::@check(mem_az == saved_az, "azfilter changed its memory with update = false");
    azfilter(&a, x[CHUNK:CHUNK], &y2, &mem_az, true);
    check_close(&y1, &y2, "azfilter update false vs true");
}

// Filtering zero samples must leave the filter memory as it was
fn void zero_length_keeps_memory() @test
{
    Float[ORDER + 1] a = COEFFS;
    Float[ORDER] saved;
    foreach (i, &v : saved) *v = (Float)(i + 1);
    Float[ORDER] mem_ap = saved;
    Float[ORDER] mem_az = saved;
    Float[] none;
    apfilter(&a, none, none, &mem_ap, true);
    test::@check(mem_ap == saved, "apfilter changed its memory when filtering 0 samples");
    azfilter(&a, none, none, &mem_az, true);
    test::@check(mem_az == saved, "azfilter changed its memory when filtering 0 samples");
}
