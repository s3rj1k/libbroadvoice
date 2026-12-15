#
# broadvoice - a library for the BroadVoice 16 and 32 codecs
#
# Makefile for the C3 port of the library (see README.md).
#
# Two test suites run against the C3 library:
#  - the C test suite in ../tests, built unchanged against the C ABI. It
#    needs a configured tree for the generated src/broadvoice.h and config.h:
#    run ./configure at the top level first, or point BUILDDIR at a
#    configured (out-of-tree) build.
#  - the C3 tests and tools in test/, built with the library sources.
#
#   make            build the release libraries and headers (build/)
#   make install    install them (PREFIX, LIBDIR, INCLUDEDIR, DESTDIR)
#   make check      run both test suites against the release build
#   make check-safe run them against the safe build (runtime bounds checks)
#   make tools      build the C3 tools: bvtool and the manual CLIs
#   make compare    require output byte-identical to tools/reference.sha256
#   make reference  re-record tools/reference.sha256 with the C library
#   make abi        require the shared library to export exactly exports.txt,
#                   and the public C header to match the C3 library
#   make layout     regenerate src/*/layout.c3 from the C headers
#

C3C ?= c3c
C3C_VERSION = 0.8.7
CC ?= gcc
BUILDDIR ?= ..
SRCDIR = ..
TESTDIR = $(SRCDIR)/tests
OUT = build

SOURCES := $(sort $(shell find src -name '*.c3'))

# Release version, and the shared library version: libbroadvoice.so.0.0.1
# with the SONAME libbroadvoice.so.0, as the C library's libtool
# -version-info 0:1:0. Change SO_MAJOR only for an incompatible ABI.
VERSION = 0.1.0
SO_MAJOR = 0
SO_VERSION = $(SO_MAJOR).0.1

PREFIX ?= /usr/local
LIBDIR ?= $(PREFIX)/lib
INCLUDEDIR ?= $(PREFIX)/include

# No C3 standard library: the code only calls libc and libm.
# (c3c 0.8.7 still writes a header for some library types: keep it in build/)
C3FLAGS = --no-headers --header-output $(OUT)/headers --use-stdlib=no --fp-math=strict
RELEASE = -O2 --safe=no
SAFE = -O1 --safe=yes

TEST_CFLAGS = -O2 -g -std=gnu99 -DHAVE_CONFIG_H \
              -I$(BUILDDIR) -I$(BUILDDIR)/src -I$(SRCDIR)/src \
              -I$(SRCDIR)/src/floating/common -I$(TESTDIR) \
              -fno-finite-math-only $(shell pkg-config --cflags criterion)
CRITERION_LIBS = $(shell pkg-config --libs criterion)
TEST_DATA_DIR ?= $(abspath $(SRCDIR))/test-data/broadcom/floating

TEST_SOURCES = $(TESTDIR)/test_broadvoice.c $(TESTDIR)/test_bitstream.c \
               $(TESTDIR)/test_faults.c $(TESTDIR)/test_filters.c \
               $(TESTDIR)/test_lspquan.c $(TESTDIR)/g192_bit_stream.c
BVTOOL_SOURCES = $(TESTDIR)/bvtool.c $(TESTDIR)/g192_bit_stream.c

# The C3 tests and tools use the C3 standard library
TOOL_FLAGS = --header-output $(OUT)/headers --fp-math=strict
TEST_SUPPORT = test/bvtest.c3 test/g192.c3
UNIT_SOURCES := $(sort $(wildcard test/test_*.c3))
C3_TOOLS = bvtool broadvoice_tests bv16_tests bv32_tests

# Optimization and checks of a build variant (release or safe)
variant = $(if $(filter safe,$(1)),$(SAFE),$(RELEASE))

all: lib headers

# --------------------------------------------------------------------------
# Libraries
# --------------------------------------------------------------------------

check-c3c:
	@$(C3C) --version | grep -q "Version: *$(C3C_VERSION)$$" || \
		{ echo "c3c $(C3C_VERSION) is required (found: $$($(C3C) --version | head -1))"; exit 1; }

lib: $(OUT)/release/libbroadvoice.a $(OUT)/release/libbroadvoice.so
lib-safe: $(OUT)/safe/libbroadvoice.a $(OUT)/safe/libbroadvoice.so

$(OUT)/release/libbroadvoice.a: $(SOURCES) | check-c3c
	@mkdir -p $(@D)
	$(C3C) static-lib $(C3FLAGS) $(RELEASE) $(SOURCES) -o $(basename $@)

# The shared library exports only the C names in exports.txt, not the C3
# module functions (broadvoice.*).
$(OUT)/exports.map: exports.txt
	@mkdir -p $(@D)
	{ echo '{ global:'; grep -v '^#' $< | sed 's/.*/  &;/'; echo '  local: *;'; echo '};'; } > $@

SOFLAGS = --reloc=PIC -l m -z --version-script=$(OUT)/exports.map \
          -z -soname=libbroadvoice.so.$(SO_MAJOR)

$(OUT)/release/libbroadvoice.so: $(SOURCES) $(OUT)/exports.map | check-c3c
	@mkdir -p $(@D)
	$(C3C) dynamic-lib $(C3FLAGS) $(RELEASE) $(SOFLAGS) $(SOURCES) -o $(basename $@)
	ln -sf $(@F) $(@D)/libbroadvoice.so.$(SO_MAJOR)

$(OUT)/safe/libbroadvoice.a: $(SOURCES) | check-c3c
	@mkdir -p $(@D)
	$(C3C) static-lib $(C3FLAGS) $(SAFE) $(SOURCES) -o $(basename $@)

$(OUT)/safe/libbroadvoice.so: $(SOURCES) $(OUT)/exports.map | check-c3c
	@mkdir -p $(@D)
	$(C3C) dynamic-lib $(C3FLAGS) $(SAFE) $(SOFLAGS) $(SOURCES) -o $(basename $@)
	ln -sf $(@F) $(@D)/libbroadvoice.so.$(SO_MAJOR)

# --------------------------------------------------------------------------
# Public headers (build/include/) and installation
# --------------------------------------------------------------------------

# src/broadvoice.h.in as configure fills it in on 64-bit Linux
$(OUT)/include/broadvoice.h: $(SRCDIR)/src/broadvoice.h.in
	@mkdir -p $(@D)
	sed -e 's/@BROADVOICE_USE_FIXED_POINT@/#undef BROADVOICE_USE_FIXED_POINT/' \
	    -e 's/@BROADVOICE_MISALIGNED_ACCESS_FAILS@/#undef BROADVOICE_MISALIGNED_ACCESS_FAILS/' \
	    -e 's/@BROADVOICE_USE_EXPORT_CAPABILITY@/#define BROADVOICE_USE_EXPORT_CAPABILITY 1/' \
	    -e 's/@INSERT_INTTYPES_HEADER@/#include <inttypes.h>/' \
	    -e 's/@INSERT_MATH_HEADER@/#include <math.h>/' $< > $@

# The release date and time: from SOURCE_DATE_EPOCH if set (reproducible
# builds), else now
$(OUT)/include/broadvoice/version.h: $(SRCDIR)/src/broadvoice/version.h.in
	@mkdir -p $(@D)
	when=$${SOURCE_DATE_EPOCH:+@$$SOURCE_DATE_EPOCH}; \
	sed -e "s/\$$BROADVOICE_RELEASE_DATE/$$(date -u -d "$${when:-now}" +%Y%m%d)/" \
	    -e "s/\$$BROADVOICE_RELEASE_TIME/$$(date -u -d "$${when:-now}" +%H%M%S)/" $< > $@

headers: $(OUT)/include/broadvoice.h $(OUT)/include/broadvoice/version.h

PUBLIC_HEADERS = broadvoice/bounds.h broadvoice/broadvoice.h broadvoice/private/broadvoice.h

install: lib headers
	install -d $(DESTDIR)$(LIBDIR)/pkgconfig $(DESTDIR)$(INCLUDEDIR)/broadvoice/private
	install -m 644 $(OUT)/release/libbroadvoice.a $(DESTDIR)$(LIBDIR)/
	install -m 755 $(OUT)/release/libbroadvoice.so $(DESTDIR)$(LIBDIR)/libbroadvoice.so.$(SO_VERSION)
	ln -sf libbroadvoice.so.$(SO_VERSION) $(DESTDIR)$(LIBDIR)/libbroadvoice.so.$(SO_MAJOR)
	ln -sf libbroadvoice.so.$(SO_VERSION) $(DESTDIR)$(LIBDIR)/libbroadvoice.so
	install -m 644 $(OUT)/include/broadvoice.h $(DESTDIR)$(INCLUDEDIR)/
	install -m 644 $(OUT)/include/broadvoice/version.h $(DESTDIR)$(INCLUDEDIR)/broadvoice/
	for h in $(PUBLIC_HEADERS); do install -m 644 $(SRCDIR)/src/$$h $(DESTDIR)$(INCLUDEDIR)/$$h || exit 1; done
	sed -e 's|@prefix@|$(PREFIX)|' -e 's|@exec_prefix@|$${prefix}|' \
	    -e 's|@libdir@|$(LIBDIR)|' -e 's|@includedir@|$(INCLUDEDIR)|' \
	    -e 's|@VERSION@|$(VERSION)|' $(SRCDIR)/broadvoice.pc.in > $(DESTDIR)$(LIBDIR)/pkgconfig/broadvoice.pc

