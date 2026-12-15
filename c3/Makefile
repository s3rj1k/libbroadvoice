#
# broadvoice - a library for the BroadVoice 16 and 32 codecs
#
# Makefile for the C3 port of the library (see README.md).
#
# The C3 library exports the same C ABI as the C library, so the existing
# C test suite is built against it unchanged. It needs a configured tree for
# the generated src/broadvoice.h and config.h: run ./configure at the top
# level first, or point BUILDDIR at a configured (out-of-tree) build.
#
#   make            build the release libraries (build/)
#   make check      run the C test suite against the release libraries
#   make check-safe run it against the safe build (runtime bounds checks)
#   make compare    require byte-identical output from the C and C3 libraries
#   make abi        require the shared library to export exactly exports.txt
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

all: lib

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

SOFLAGS = --reloc=PIC -l m -z --version-script=$(OUT)/exports.map

$(OUT)/release/libbroadvoice.so: $(SOURCES) $(OUT)/exports.map | check-c3c
	@mkdir -p $(@D)
	$(C3C) dynamic-lib $(C3FLAGS) $(RELEASE) $(SOFLAGS) $(SOURCES) -o $(basename $@)

$(OUT)/safe/libbroadvoice.a: $(SOURCES) | check-c3c
	@mkdir -p $(@D)
	$(C3C) static-lib $(C3FLAGS) $(SAFE) $(SOURCES) -o $(basename $@)

$(OUT)/safe/libbroadvoice.so: $(SOURCES) $(OUT)/exports.map | check-c3c
	@mkdir -p $(@D)
	$(C3C) dynamic-lib $(C3FLAGS) $(SAFE) $(SOFLAGS) $(SOURCES) -o $(basename $@)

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

check-%: $(OUT)/%/test_broadvoice $(OUT)/%/test_interpose $(OUT)/%/bvtool
	$(OUT)/$*/test_broadvoice
	$(OUT)/$*/test_interpose
	BVTOOL=$(OUT)/$*/bvtool TEST_DATA_DIR=$(TEST_DATA_DIR) sh $(TESTDIR)/bvtool_tests.sh

check: check-release

# --------------------------------------------------------------------------
# Equivalence with the C library
# --------------------------------------------------------------------------

C_LIB_STATIC = $(BUILDDIR)/src/.libs/libbroadvoice.a
C_LIB_SHARED = $(BUILDDIR)/src/.libs/libbroadvoice.so

$(OUT)/c/bvtool: $(C_LIB_STATIC) $(BVTOOL_SOURCES)
	@mkdir -p $(@D)
	$(CC) $(TEST_CFLAGS) $(BVTOOL_SOURCES) $(C_LIB_STATIC) -lm -o $@

compare: $(OUT)/c/bvtool $(OUT)/release/bvtool
	sh tools/compare.sh $(OUT)/c/bvtool $(OUT)/release/bvtool $(TEST_DATA_DIR)

# Exactly the names in exports.txt are exported, and the C library exports
# all of them too.
abi: $(OUT)/release/libbroadvoice.so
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
.PHONY: all lib lib-safe check compare abi layout clean check-c3c
.SECONDARY:
