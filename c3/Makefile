#
# broadvoice - a library for the BroadVoice 16 and 32 codecs
#
# Makefile for the library, which is written in C3 (see README.md).
#
# Tests:
#  - the C3 tests and tools in test/, built with the library sources, and
#    ../tests/bvtool_tests.sh with the C3 bvtool.
#  - ../tests/test_capi.c: a C program, built from the public headers and
#    linked against the shared library as C users are, which checks that the
#    C ABI works and gives the original C library's output.
#
#   make            build the release libraries and headers (build/)
#   make install    install them (PREFIX, LIBDIR, INCLUDEDIR, DESTDIR)
#   make check      run both test suites against the release build
#   make check-safe run them against the safe build (runtime bounds checks)
#   make tools      build the C3 tools: bvtool and the manual CLIs
#   make compare    require output byte-identical to tools/reference.sha256
#   make abi        require the shared library to export exactly exports.txt,
#                   and the generated C headers to match the C3 library
#   make fetch-test-data  download the Broadcom reference vectors
#

C3C ?= c3c
C3C_VERSION = 0.8.7
CC ?= gcc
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

# test_capi.c sees the headers as installed: build/include/ (generated) and
# ../src (the rest of the public headers)
TEST_CFLAGS = -O2 -std=c99 -Wall -Wextra -Werror -I$(OUT)/include -I$(SRCDIR)/src
TEST_DATA_DIR ?= $(abspath $(SRCDIR))/test-data/broadcom/floating
GENERATED_HEADERS = $(OUT)/include/broadvoice.h $(OUT)/include/broadvoice/version.h \
                    $(OUT)/include/broadvoice/broadvoice.h \
                    $(OUT)/include/broadvoice/private/broadvoice.h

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

# The API and state struct headers, written by tools/gen_headers.c3 from the
# C3 declarations and their @tag("c_...") attributes
$(OUT)/gen/gen_headers: tools/gen_headers.c3 $(SOURCES) | check-c3c
	@mkdir -p $(@D)
	$(C3C) compile --header-output $(OUT)/headers --fp-math=strict $< $(SOURCES) -o $@

$(OUT)/include/broadvoice/broadvoice.h: $(OUT)/gen/gen_headers
	@mkdir -p $(@D)
	$< public > $@.tmp && mv $@.tmp $@

$(OUT)/include/broadvoice/private/broadvoice.h: $(OUT)/gen/gen_headers
	@mkdir -p $(@D)
	$< private > $@.tmp && mv $@.tmp $@

headers: $(GENERATED_HEADERS)

install: lib headers
	install -d $(DESTDIR)$(LIBDIR)/pkgconfig $(DESTDIR)$(INCLUDEDIR)/broadvoice/private
	install -m 644 $(OUT)/release/libbroadvoice.a $(DESTDIR)$(LIBDIR)/
	install -m 755 $(OUT)/release/libbroadvoice.so $(DESTDIR)$(LIBDIR)/libbroadvoice.so.$(SO_VERSION)
	ln -sf libbroadvoice.so.$(SO_VERSION) $(DESTDIR)$(LIBDIR)/libbroadvoice.so.$(SO_MAJOR)
	ln -sf libbroadvoice.so.$(SO_VERSION) $(DESTDIR)$(LIBDIR)/libbroadvoice.so
	install -m 644 $(OUT)/include/broadvoice.h $(DESTDIR)$(INCLUDEDIR)/
	install -m 644 $(OUT)/include/broadvoice/version.h $(OUT)/include/broadvoice/broadvoice.h \
		$(SRCDIR)/src/broadvoice/bounds.h $(DESTDIR)$(INCLUDEDIR)/broadvoice/
	install -m 644 $(OUT)/include/broadvoice/private/broadvoice.h $(DESTDIR)$(INCLUDEDIR)/broadvoice/private/
	sed -e 's|@prefix@|$(PREFIX)|' -e 's|@exec_prefix@|$${prefix}|' \
	    -e 's|@libdir@|$(LIBDIR)|' -e 's|@includedir@|$(INCLUDEDIR)|' \
	    -e 's|@VERSION@|$(VERSION)|' $(SRCDIR)/broadvoice.pc.in > $(DESTDIR)$(LIBDIR)/pkgconfig/broadvoice.pc

# --------------------------------------------------------------------------
# The C ABI test, linked against a build's shared library (VARIANT =
# release or safe)
# --------------------------------------------------------------------------

$(OUT)/%/test_capi: $(OUT)/%/libbroadvoice.so $(TESTDIR)/test_capi.c $(GENERATED_HEADERS)
	$(CC) $(TEST_CFLAGS) $(TESTDIR)/test_capi.c -L$(@D) -lbroadvoice \
		-Wl,-rpath,$(abspath $(@D)) -o $@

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

# The C ABI test, the C3 unit tests, then tests/bvtool_tests.sh with the C3
# bvtool
check-%: $(OUT)/%/test_capi $(OUT)/%/c3/unit_tests $(addprefix $(OUT)/%/c3/,$(C3_TOOLS))
	$(OUT)/$*/test_capi
	BROADVOICE_TEST_DATA_DIR=$(TEST_DATA_DIR) $(OUT)/$*/c3/unit_tests
	BVTOOL=$(OUT)/$*/c3/bvtool TEST_DATA_DIR=$(TEST_DATA_DIR) sh $(TESTDIR)/bvtool_tests.sh