# --------------------------------------------------------------------------
# The C test suite, linked against a C3 build (VARIANT = release or safe)
# --------------------------------------------------------------------------

$(OUT)/%/test_broadvoice: $(OUT)/%/libbroadvoice.a $(TEST_SOURCES)
	$(CC) $(TEST_CFLAGS) -DTEST_DATA_DIR='"$(TEST_DATA_DIR)"' $(TEST_SOURCES) $< $(CRITERION_LIBS) -lm -o $@

$(OUT)/%/test_interpose: $(OUT)/%/libbroadvoice.so $(TESTDIR)/test_interpose.c
	$(CC) $(TEST_CFLAGS) $(TESTDIR)/test_interpose.c -L$(@D) -lbroadvoice \
		-Wl,-rpath,$(abspath $(@D)) $(CRITERION_LIBS) -ldl -lm -o $@

$(OUT)/%/bvtool: $(OUT)/%/libbroadvoice.a $(BVTOOL_SOURCES)
	$(CC) $(TEST_CFLAGS) $(BVTOOL_SOURCES) $< -lm -o $@

# --------------------------------------------------------------------------
# The C3 tests and tools (build/VARIANT/c3/)
# --------------------------------------------------------------------------

$(OUT)/%/c3/unit_tests: $(SOURCES) $(TEST_SUPPORT) $(UNIT_SOURCES) | check-c3c
	@mkdir -p $(@D)
	$(C3C) compile-test --suppress-run --output-dir $(@D) $(TOOL_FLAGS) $(call variant,$*) \
		$(UNIT_SOURCES) $(TEST_SUPPORT) $(SOURCES) -o $(@F)

$(OUT)/%/c3/bvtool: test/bvtool.c3 $(SOURCES) $(TEST_SUPPORT) | check-c3c
	@mkdir -p $(@D)
	$(C3C) compile $(TOOL_FLAGS) $(call variant,$*) $< $(TEST_SUPPORT) $(SOURCES) -o $@

$(OUT)/%/c3/broadvoice_tests: test/broadvoice_tests.c3 $(SOURCES) $(TEST_SUPPORT) | check-c3c
	@mkdir -p $(@D)
	$(C3C) compile $(TOOL_FLAGS) $(call variant,$*) $< $(TEST_SUPPORT) $(SOURCES) -o $@

$(OUT)/%/c3/bv16_tests: test/bv_tests.c3 $(SOURCES) $(TEST_SUPPORT) | check-c3c
	@mkdir -p $(@D)
	$(C3C) compile $(TOOL_FLAGS) $(call variant,$*) $< $(TEST_SUPPORT) $(SOURCES) -o $@

$(OUT)/%/c3/bv32_tests: test/bv_tests.c3 $(SOURCES) $(TEST_SUPPORT) | check-c3c
	@mkdir -p $(@D)
	$(C3C) compile -D BV32 $(TOOL_FLAGS) $(call variant,$*) $< $(TEST_SUPPORT) $(SOURCES) -o $@

tools: $(addprefix $(OUT)/release/c3/,$(C3_TOOLS))

# --------------------------------------------------------------------------
# Running the tests
# --------------------------------------------------------------------------

# The C test suite, then the C3 tests; tests/bvtool_tests.sh runs with the
# C and with the C3 bvtool.
check-%: $(OUT)/%/test_broadvoice $(OUT)/%/test_interpose $(OUT)/%/bvtool \
         $(OUT)/%/c3/unit_tests $(addprefix $(OUT)/%/c3/,$(C3_TOOLS))
	$(OUT)/$*/test_broadvoice
	$(OUT)/$*/test_interpose
	BVTOOL=$(OUT)/$*/bvtool TEST_DATA_DIR=$(TEST_DATA_DIR) sh $(TESTDIR)/bvtool_tests.sh
	BROADVOICE_TEST_DATA_DIR=$(TEST_DATA_DIR) $(OUT)/$*/c3/unit_tests
	BVTOOL=$(OUT)/$*/c3/bvtool TEST_DATA_DIR=$(TEST_DATA_DIR) sh $(TESTDIR)/bvtool_tests.sh

