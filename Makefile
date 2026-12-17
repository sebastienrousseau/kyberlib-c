# SPDX-FileCopyrightText: 2026 Sebastien Rousseau
# SPDX-License-Identifier: Apache-2.0 OR MIT
#
# Cargo.lock is committed, so every target that resolves dependencies
# passes --locked. NIGHTLY names the toolchain for `miri` and `coverage`.
# Override any variable on the command line, for example
# `make install PREFIX=$HOME/.local` or `make install DESTDIR=/tmp/stage`.
NIGHTLY ?= nightly
INSTALL ?= install
PREFIX ?= /usr/local
LIBDIR ?= $(PREFIX)/lib
DESTDIR ?=

LIB = libkyberlib_c

build:
	cargo build --release --locked

test:
	cargo test --locked

lint:
	cargo fmt --all -- --check
	cargo clippy --locked --all-targets -- -D warnings

ci: lint test

coverage:
	cargo +$(NIGHTLY) llvm-cov --locked --branch --summary-only --fail-under-lines 80

miri:
	cargo +$(NIGHTLY) miri test --locked

check-docs:
	python3 scripts/check_docs.py
	python3 scripts/test_release_notes.py

# Installs the static library and the shared library the platform builds
# (.so on Linux, .dylib on macOS). No C header ships yet, so none is
# installed.
install: build
	$(INSTALL) -d $(DESTDIR)$(LIBDIR)
	$(INSTALL) -m 0644 target/release/$(LIB).a $(DESTDIR)$(LIBDIR)/$(LIB).a
	for ext in so dylib; do \
		if [ -f target/release/$(LIB).$$ext ]; then \
			$(INSTALL) -m 0755 target/release/$(LIB).$$ext $(DESTDIR)$(LIBDIR)/$(LIB).$$ext; \
		fi; \
	done

uninstall:
	rm -f $(DESTDIR)$(LIBDIR)/$(LIB).a $(DESTDIR)$(LIBDIR)/$(LIB).so $(DESTDIR)$(LIBDIR)/$(LIB).dylib

demo:
	vhs .github/demo.tape
