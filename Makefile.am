##
## broadvoice - a library for the BroadVoice 16 and 32 codecs
##
## Makefile.am -- Process this file with automake to produce Makefile.in
##
## This program is free software; you can redistribute it and/or modify
## it under the terms of the Lesser GNU General Public License version 2.1, as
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
## $Id: Makefile.am,v 1.2 2009/11/21 17:19:22 steveu Exp $

AM_CFLAGS = $(COMP_VENDOR_CFLAGS)
AM_LDFLAGS = $(COMP_VENDOR_LDFLAGS)

noinst_SCRIPTS = broadvoice.spec

MAINTAINERCLEANFILES = Makefile.in

EXTRA_DIST = autogen.sh \
             .clang-tidy \
             .cppcheck-suppressions \
             broadvoice.pc \
             broadvoice.spec \
             wrapper.xsl \
             doc/broadvoice-doxygen \
             debian/changelog \
             debian/compat \
             debian/control \
             debian/copyright \
             debian/libbroadvoice1.install \
             debian/libbroadvoice-dev.install \
             debian/libbroadvoice-doc.install \
             debian/rules \
             debian/watch

if COND_DOC
    MAYBE_DOC=doc
endif
if COND_TESTS
    MAYBE_TESTS=tests
endif
SUBDIRS = src $(MAYBE_DOC) $(MAYBE_TESTS)

DIST_SUBDIRS = src doc tests test-data

pkgconfigdir = $(libdir)/pkgconfig
pkgconfig_DATA = broadvoice.pc

faq: faq.xml
	cd faq ; xsltproc ../wrapper.xsl ../faq.xml

rpm: rpm-build

rpm-build:
	$(MAKE) -$(MAKEFLAGS) bump.rpm.release
	$(MAKE) -$(MAKEFLAGS) dist
	rm -rf rpm/BUILD/*
	rm -f rpm/RPMS/*/*
	rm -f rpm/SOURCES/*
	rm -f rpm/SPECS/*
	rm -f rpm/SRPMS/*
	rpm -ta --sign @PACKAGE@-@VERSION@.tar.gz

bump.rpm.release: broadvoice.spec
	VERSION="x"; \
	test -f $(srcdir)/rpm.release && . $(srcdir)/rpm.release; \
	NEXT_RELEASE=0; \
	test "$$VERSION" = "@VERSION@" && NEXT_RELEASE="$$RELEASE"; \
	RELEASE=`expr $$NEXT_RELEASE + 1`; \
	echo "VERSION=@VERSION@" >$(srcdir)/rpm.release; \
	echo "RELEASE=$$RELEASE" >>$(srcdir)/rpm.release; \
	sed 's/^Release: .*/Release: '$$RELEASE'/' \
		<broadvoice.spec >broadvoice.spec.new; \
	mv broadvoice.spec.new broadvoice.spec

# Broadcom reference vectors used by the conformance tests in "make check".
# They are not part of the source tree; this downloads and unpacks them into
# $(top_srcdir)/test-data.
TEST_DATA_URL = https://files.freeswitch.org/broadvoice/test-data.tar.gz
TEST_DATA_SHA256 = 322f72faaf33250887a937f0ce3e968ea4adcf433d4a79db11543fdbc7e82c96

fetch-test-data:
	rm -f test-data.tar.gz.tmp
	curl -fsSL -o test-data.tar.gz.tmp $(TEST_DATA_URL)
	echo "$(TEST_DATA_SHA256)  test-data.tar.gz.tmp" | sha256sum -c -
	tar -xzf test-data.tar.gz.tmp -C $(top_srcdir) \
		--exclude='.svn' --exclude='Makefile*' \
		test-data/broadcom test-data/local
	rm -f test-data.tar.gz.tmp

.PHONY: fetch-test-data

# Code coverage report for the library, generated from "make check".
# Requires ./configure --enable-coverage and gcovr. The HTML report is
# written to coverage/index.html.
coverage:
	@if test -z "$(GCOVR)"; then \
		echo "gcovr not found; install gcovr and re-run configure with --enable-coverage"; \
		exit 1; \
	fi
	find $(top_builddir) -name '*.gcda' -delete
	$(MAKE) $(AM_MAKEFLAGS) check
	$(MKDIR_P) coverage
	$(GCOVR) --root $(abs_top_srcdir) --filter '$(abs_top_srcdir)/src/' \
		--txt --txt-summary \
		--html-details coverage/index.html \
		$(abs_top_builddir)

coverage-clean:
	rm -rf coverage
	find $(top_builddir) -name '*.gcda' -delete

clean-local: coverage-clean

.PHONY: coverage coverage-clean

# Static analysis with cppcheck and clang-tidy, bug-finding checks only (no
# style checks). Configuration: .cppcheck-suppressions and .clang-tidy.
# Needs a configured tree, for config.h and broadvoice.h.
LINT_CPPFLAGS = -DHAVE_CONFIG_H -D__GNUC__ \
                -I$(top_builddir) -I$(top_builddir)/src -I$(top_srcdir)/src \
                -I$(top_srcdir)/src/floating/common \
                -I$(top_srcdir)/src/floating/bv16 \
                -I$(top_srcdir)/src/floating/bv32 \
                -I$(top_srcdir)/tests
LINT_SOURCES = $(top_srcdir)/src/*.c \
               $(top_srcdir)/src/floating/*/*.c \
               $(top_srcdir)/tests/*.c

lint: lint-cppcheck lint-clang-tidy

lint-cppcheck:
	cppcheck -q --std=c99 --enable=warning,performance,portability \
		--check-level=exhaustive --inline-suppr \
		--suppressions-list=$(top_srcdir)/.cppcheck-suppressions \
		--error-exitcode=1 $(LINT_CPPFLAGS) $(LINT_SOURCES)

lint-clang-tidy:
	clang-tidy -quiet --config-file=$(top_srcdir)/.clang-tidy $(LINT_SOURCES) \
		-- -std=gnu99 $(LINT_CPPFLAGS)

.PHONY: lint lint-cppcheck lint-clang-tidy
