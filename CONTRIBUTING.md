<!-- SPDX-FileCopyrightText: 2026 Sebastien Rousseau -->
<!-- SPDX-License-Identifier: Apache-2.0 OR MIT -->

# Contributing to kyberlib-c

Thank you for considering a contribution. Contributions follow
[`AGENTS.md`](AGENTS.md) and [`CODE_OF_CONDUCT.md`](CODE_OF_CONDUCT.md).
Report security problems privately, as [`SECURITY.md`](SECURITY.md) says,
not in a public issue.

## Ground rules

- **Tests come with the change.** New or changed behaviour needs a test
  in the same pull request. A bug fix comes with a test that fails before
  the fix and passes after it. "It compiles" is necessary, not
  sufficient.
- **`unsafe` is confined to the C ABI.** Every `unsafe extern "C"`
  function documents its contract in a `# Safety` section, checks every
  pointer for null before use, and is exercised by tests that also run
  under Miri. Every `unsafe` block carries a `// SAFETY:` comment.
- **No new dependency without approval.** A new dependency of any kind
  needs the maintainer's explicit approval in the pull request.
- **Docs describe what is true.** A pull request that changes behaviour
  updates the README, [`docs/ARCHITECTURE.md`](docs/ARCHITECTURE.md) and
  [`CHANGELOG.md`](CHANGELOG.md) where they describe it.

## Getting set up

You need Rust 1.89 or later. `Cargo.lock` is committed, and the make
targets pass `--locked`, so you build with the dependency versions CI
tests.

```sh
git clone https://github.com/sebastienrousseau/kyberlib-c.git
cd kyberlib-c
make test
```

## Running the tests

| Command | What it runs |
| :--- | :--- |
| `make build` | `cargo build --release` |
| `make test` | `cargo test`: the unit tests in `src/lib.rs` and the C ABI contract tests in `tests/` |
| `make lint` | `cargo fmt --check` and `cargo clippy --all-targets -- -D warnings` |
| `make ci` | `make lint`, then `make test` |
| `make coverage` | Line and branch coverage with `cargo-llvm-cov` on a nightly toolchain; fails under 80% of lines |
| `make miri` | The tests under Miri on a nightly toolchain |
| `make check-docs` | README headings, PR template sync, version carriers |
| `make install` | `make build`, then installs the static and shared libraries to `$(DESTDIR)$(LIBDIR)` |
| `make uninstall` | Removes the installed libraries |

`make coverage` needs `cargo-llvm-cov` and the `llvm-tools-preview`
component; `make miri` needs the `miri` component. Both use the
toolchain named by `NIGHTLY` (default `nightly`).

CI runs all of these on every pull request to `main`: the tests on Rust
1.89.0 and 1.100.1 with `RUSTFLAGS=-D warnings`, clippy with
`-D warnings`, Miri, and a coverage gate of 80% for lines and for
branches. See [`.github/workflows/ci.yml`](.github/workflows/ci.yml).

## Code review standards

Every change lands on `main` through a pull request; nothing is pushed
there directly. The maintainer reviews each pull request against this
list before merging, and a pull request that misses an item is not
merged until it is fixed or the reason is recorded in the pull request:

1. **CI is green**, including the required checks and the test, lint,
   Miri and coverage jobs.
2. **Behaviour is tested.** New or changed behaviour has a test in the
   same pull request, and coverage stays at or above the 80% floor.
3. **The C ABI contract holds.** A change to an exported function keeps
   its `# Safety` section accurate, rejects a null pointer before reading,
   never reads past `len` bytes, and does not panic across the FFI
   boundary.
4. **No new dependency** without the maintainer's explicit approval.
5. **Docs match the code.** User-visible changes update the README,
   `docs/ARCHITECTURE.md` and `CHANGELOG.md`.
6. **Commits are signed off** (see below), signed, and follow
   [Conventional Commits](https://www.conventionalcommits.org/).
7. **Every new source file** starts with `SPDX-FileCopyrightText` and
   `SPDX-License-Identifier` lines; `reuse lint` passes.

The project has one maintainer, so there is no second, independent
reviewer: see [`GOVERNANCE.md`](GOVERNANCE.md#bus-factor).

## Signing off your work

Every commit must carry a `Signed-off-by:` line. Add one with:

```sh
git commit -s
```

The line certifies the [Developer Certificate of Origin](DCO): that you
wrote the change or have the right to submit it under this project's
licence, and that your sign-off is part of a public record. The
`DCO sign-off` CI job checks every commit a pull request adds; bot
commits are exempt, because they cannot sign off.

## Commit messages

Use [Conventional Commits](https://www.conventionalcommits.org/). Explain
in the body what was wrong and why the change is right, not only what
changed.
