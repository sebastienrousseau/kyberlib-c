<!-- SPDX-FileCopyrightText: 2026 Sebastien Rousseau -->
<!-- SPDX-License-Identifier: Apache-2.0 OR MIT -->

# Development

`Cargo.lock` is committed and every target passes `--locked`, so a
local build uses the dependency versions CI tests. Run the gates:

```sh
make ci          # cargo fmt --check, cargo clippy -D warnings, cargo test
make coverage    # line and branch coverage, fails under 80% of lines
make miri        # the tests under Miri
make check-docs  # README headings, PR template sync, version carriers
```

`make install` builds the crate and installs the static and shared
libraries to `$(DESTDIR)$(LIBDIR)` (`LIBDIR` defaults to
`$(PREFIX)/lib`, `PREFIX` to `/usr/local`); `make uninstall` removes
them. `INSTALL` names the install program. No header is installed,
because none ships yet.

`make coverage` needs `cargo-llvm-cov` and the `llvm-tools-preview`
component, and `make miri` the `miri` component, on the nightly toolchain
named by `NIGHTLY` (default `nightly`). CI runs both on
`nightly-2026-10-13`.

`make ci` does not run the fuzz target. ClusterFuzzLite builds and runs
`fuzz/fuzz_targets/fuzz_c_ffi.rs` on pull requests to `main`; locally,
`cargo fuzz run fuzz_c_ffi` needs `cargo-fuzz` and a nightly toolchain.

The test policy and the code review standards are in
[`CONTRIBUTING.md`](CONTRIBUTING.md).