check: check-release

# --------------------------------------------------------------------------
# Equivalence with the C library
# --------------------------------------------------------------------------

C_LIB_STATIC = $(BUILDDIR)/src/.libs/libbroadvoice.a
C_LIB_SHARED = $(BUILDDIR)/src/.libs/libbroadvoice.so

$(OUT)/c/bvtool: $(C_LIB_STATIC) $(BVTOOL_SOURCES)
	@mkdir -p $(@D)
	$(CC) $(TEST_CFLAGS) $(BVTOOL_SOURCES) $(C_LIB_STATIC) -lm -o $@

# tools/reference.sha256 holds the hashes of the C library's output for every
# case of tools/compare.sh (the same on amd64 and arm64). Both the C bvtool
# on the C3 library and the C3 bvtool must reproduce it.
compare: $(OUT)/release/bvtool $(OUT)/release/c3/bvtool
	sh tools/compare.sh check $(OUT)/release/bvtool tools/reference.sha256 $(TEST_DATA_DIR)
	sh tools/compare.sh check $(OUT)/release/c3/bvtool tools/reference.sha256 $(TEST_DATA_DIR)

reference: $(OUT)/c/bvtool
	sh tools/compare.sh record $(OUT)/c/bvtool $(TEST_DATA_DIR) > tools/reference.sha256

# The public C header against the header c3c generates for the library:
# tools/header_check.c includes both, so a public function whose types
# differ from the C3 export does not compile.
PUBLIC_HEADER = $(SRCDIR)/src/broadvoice/broadvoice.h

$(OUT)/hcheck/generated.h: $(SOURCES) | check-c3c
	@mkdir -p $(@D)
	$(C3C) static-lib --use-stdlib=no --fp-math=strict --header-output $(@D) \
		--output-dir $(@D) $(SOURCES) -o broadvoice
	mv $(@D)/broadvoice.h $@

header-check: $(OUT)/hcheck/generated.h tools/header_check.c $(PUBLIC_HEADER)
	@sed 's/\bconst //g' $(PUBLIC_HEADER) > $(OUT)/hcheck/public.h
	$(CC) -std=c11 -Wall -Werror -fsyntax-only -I$(OUT)/hcheck -I$(SRCDIR)/src tools/header_check.c
	@grep -oE '\b(bv16|bv32)_[a-z_]+\(' $(PUBLIC_HEADER) | tr -d '(' | sort -u > $(OUT)/hcheck/public.names
	@missing=$$(grep -v '^#' exports.txt | sort | comm -23 $(OUT)/hcheck/public.names -); if [ -n "$$missing" ]; then \
		echo "header-check: declared in the public header, not in exports.txt: $$missing"; exit 1; \
	fi
	@echo "header-check: the public header matches the C3 library ($$(wc -l < $(OUT)/hcheck/public.names) functions)"

# Exactly the names in exports.txt are exported, and the C library exports
# all of them too; the public header matches.
abi: $(OUT)/release/libbroadvoice.so header-check
	@grep -v '^#' exports.txt | sort > $(OUT)/abi.expected
	@nm -D --defined-only $(OUT)/release/libbroadvoice.so | awk '{print $$3}' | grep -v '^_' | sort > $(OUT)/abi.c3
	@if ! cmp -s $(OUT)/abi.expected $(OUT)/abi.c3; then \
		echo "abi: exported symbols differ (< exports.txt, > C3):"; diff $(OUT)/abi.expected $(OUT)/abi.c3; exit 1; \
	fi
	@nm -D --defined-only $(C_LIB_SHARED) | awk '{print $$3}' | sort > $(OUT)/abi.c
	@missing=$$(comm -23 $(OUT)/abi.c3 $(OUT)/abi.c); if [ -n "$$missing" ]; then \
		echo "abi: not exported by the C library: $$missing"; exit 1; \
	fi
	@echo "abi: exports.txt matches ($$(wc -l < $(OUT)/abi.c3) symbols, all in the C library)"

layout:
	python3 tools/gen_layout.py $(abspath $(BUILDDIR))

clean:
	rm -rf $(OUT)

# check-release and check-safe come from the check-% pattern rule, which make
# does not apply to .PHONY targets.
.PHONY: all lib lib-safe headers install tools check compare reference abi header-check layout clean check-c3c
.SECONDARY:
