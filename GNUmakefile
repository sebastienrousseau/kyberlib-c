PREFIX ?= /usr/local
DESTDIR ?=

all:
	cargo build --release --locked

test:
	cargo test --locked

install:
	install -d $(DESTDIR)$(PREFIX)/bin

# GNU make reads this file instead of Makefile; pull in the ci, check-docs
# and demo targets so `make ci` works.
include Makefile
