<!-- SPDX-FileCopyrightText: 2026 Sebastien Rousseau -->
<!-- SPDX-License-Identifier: Apache-2.0 OR MIT -->

# Development

No `Cargo.lock` is committed yet. Create one, then run the gates:

```sh
cargo generate-lockfile
make ci          # cargo fmt --check, cargo clippy -D warnings, cargo test --locked
make check-docs  # README headings, PR template sync, version carriers
```

`make ci` does not run the fuzz target. ClusterFuzzLite builds and runs
`fuzz/fuzz_targets/fuzz_c_ffi.rs` on pull requests to `main`; locally,
`cargo fuzz run fuzz_c_ffi` needs `cargo-fuzz` and a nightly toolchain.
