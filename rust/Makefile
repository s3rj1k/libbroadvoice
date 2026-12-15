#
# broadvoice - a library for the BroadVoice 16 and 32 codecs
#
# Makefile for the Rust port of the library (see README.md): it builds the
# crate with cargo into a libbroadvoice with the C library's C ABI, and runs
# the original C test suite (../tests), unchanged, against it.
#
#   make            build the release libraries and headers (build/)
#   make test       run the Rust tests (unit tests, the Rust API, and the
#                   reference vectors through it)
#   make check      run the C test suite against the release build
#   make check-debug  ...against the debug build (overflow checks and debug
#                   assertions on)
#   make compare    require output byte-identical to the C library's
#                   (tools/reference.sha256)
#   make abi        require the shared library to export exactly the C
#                   library's symbols (exports.txt)
#   make fetch-test-data  download the Broadcom reference vectors
#
# Needs cargo (Rust 1.82 or later), a C compiler and Criterion; the image
# in tools/Dockerfile has them all.
#

CARGO ?= cargo
CC ?= gcc
SRCDIR = ..
TESTDIR = $(SRCDIR)/tests
OUT = build

RUST_SOURCES := Cargo.toml build.rs $(shell find src -name '*.rs')

# The libraries Rust's standard library needs when libbroadvoice.a is linked
# statically (rustc --print native-static-libs, Linux)
RUST_STATIC_LIBS = -lgcc_s -lutil -lrt -lpthread -lm -ldl -lc

# The C tests see the headers as installed (build/include/ for the ones
# configure generates, ../src for the rest) and the library's internal
# headers, for the tests of internal functions.
TEST_CFLAGS = -O2 -g -std=gnu99 -I$(OUT)/include -I$(SRCDIR)/src \
              -I$(SRCDIR)/src/floating/common -I$(TESTDIR) \
              -fno-finite-math-only $(shell pkg-config --cflags criterion)
CRITERION_LIBS = $(shell pkg-config --libs criterion)
TEST_DATA_DIR ?= $(abspath $(SRCDIR))/test-data/broadcom/floating
GENERATED_HEADERS = $(OUT)/include/broadvoice.h $(OUT)/include/broadvoice/version.h

TEST_SOURCES = $(TESTDIR)/test_broadvoice.c $(TESTDIR)/test_bitstream.c \
               $(TESTDIR)/test_faults.c $(TESTDIR)/test_filters.c \
               $(TESTDIR)/test_lspquan.c $(TESTDIR)/g192_bit_stream.c
BVTOOL_SOURCES = $(TESTDIR)/bvtool.c $(TESTDIR)/g192_bit_stream.c

# Cargo profile of a build variant (release or debug)
profile = $(if $(filter debug,$(1)),dev,release)

all: lib headers

# --------------------------------------------------------------------------
# Libraries: build/VARIANT/libbroadvoice.{a,so,so.0}
# --------------------------------------------------------------------------

lib: $(OUT)/release/libbroadvoice.so
lib-debug: $(OUT)/debug/libbroadvoice.so

# cargo writes target/{release,debug}/; the libraries are copied next to
# the tests, with the SONAME link
$(OUT)/%/libbroadvoice.so: $(RUST_SOURCES)
	$(CARGO) build --locked --profile $(call profile,$*)
	@mkdir -p $(@D)
	cp target/$*/libbroadvoice.so target/$*/libbroadvoice.a $(@D)/
	ln -sf libbroadvoice.so $(@D)/libbroadvoice.so.0

$(OUT)/%/libbroadvoice.a: $(OUT)/%/libbroadvoice.so ;

# --------------------------------------------------------------------------
# Headers: ../src/broadvoice.h.in as configure fills it in on 64-bit Linux
# --------------------------------------------------------------------------

$(OUT)/include/broadvoice.h: $(SRCDIR)/src/broadvoice.h.in
	@mkdir -p $(@D)
	sed -e 's/@BROADVOICE_USE_FIXED_POINT@/#undef BROADVOICE_USE_FIXED_POINT/' \
	    -e 's/@BROADVOICE_MISALIGNED_ACCESS_FAILS@/#undef BROADVOICE_MISALIGNED_ACCESS_FAILS/' \
	    -e 's/@BROADVOICE_USE_EXPORT_CAPABILITY@/#define BROADVOICE_USE_EXPORT_CAPABILITY 1/' \
	    -e 's/@INSERT_INTTYPES_HEADER@/#include <inttypes.h>/' \
	    -e 's/@INSERT_MATH_HEADER@/#include <math.h>/' $< > $@

$(OUT)/include/broadvoice/version.h: $(SRCDIR)/src/broadvoice/version.h.in
	@mkdir -p $(@D)
	when=$${SOURCE_DATE_EPOCH:+@$$SOURCE_DATE_EPOCH}; \
	sed -e "s/\$$BROADVOICE_RELEASE_DATE/$$(date -u -d "$${when:-now}" +%Y%m%d)/" \
	    -e "s/\$$BROADVOICE_RELEASE_TIME/$$(date -u -d "$${when:-now}" +%H%M%S)/" $< > $@

headers: $(GENERATED_HEADERS)

# --------------------------------------------------------------------------
# The C test suite, unchanged, linked against a Rust build
# --------------------------------------------------------------------------

# Against the shared library, as C programs use it
$(OUT)/%/test_broadvoice: $(OUT)/%/libbroadvoice.so $(TEST_SOURCES) $(GENERATED_HEADERS)
	$(CC) $(TEST_CFLAGS) -DTEST_DATA_DIR='"$(TEST_DATA_DIR)"' $(TEST_SOURCES) \
		-L$(@D) -lbroadvoice -Wl,-rpath,$(abspath $(@D)) $(CRITERION_LIBS) -lm -o $@

$(OUT)/%/test_interpose: $(OUT)/%/libbroadvoice.so $(TESTDIR)/test_interpose.c $(GENERATED_HEADERS)
	$(CC) $(TEST_CFLAGS) $(TESTDIR)/test_interpose.c -L$(@D) -lbroadvoice \
		-Wl,-rpath,$(abspath $(@D)) $(CRITERION_LIBS) -ldl -lm -o $@

# Against the static library
$(OUT)/%/bvtool: $(OUT)/%/libbroadvoice.a $(BVTOOL_SOURCES) $(GENERATED_HEADERS)
	$(CC) $(TEST_CFLAGS) $(BVTOOL_SOURCES) $(@D)/libbroadvoice.a $(RUST_STATIC_LIBS) -o $@

check-%: $(OUT)/%/test_broadvoice $(OUT)/%/test_interpose $(OUT)/%/bvtool
	$(OUT)/$*/test_broadvoice
	$(OUT)/$*/test_interpose
	BVTOOL=$(OUT)/$*/bvtool TEST_DATA_DIR=$(TEST_DATA_DIR) sh $(TESTDIR)/bvtool_tests.sh

check: check-release

test:
	TEST_DATA_DIR=$(TEST_DATA_DIR) $(CARGO) test --release

# --------------------------------------------------------------------------
# Equivalence with the C library, and the ABI
# --------------------------------------------------------------------------

# tools/reference.sha256 holds the hashes of the C library's output for
# every case of tools/compare.sh (the same on amd64 and arm64)
compare: $(OUT)/release/bvtool
	sh tools/compare.sh check $(OUT)/release/bvtool tools/reference.sha256 $(TEST_DATA_DIR)

# The shared library exports exactly the C library's symbols, with the same
# kind (T code, R read-only data), and has its SONAME
abi: $(OUT)/release/libbroadvoice.so
	@grep -v '^#' exports.txt > $(OUT)/abi.expected
	@nm -D --defined-only $(OUT)/release/libbroadvoice.so | awk '{print $$2, $$3}' | sort -k2 > $(OUT)/abi.rust
	@if ! cmp -s $(OUT)/abi.expected $(OUT)/abi.rust; then \
		echo "abi: exported symbols differ (< C library, > Rust):"; diff $(OUT)/abi.expected $(OUT)/abi.rust; exit 1; \
	fi
	@readelf -d $(OUT)/release/libbroadvoice.so | grep -q 'SONAME.*\[libbroadvoice\.so\.0\]' || \
		{ echo "abi: the SONAME is not libbroadvoice.so.0"; exit 1; }
	@echo "abi: the exports match the C library ($$(wc -l < $(OUT)/abi.rust) symbols), SONAME libbroadvoice.so.0"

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
	$(CARGO) clean

# check-release and check-debug come from the check-% pattern rule, which
# make does not apply to .PHONY targets.
.PHONY: all lib lib-debug headers test check compare abi fetch-test-data clean
.SECONDARY:
