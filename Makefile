#
# broadvoice - a library for the BroadVoice 16 and 32 codecs
#
# The library is a Rust crate (see README.md): this Makefile builds it with
# cargo into a libbroadvoice with the C library's C ABI and headers, runs
# the C test suite (tests/) and the Rust tests against it, and installs it.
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
#                   library's symbols (exports.txt), and make header-check
#   make header-check  require the C headers generated from the Rust code
#                   to equal the hand-written ones (include/), and their
#                   structs and macros to have the Rust layout and values
#   make install    install the library, headers and pkg-config file as
#                   the C library's "make install" does (DESTDIR, prefix)
#   make fetch-test-data  download the Broadcom reference vectors
#
# Needs cargo (Rust 1.82 or later), a C compiler and Criterion; the image
# in tools/Dockerfile has them all.
#

CARGO ?= cargo
CC ?= gcc
TESTDIR = tests
OUT = build

RUST_SOURCES := Cargo.toml Cargo.lock capi/Cargo.toml capi/build.rs $(shell find src capi/src -name '*.rs')

# The libraries libbroadvoice.a needs (rustc --print native-static-libs):
# the crate is no_std, so only libm and libc, as for the C library
RUST_STATIC_LIBS = -lm -lc

# The C tests see the headers as installed (the generated ones, in
# build/include/) and the declarations of the library's internal functions
# (tests/internal/), for their tests.
TEST_CFLAGS = -O2 -g -std=gnu99 -I$(OUT)/include \
              -I$(TESTDIR)/internal -I$(TESTDIR) \
              -fno-finite-math-only $(shell pkg-config --cflags criterion)
CRITERION_LIBS = $(shell pkg-config --libs criterion)
TEST_DATA_DIR ?= $(abspath test-data/broadcom/floating)
HEADERS = broadvoice.h broadvoice/broadvoice.h broadvoice/private/broadvoice.h \
          broadvoice/bounds.h broadvoice/version.h
GENERATED_HEADERS = $(addprefix $(OUT)/include/,$(HEADERS))

# The version, and the shared library's file name: libtool's for the C
# library's -version-info 0:1:0
VERSION = 0.1.0
SHLIB = libbroadvoice.so.0.0.1

# Installation directories, as the C library's configure had them
prefix ?= /usr/local
exec_prefix ?= $(prefix)
libdir ?= $(exec_prefix)/lib
includedir ?= $(prefix)/include
INSTALL ?= install

# The target, for broadvoice.h: 32-bit ARM gets BROADVOICE_USE_FIXED_POINT
# and BROADVOICE_MISALIGNED_ACCESS_FAILS, as the C library's configure did
# (nothing uses them)
HOST ?= $(shell $(CC) -dumpmachine)
ARM32 = $(filter arm-% armv% armbe-% armeb-% armle-%,$(HOST))
HASH := \#
host_define = $(if $(ARM32),$(HASH)define $(1) 1,$(HASH)undef $(1))

# The build date and time for broadvoice/version.h (UTC), from
# SOURCE_DATE_EPOCH when set
WHEN := $(if $(SOURCE_DATE_EPOCH),@$(SOURCE_DATE_EPOCH),now)
BUILD_DATE := $(shell date -u -d "$(WHEN)" +%Y%m%d)
BUILD_TIME := $(shell date -u -d "$(WHEN)" +%H%M%S)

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

# cargo writes the C library (capi/) as target/{release,debug}/
# libbroadvoice_capi.{so,a}; it is copied next to the tests as
# libbroadvoice, with the SONAME link
$(OUT)/%/libbroadvoice.so: $(RUST_SOURCES)
	$(CARGO) build --locked --profile $(call profile,$*)
	@mkdir -p $(@D)
	cp target/$*/libbroadvoice_capi.so $(@D)/libbroadvoice.so
	cp target/$*/libbroadvoice_capi.a $(@D)/libbroadvoice.a
	ln -sf libbroadvoice.so $(@D)/libbroadvoice.so.0

$(OUT)/%/libbroadvoice.a: $(OUT)/%/libbroadvoice.so ;

# --------------------------------------------------------------------------
# Headers: generated from the Rust code (src/cheader/) by gen_headers
# --------------------------------------------------------------------------

GEN = target/release/gen_headers

$(GEN): $(RUST_SOURCES)
	$(CARGO) build --locked --release --bin gen_headers

$(OUT)/include/broadvoice.h: $(GEN)
	@mkdir -p $(@D)
	$(GEN) umbrella $(HOST) > $@

$(OUT)/include/broadvoice/broadvoice.h: $(GEN)
	@mkdir -p $(@D)
	$(GEN) public > $@

$(OUT)/include/broadvoice/private/broadvoice.h: $(GEN)
	@mkdir -p $(@D)
	$(GEN) private > $@

$(OUT)/include/broadvoice/bounds.h: $(GEN)
	@mkdir -p $(@D)
	$(GEN) bounds > $@

$(OUT)/include/broadvoice/version.h: $(GEN)
	@mkdir -p $(@D)
	$(GEN) version $(BUILD_DATE) $(BUILD_TIME) > $@

headers: $(GENERATED_HEADERS)

# --------------------------------------------------------------------------
# Installation: the files the C library's "make install" installs, with
# the static library
# --------------------------------------------------------------------------

# broadvoice.pc as the C library's configure wrote it: a directory left at its default is
# written relative to $${prefix} or $${exec_prefix}
pc_dir = $(if $(filter $(2),$(1)),$(3),$(1))

install: $(OUT)/release/libbroadvoice.so $(GENERATED_HEADERS)
	sed -e 's|@prefix@|$(prefix)|' \
	    -e 's|@exec_prefix@|$(call pc_dir,$(exec_prefix),$(prefix),$${prefix})|' \
	    -e 's|@libdir@|$(call pc_dir,$(libdir),$(exec_prefix)/lib,$${exec_prefix}/lib)|' \
	    -e 's|@includedir@|$(call pc_dir,$(includedir),$(prefix)/include,$${prefix}/include)|' \
	    -e 's|@VERSION@|$(VERSION)|' broadvoice.pc.in > $(OUT)/broadvoice.pc
	$(INSTALL) -d $(DESTDIR)$(libdir)/pkgconfig $(DESTDIR)$(includedir)/broadvoice/private
	$(INSTALL) -m 644 $(OUT)/release/libbroadvoice.so $(DESTDIR)$(libdir)/$(SHLIB)
	ln -sf $(SHLIB) $(DESTDIR)$(libdir)/libbroadvoice.so.0
	ln -sf $(SHLIB) $(DESTDIR)$(libdir)/libbroadvoice.so
	$(INSTALL) -m 644 $(OUT)/release/libbroadvoice.a $(DESTDIR)$(libdir)/
	$(INSTALL) -m 644 $(OUT)/broadvoice.pc $(DESTDIR)$(libdir)/pkgconfig/
	for h in $(HEADERS); do \
		$(INSTALL) -m 644 $(OUT)/include/$$h $(DESTDIR)$(includedir)/$$h || exit 1; \
	done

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
abi: $(OUT)/release/libbroadvoice.so header-check
	@grep -v '^#' exports.txt > $(OUT)/abi.expected
	@nm -D --defined-only $(OUT)/release/libbroadvoice.so | awk '{print $$2, $$3}' | sort -k2 > $(OUT)/abi.rust
	@if ! cmp -s $(OUT)/abi.expected $(OUT)/abi.rust; then \
		echo "abi: exported symbols differ (< C library, > Rust):"; diff $(OUT)/abi.expected $(OUT)/abi.rust; exit 1; \
	fi
	@readelf -d $(OUT)/release/libbroadvoice.so | grep -q 'SONAME.*\[libbroadvoice\.so\.0\]' || \
		{ echo "abi: the SONAME is not libbroadvoice.so.0"; exit 1; }
	@echo "abi: the exports match the C library ($$(wc -l < $(OUT)/abi.rust) symbols), SONAME libbroadvoice.so.0"

# The generated headers against the hand-written ones (include/): the same
# bytes (the .in templates filled in as the C library's configure did, with
# the generated version.h's date and time), and
# the C compiler's view of them against the Rust library: the structs' sizes
# and offsets, the arrays' lengths and the macros' values
# (gen_headers check), and the public functions, which it must export
header-check: $(GENERATED_HEADERS) $(OUT)/release/libbroadvoice.so
	@mkdir -p $(OUT)/hcheck/broadvoice
	@sed -e 's/@BROADVOICE_USE_FIXED_POINT@/$(call host_define,BROADVOICE_USE_FIXED_POINT)/' \
	    -e 's/@BROADVOICE_MISALIGNED_ACCESS_FAILS@/$(call host_define,BROADVOICE_MISALIGNED_ACCESS_FAILS)/' \
	    -e 's/@BROADVOICE_USE_EXPORT_CAPABILITY@/#define BROADVOICE_USE_EXPORT_CAPABILITY 1/' \
	    -e 's/@INSERT_INTTYPES_HEADER@/#include <inttypes.h>/' \
	    -e 's/@INSERT_MATH_HEADER@/#include <math.h>/' include/broadvoice.h.in > $(OUT)/hcheck/broadvoice.h
	@v=$(OUT)/include/broadvoice/version.h; \
	date=$$(sed -n 's/^#define BROADVOICE_RELEASE_DATE *//p' $$v); \
	time=$$(sed -n 's/^#define BROADVOICE_RELEASE_TIME *//p' $$v); \
	sed -e "s/[$$]BROADVOICE_RELEASE_DATE/$$date/" -e "s/[$$]BROADVOICE_RELEASE_TIME/$$time/" \
	    include/broadvoice/version.h.in > $(OUT)/hcheck/broadvoice/version.h
	@for h in $(HEADERS); do \
		ref=include/$$h; [ -f $(OUT)/hcheck/$$h ] && ref=$(OUT)/hcheck/$$h; \
		if ! cmp -s $$ref $(OUT)/include/$$h; then \
			echo "header-check: $$h differs from the hand-written header (< hand-written, > generated):"; \
			diff $$ref $(OUT)/include/$$h; exit 1; \
		fi; \
	done
	@$(GEN) check > $(OUT)/hcheck/check.c
	$(CC) -std=c11 -Wall -Werror -fsyntax-only -I$(OUT)/include $(OUT)/hcheck/check.c
	@$(GEN) functions | sort > $(OUT)/hcheck/functions
	@nm -D --defined-only $(OUT)/release/libbroadvoice.so | awk '$$2 == "T" {print $$3}' | sort > $(OUT)/hcheck/exported
	@missing=$$(comm -23 $(OUT)/hcheck/functions $(OUT)/hcheck/exported); \
	if [ -n "$$missing" ]; then echo "header-check: declared but not exported: $$missing"; exit 1; fi
	@echo "header-check: the generated headers equal the hand-written ones, with the Rust layouts ($$(wc -l < $(OUT)/hcheck/functions) functions)"

# The Broadcom reference vectors used by the tests: not part of the source
# tree, downloaded into test-data/
TEST_DATA_URL = https://files.freeswitch.org/broadvoice/test-data.tar.gz
TEST_DATA_SHA256 = 322f72faaf33250887a937f0ce3e968ea4adcf433d4a79db11543fdbc7e82c96

fetch-test-data:
	rm -f $(OUT)/test-data.tar.gz.tmp
	@mkdir -p $(OUT)
	curl -fsSL -o $(OUT)/test-data.tar.gz.tmp $(TEST_DATA_URL)
	echo "$(TEST_DATA_SHA256)  $(OUT)/test-data.tar.gz.tmp" | sha256sum -c -
	tar -xzf $(OUT)/test-data.tar.gz.tmp \
		--exclude='.svn' --exclude='Makefile*' \
		test-data/broadcom test-data/local
	rm -f $(OUT)/test-data.tar.gz.tmp

clean:
	rm -rf $(OUT)
	$(CARGO) clean

# check-release and check-debug come from the check-% pattern rule, which
# make does not apply to .PHONY targets.
.PHONY: all lib lib-debug headers install test check compare abi header-check fetch-test-data clean
.SECONDARY:
