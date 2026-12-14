# SPDX-FileCopyrightText: 2026 Sebastien Rousseau
# SPDX-License-Identifier: Apache-2.0 OR MIT

PREFIX ?= /usr/local
DESTDIR ?=

all: build

install:
	install -d $(DESTDIR)$(PREFIX)/bin

# GNU make reads this file instead of Makefile; pull in the build, test,
# lint, ci, coverage, miri, check-docs and demo targets.
include Makefile

.PHONY: all install build test lint ci coverage miri check-docs demo
