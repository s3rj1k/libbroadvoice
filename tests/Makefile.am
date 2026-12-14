##
## broadvoice - a library for the BroadVoice 16 and 32 codecs
##
## Makefile.am -- Process this file with automake to produce Makefile.in
##
## This program is free software; you can redistribute it and/or modify
## it under the terms of the GNU General Public License version 2, as
## published by the Free Software Foundation.
##
## This program is distributed in the hope that it will be useful,
## but WITHOUT ANY WARRANTY; without even the implied warranty of
## MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
## GNU General Public License for more details.
##
## You should have received a copy of the GNU General Public License
## along with this program; if not, write to the Free Software
## Foundation, Inc., 675 Mass Ave, Cambridge, MA 02139, USA.
##
## $Id: Makefile.am,v 1.2 2009/11/20 13:12:23 steveu Exp $

# The library is built with -ffast-math, which lets the compiler assume no
# NaN or infinity exists and fold isfinite()/isnan()/isinf() to constants.
# Test code must be able to detect them, so keep them meaningful here.
AM_CFLAGS = $(COMP_VENDOR_CFLAGS) -fno-finite-math-only
AM_LDFLAGS = $(COMP_VENDOR_LDFLAGS)
AM_CPPFLAGS = -I$(top_builddir)/src -I$(top_srcdir)/src

MAINTAINERCLEANFILES = Makefile.in

noinst_HEADERS = g192_bit_stream.h \
                 timing.h

# Manual encode/decode command line tools
noinst_PROGRAMS = broadvoice_tests bv16_tests bv32_tests bvtool

broadvoice_tests_SOURCES = broadvoice_tests.c g192_bit_stream.c
broadvoice_tests_LDADD = $(top_builddir)/src/libbroadvoice.la

bv16_tests_SOURCES = bv16_tests.c g192_bit_stream.c
bv16_tests_LDADD = $(top_builddir)/src/libbroadvoice.la

bv32_tests_SOURCES = bv32_tests.c g192_bit_stream.c
bv32_tests_LDADD = $(top_builddir)/src/libbroadvoice.la

# Signal generator and encoder/decoder exposing every public codec setting
bvtool_SOURCES = bvtool.c g192_bit_stream.c
bvtool_LDADD = $(top_builddir)/src/libbroadvoice.la -lm

# Criterion test suite, run with "make check"
check_PROGRAMS = test_broadvoice
TESTS = test_broadvoice bvtool_tests.sh
EXTRA_DIST = bvtool_tests.sh
AM_TESTS_ENVIRONMENT = BVTOOL=./bvtool$(EXEEXT); \
                       TEST_DATA_DIR="$(abs_top_srcdir)/test-data/broadcom/$(BROADVOICE_VECTORS_FOR_TESTS)"; \
                       export BVTOOL TEST_DATA_DIR;

test_broadvoice_SOURCES = test_broadvoice.c test_bitstream.c test_faults.c test_filters.c test_lspquan.c g192_bit_stream.c
test_broadvoice_CPPFLAGS = $(AM_CPPFLAGS) \
                           -I$(top_srcdir)/src/floating/common \
                           -DTEST_DATA_DIR="\"$(abs_top_srcdir)/test-data/broadcom/$(BROADVOICE_VECTORS_FOR_TESTS)\""
test_broadvoice_CFLAGS = $(AM_CFLAGS) $(CRITERION_CFLAGS)
test_broadvoice_LDADD = $(top_builddir)/src/libbroadvoice.la $(CRITERION_LIBS) -lm

# Tests that replace library tables by symbol interposition. This only works
# against a shared libbroadvoice, and affects the whole process, so it is a
# separate program.
if COND_SHARED
check_PROGRAMS += test_interpose
TESTS += test_interpose
endif

test_interpose_SOURCES = test_interpose.c
test_interpose_CPPFLAGS = $(AM_CPPFLAGS) -I$(top_srcdir)/src/floating/common
test_interpose_CFLAGS = $(AM_CFLAGS) $(CRITERION_CFLAGS)
test_interpose_LDADD = $(top_builddir)/src/libbroadvoice.la $(CRITERION_LIBS) -ldl
