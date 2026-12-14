# SPDX-FileCopyrightText: 2026 Sebastien Rousseau
# SPDX-License-Identifier: Apache-2.0 OR MIT

# No Cargo.lock is committed (this is a library), so no target passes
# --locked. NIGHTLY names the toolchain for `miri` and `coverage`.
NIGHTLY ?= nightly

build:
	cargo build --release

test:
	cargo test

lint:
	cargo fmt --all -- --check
	cargo clippy --all-targets -- -D warnings

ci: lint test

coverage:
	cargo +$(NIGHTLY) llvm-cov --branch --summary-only --fail-under-lines 80

miri:
	cargo +$(NIGHTLY) miri test

check-docs:
	python3 scripts/check_docs.py

demo:
	vhs .github/demo.tape
