# Changelog

## [Unreleased]

### Fixed

- `KEYS.asc` lists the two ECDSA signing keys registered on GitHub.
  It lacked the one that signs `v0.0.26` and `v0.0.27`, so
  `git verify-tag` against it failed for both tags.

## [0.0.27] - 2026-12-17

### Fixed

- Release notes list every pull request merged since the previous tag
  (title, author and link, from the GitHub API) instead of one
  "Lockstep release" line, and the checksums include `SHA256SUMS`
  itself, as the release standard requires. `make check-docs` and CI
  run `scripts/test_release_notes.py`. The 0.0.25 and 0.0.26 release
  notes were corrected by hand.

### Changed

- Version 0.0.27, in lockstep with the kyberlib family, built on
  kyberlib 0.0.27.

## [0.0.26] - 2026-12-17

### Added

- **CI builds and tests the crate**: new `ci.yml` jobs run `cargo build` and `cargo test` on Rust 1.89.0 and 1.100.1 with `RUSTFLAGS=-D warnings`, rustfmt and `cargo clippy --all-targets -- -D warnings`, the tests under Miri, a line and branch coverage gate of 80% each with `cargo-llvm-cov`, and a DCO sign-off check on pull requests.
- **C ABI contract tests** in `tests/ffi_contract.rs`: a null pointer with any length (including `usize::MAX`), an empty input, every length from 0 to 1185, a buffer longer than `len`, an unaligned pointer, and an input that must not be modified.
- **Governance and assurance documents**: `GOVERNANCE.md` gains roles and responsibilities, access continuity and the bus factor; `DCO`, `docs/ASSURANCE-CASE.md` and `docs/ROADMAP.md` are new; `CONTRIBUTING.md` gains the test policy, how to run the tests, code review standards and DCO sign-off; `SECURITY.md` states how reporters are credited.
- **Makefile targets** `build`, `test`, `lint`, `coverage` and `miri`.
- **`make install` and `make uninstall`**: install the static library and the shared library (`.so` on Linux, `.dylib` on macOS) to `$(DESTDIR)$(LIBDIR)`, with overridable `INSTALL`, `PREFIX` (default `/usr/local`), `LIBDIR` (default `$(PREFIX)/lib`) and `DESTDIR`. The old `install` target only created `$(PREFIX)/bin`.
- **`docs/VERIFYING.md`**: how to check a release's source archive against `SHA256SUMS` and against the SSH-signed release tag, using the keys in `KEYS.asc`.

### Changed

- **kyberlib 0.0.26**: depend on `kyberlib` 0.0.26 (was 0.0.25), in the crate and in the fuzz target. `Cargo.lock` gains `kyberlib-simd` 0.0.26, kyberlib's new SIMD kernel crate, on by default. The release workflow's dry-run version is 0.0.26.
- **`Cargo.lock` is committed**, and the Makefile and CI pass `--locked` to every build, test, clippy, Miri and coverage run, so local builds, CI and the release source archive use the same dependency versions. 0.0.25's `make ci` ran `cargo test --locked` without a lockfile and failed.
- **SPDX headers**: `src/lib.rs`, the fuzz target, `.clusterfuzzlite/build.sh`, both `Cargo.toml` files and `GNUmakefile` carry `SPDX-FileCopyrightText` and `SPDX-License-Identifier` lines.

## [0.0.25] - 2026-12-12

### Changed

- **kyberlib 0.0.25**: depend on `kyberlib` 0.0.25 (was 0.0.18), in the crate and in the fuzz target.
- **Documentation matches the code**: the README, `docs/ARCHITECTURE.md`, `DEVELOPMENT.md` and `SECURITY.md` describe what the crate does: one C function, `kyberlib_mlkem768_validate_ek`, which rejects a null pointer and accepts exactly 1184 bytes, the ML-KEM-768 encapsulation key length. The README marks the crate as an experimental preview built from source, and drops the crates.io and docs.rs badges, the header and ML-KEM-512/-1024 claims, the `make install` instructions and the demo GIF served from `raw.githubusercontent.com`. It now carries the shared "The kyberlib ecosystem" section, which `scripts/check_docs.py` expects.
- **Safety contract documented**: `kyberlib_mlkem768_validate_ek` has a doc comment with a `# Safety` section, and states that the FIPS 203 modulus check is not performed. Behaviour is unchanged.
- **`make ci` runs under GNU make**: `GNUmakefile` includes `Makefile`, so the `ci`, `check-docs` and `demo` targets are found.
- **Issue templates and devcontainer**: the issue templates name kyberlib-c and send security reports to this repository; the devcontainer image is pinned by digest and no longer runs `cargo fetch --locked` without a lockfile.

### Added

- Unit tests for `kyberlib_mlkem768_validate_ek`: null pointer, wrong lengths, the 1184-byte length, and a key with coefficients above q that the function accepts because it checks the length only.
- Dependabot version updates for Cargo, GitHub Actions and Docker images.

### Fixed

- `cargo fmt --check` and `cargo clippy --all-targets -- -D warnings` pass: `src/lib.rs` is formatted and its unused imports are removed.

## [0.0.18] - 2026-12-04

### Added

- **In lockstep with kyberlib 0.0.18**: Initial kyberlib-c release aligned with the kyberlib FIPS 203 ML-KEM family.
- **ClusterFuzzLite & compliance**: Added continuous fuzzing, OpenSSF Scorecard, and sebastienrousseau/standards L2 gates.
