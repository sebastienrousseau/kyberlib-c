<!-- SPDX-FileCopyrightText: 2026 Sebastien Rousseau -->
<!-- SPDX-License-Identifier: Apache-2.0 OR MIT -->

# Development

No `Cargo.lock` is committed, because this is a library; Cargo creates
one locally on the first build. Run the gates:

```sh
make ci          # cargo fmt --check, cargo clippy -D warnings, cargo test
make coverage    # line and branch coverage, fails under 80% of lines
make miri        # the tests under Miri
make check-docs  # README headings, PR template sync, version carriers
```

`make coverage` needs `cargo-llvm-cov` and the `llvm-tools-preview`
component, and `make miri` the `miri` component, on the nightly toolchain
named by `NIGHTLY` (default `nightly`). CI runs both on
`nightly-2026-10-13`.

`make ci` does not run the fuzz target. ClusterFuzzLite builds and runs
`fuzz/fuzz_targets/fuzz_c_ffi.rs` on pull requests to `main`; locally,
`cargo fuzz run fuzz_c_ffi` needs `cargo-fuzz` and a nightly toolchain.

The test policy and the code review standards are in
[`CONTRIBUTING.md`](CONTRIBUTING.md).