check: check-release

# --------------------------------------------------------------------------
# Equivalence with the original C library, and the ABI
# --------------------------------------------------------------------------

# tools/reference.sha256 holds the hashes of the original C library's output
# for every case of tools/compare.sh (the same on amd64 and arm64). bvtool
# must reproduce it.
compare: $(OUT)/release/c3/bvtool
	sh tools/compare.sh check $(OUT)/release/c3/bvtool tools/reference.sha256 $(TEST_DATA_DIR)

# The generated public header against the header c3c itself generates for
# the library: tools/header_check.c includes both, so a public function
# whose types differ from the C3 export does not compile. The public header
# declares exactly the public API of exports.txt.
PUBLIC_HEADER = $(OUT)/include/broadvoice/broadvoice.h

$(OUT)/hcheck/generated.h: $(SOURCES) | check-c3c
	@mkdir -p $(@D)
	$(C3C) static-lib --use-stdlib=no --fp-math=strict --header-output $(@D) \
		--output-dir $(@D) $(SOURCES) -o broadvoice
	mv $(@D)/broadvoice.h $@

header-check: $(OUT)/hcheck/generated.h tools/header_check.c $(PUBLIC_HEADER)
	@sed 's/\bconst //g' $(PUBLIC_HEADER) > $(OUT)/hcheck/public.h
	$(CC) -std=c11 -Wall -Werror -fsyntax-only -I$(OUT)/hcheck -I$(SRCDIR)/src tools/header_check.c
	@grep -oE '\b(bv16|bv32)_[a-z_]+\(' $(PUBLIC_HEADER) | tr -d '(' | sort -u > $(OUT)/hcheck/public.names
	@awk '/^# Public API/ { p = 1; next } /^#/ { p = 0 } p' exports.txt | sort > $(OUT)/hcheck/exports.names
	@if ! cmp -s $(OUT)/hcheck/exports.names $(OUT)/hcheck/public.names; then \
		echo "header-check: public API differs (< exports.txt, > public header):"; \
		diff $(OUT)/hcheck/exports.names $(OUT)/hcheck/public.names; exit 1; \
	fi
	@echo "header-check: the public header matches the C3 library ($$(wc -l < $(OUT)/hcheck/public.names) functions)"

# The C compiler lays out the generated private header's structs as C3 does,
# and each c_len macro expression is the array's length
layout-check: $(OUT)/gen/gen_headers $(GENERATED_HEADERS)
	@mkdir -p $(OUT)/hcheck
	$< check > $(OUT)/hcheck/layout_check.c
	$(CC) -std=c11 -Wall -Werror -fsyntax-only -I$(OUT)/include -I$(SRCDIR)/src $(OUT)/hcheck/layout_check.c
	@echo "layout-check: the private header's structs have the C3 layout ($$(grep -c 'offsetof' $(OUT)/hcheck/layout_check.c) fields)"

# Exactly the names in exports.txt (those of the original C library) are
# exported, the public header declares the public ones with the C3 types,
# and the private header has the struct layouts.
abi: $(OUT)/release/libbroadvoice.so header-check layout-check
	@grep -v '^#' exports.txt | sort > $(OUT)/abi.expected
	@nm -D --defined-only $(OUT)/release/libbroadvoice.so | awk '{print $$3}' | grep -v '^_' | sort > $(OUT)/abi.c3
	@if ! cmp -s $(OUT)/abi.expected $(OUT)/abi.c3; then \
		echo "abi: exported symbols differ (< exports.txt, > C3):"; diff $(OUT)/abi.expected $(OUT)/abi.c3; exit 1; \
	fi
	@echo "abi: exports.txt matches ($$(wc -l < $(OUT)/abi.c3) symbols)"

# The Broadcom reference vectors used by the tests: not part of the source
# tree, downloaded into ../test-data/
TEST_DATA_URL = https://files.freeswitch.org/broadvoice/test-data.tar.gz
TEST_DATA_SHA256 = 322f72faaf33250887a937f0ce3e968ea4adcf433d4a79db11543fdbc7e82c96

fetch-test-data:
	rm -f $(OUT)/test-data.tar.gz.tmp
	@mkdir -p $(OUT)
	curl -fsSL -o $(OUT)/test-data.tar.gz.tmp $(TEST_DATA_URL)
	echo "$(TEST_DATA_SHA256)  $(OUT)/test-data.tar.gz.tmp" | sha256sum -c -
	tar -xzf $(OUT)/test-data.tar.gz.tmp -C $(SRCDIR) \
		--exclude='.svn' --exclude='Makefile*' \
		test-data/broadcom test-data/local
	rm -f $(OUT)/test-data.tar.gz.tmp

clean:
	rm -rf $(OUT)

# check-release and check-safe come from the check-% pattern rule, which make
# does not apply to .PHONY targets.
.PHONY: all lib lib-safe headers install tools check compare abi header-check layout-check fetch-test-data clean check-c3c
.SECONDARY:
