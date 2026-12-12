# Changelog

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
