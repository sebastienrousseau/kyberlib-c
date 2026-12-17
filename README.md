<!-- SPDX-License-Identifier: Apache-2.0 OR MIT -->

<p align="center">
  <img src="https://cloudcdn.pro/kyberlib/v1/logos/kyberlib.svg" alt="kyberlib-c logo" width="128" />
</p>

<h1 align="center">kyberlib-c</h1>

<p align="center">
  Experimental preview: a C ABI over kyberlib with one function, which checks the length of an ML-KEM-768 encapsulation key.
</p>

<p align="center">
  <a href="https://github.com/sebastienrousseau/kyberlib-c/actions"><img src="https://img.shields.io/github/actions/workflow/status/sebastienrousseau/kyberlib-c/ci.yml?style=for-the-badge&logo=github" alt="Build" height="28" /></a>
  <a href="https://scorecard.dev/viewer/?uri=github.com/sebastienrousseau/kyberlib-c"><img src="https://img.shields.io/ossf-scorecard/github.com/sebastienrousseau/kyberlib-c?style=for-the-badge&label=OpenSSF%20Scorecard&logo=openssf" alt="OpenSSF Scorecard" height="28" /></a>
  <a href="#license"><img src="https://img.shields.io/badge/license-Apache--2.0%20OR%20MIT-blue.svg?style=for-the-badge" alt="License: Apache-2.0 OR MIT" height="28" /></a>
  <a href="#requirements"><img src="https://img.shields.io/badge/MSRV-1.89-93450a.svg?style=for-the-badge&logo=rust" alt="Minimum Rust version: 1.89" height="28" /></a>
</p>

`kyberlib-c` is a Rust crate that builds a shared library (`cdylib`), a
static library (`staticlib`) and an `rlib`, and exports one C function:
`kyberlib_mlkem768_validate_ek`. That function returns `0` when it is
given exactly 1184 bytes, the FIPS 203 length of an ML-KEM-768
encapsulation key, and `-1` otherwise. It does not inspect the bytes. It
does not generate keys, encapsulate or decapsulate.

This is an experimental preview. It is not published to crates.io or any
other registry, ships no C header, and you build it from source.

---

## Contents

**Getting started**

- [Install](#install): build from source
- [Requirements](#requirements): toolchain floor, platforms
- [Quick Start](#quick-start): call the function from C

**The kyberlib ecosystem**

- [The kyberlib ecosystem](#the-kyberlib-ecosystem): the library and the tools around it

**Library reference**

- [Capabilities at a glance](#capabilities-at-a-glance): what exists today
- [Ecosystem comparison](#ecosystem-comparison): comparison matrix
- [Benchmarks](#benchmarks): reference performance
- [Features](#features): Cargo features
- [Configuration](#configuration): toolchain and build options
- [Examples](#examples): runnable examples

**Operational**

- [When not to use kyberlib-c](#when-not-to-use-kyberlib-c): limitations
- [Development](#development): make targets and CI
- [Security](#security): reporting and posture
- [Documentation](#documentation): reference docs
- [Stability guarantees](#stability-guarantees): SemVer policy
- [License](#license)

---

## Install

`kyberlib-c` is not on any package registry. Build it from source:

```sh
git clone https://github.com/sebastienrousseau/kyberlib-c.git
cd kyberlib-c
cargo build --release
```

On Linux the build writes `target/release/libkyberlib_c.so` (shared) and
`target/release/libkyberlib_c.a` (static). To install them, run:

```sh
make install                      # into /usr/local/lib
make install PREFIX=$HOME/.local  # into ~/.local/lib
make uninstall                    # removes what make install wrote
```

`make install` builds the crate, then copies the static library and the
shared library (`.so` on Linux, `.dylib` on macOS) to `$(LIBDIR)`, which
defaults to `$(PREFIX)/lib`. It honours `DESTDIR` for staged installs.
No C header and no pkg-config file are installed, because none exists
yet.

To check a downloaded release against its signed tag, see
[`docs/VERIFYING.md`](docs/VERIFYING.md).

The build needs `kyberlib` 0.0.26 from crates.io.

---

## Requirements

- Rust 1.89 or later.
- A C compiler, to call the library from C.
- Built and tested on Linux x86_64 with Rust 1.89.0 and 1.100.1. macOS
  and Windows are not tested.

---

## Quick Start

No header ships yet, so declare the function yourself. Save this as
`example.c`:

```c
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>

/* No header ships with kyberlib-c yet: declare the one exported function. */
int32_t kyberlib_mlkem768_validate_ek(const uint8_t *ptr, size_t len);

int main(void) {
    uint8_t ek[1184] = {0};
    printf("1184 bytes: %d\n", kyberlib_mlkem768_validate_ek(ek, sizeof ek));
    printf("1183 bytes: %d\n", kyberlib_mlkem768_validate_ek(ek, sizeof ek - 1));
    printf("NULL:       %d\n", kyberlib_mlkem768_validate_ek(NULL, 1184));
    return 0;
}
```

Link it against the static library and run it (Linux):

```sh
cc -o example example.c target/release/libkyberlib_c.a -lpthread -ldl -lm
./example
```

```text
1184 bytes: 0
1183 bytes: -1
NULL:       -1
```

### Safety contract

`kyberlib_mlkem768_validate_ek(ptr, len)` reads `len` bytes from `ptr`.
When `ptr` is not null, it must point to memory valid for reads of `len`
bytes that nothing writes to during the call; otherwise the behaviour is
undefined. A null `ptr` is allowed and returns `-1`.

---

## The kyberlib ecosystem

kyberlib is one library and the tools built around it, all at version
0.0.26. `kyberlib`, `kyberlib-simd` and `kyberlib-wasm` are on crates.io.
`kyberlib-hybrid` and `kyberlib-pkcs8` are complete but stay
unpublished until the third-party audit. The CLI, the C library and the
two SDKs are experimental previews: built from source, not published,
and smaller than the library, as each row says.

| Component | Purpose | Use case |
| :--- | :--- | :--- |
| [`kyberlib`](https://github.com/sebastienrousseau/kyberlib/tree/main/crates/kyberlib) | FIPS 203 ML-KEM-512, -768 and -1024; typed `KemCore` API; optional `fips` backend. On crates.io | Any Rust program that needs post-quantum key exchange |
| [`kyberlib-wasm`](https://github.com/sebastienrousseau/kyberlib/tree/main/crates/kyberlib-wasm) | `wasm-bindgen` bindings for ML-KEM-768. On crates.io; no npm package | Browsers, Node.js, Deno, Cloudflare Workers |
| [`kyberlib-hybrid`](https://github.com/sebastienrousseau/kyberlib/tree/main/crates/kyberlib-hybrid) | RFC 10024 TLS hybrid groups X25519MLKEM768, SecP256r1MLKEM768 and SecP384r1MLKEM1024, and the X-Wing KEM. Unpublished until the audit | TLS stacks; HPKE-style protocols that need one hybrid secret |
| [`kyberlib-pkcs8`](https://github.com/sebastienrousseau/kyberlib/tree/main/crates/kyberlib-pkcs8) | RFC 9935 PKCS#8, SubjectPublicKeyInfo and PEM, including encrypted PKCS#8. Unpublished until the audit | Key files that OpenSSL 3.5 reads and writes |
| [`kyberlib-cli`](https://github.com/sebastienrousseau/kyberlib-cli) | Experimental preview: runs an ML-KEM-768 round trip, and all three parameter sets in an interactive terminal UI. Build from source | Trying kyberlib from a terminal |
| [`kyberlib-c`](https://github.com/sebastienrousseau/kyberlib-c) | Experimental preview: a C ABI with one function, which checks that an ML-KEM-768 encapsulation key is 1,184 bytes long (no FIPS 203 modulus check yet). Build from source | Early C integration testing |
| [`kyberlib-sdk-python`](https://github.com/sebastienrousseau/kyberlib-sdk-python) | Experimental preview: checks ML-KEM-768 key lengths in pure Python; it does not call kyberlib yet. Build from source | Following the Python API as it takes shape |
| [`kyberlib-sdk-typescript`](https://github.com/sebastienrousseau/kyberlib-sdk-typescript) | Experimental preview: checks ML-KEM-768 key lengths in TypeScript; it does not call `kyberlib-wasm` yet. Build from source | Following the TypeScript API as it takes shape |
| [kyberlib.com](https://kyberlib.com/) | Project website ([source](https://github.com/sebastienrousseau/kyberlib.github.io)) | Guides, security notes and the changelog |
| [docs.kyberlib.com](https://docs.kyberlib.com/kyberlib/index.html) | API reference for every crate in the workspace | Looking up types and functions |

---

## Capabilities at a glance

| Area | Capability | Status |
| :--- | :--- | :--- |
| C ABI | `kyberlib_mlkem768_validate_ek`: accepts 1184 bytes, rejects other lengths and a null pointer | Experimental |
| C ABI | FIPS 203 modulus check on the encapsulation key | Not implemented |
| C ABI | Key generation, encapsulation, decapsulation | Not implemented |
| C ABI | ML-KEM-512 and ML-KEM-1024 | Not implemented |
| Headers | A C header (`.h`) | Not shipped |
| Build outputs | Shared and static library (checked on Linux: `.so`, `.a`) | Available |
| Fuzzing | ClusterFuzzLite target `fuzz_c_ffi`, run in code-change mode (up to 300 seconds) on pull requests to `main` | Configured |

---

## Ecosystem comparison

`kyberlib-c` exposes one length check, so there is nothing to compare
yet. For the `kyberlib` library itself, see
[kyberlib docs/COMPARISON.md](https://github.com/sebastienrousseau/kyberlib/blob/main/docs/COMPARISON.md).

---

## Benchmarks

No benchmarks have been run for `kyberlib-c`. For the `kyberlib` library,
see
[kyberlib docs/BENCHMARKS.md](https://github.com/sebastienrousseau/kyberlib/blob/main/docs/BENCHMARKS.md).

---

## Features

`kyberlib-c` defines no Cargo features. It depends on `kyberlib` 0.0.26
with its default features.

---

## Configuration

There is nothing to configure. The crate builds with Cargo's default
profiles; `cargo build --release` gives an optimised library.

---

## Examples

- The C program in [Quick Start](#quick-start).
- Unit tests in [`src/lib.rs`](src/lib.rs) and C ABI contract tests in
  [`tests/ffi_contract.rs`](tests/ffi_contract.rs): `cargo test`.
- The fuzz target [`fuzz/fuzz_targets/fuzz_c_ffi.rs`](fuzz/fuzz_targets/fuzz_c_ffi.rs),
  run by ClusterFuzzLite.

---

## When not to use kyberlib-c

- To validate an ML-KEM-768 encapsulation key fully: the function checks
  the length only, not the FIPS 203 modulus check, so it accepts 1184
  bytes whatever they hold.
- For key exchange: there is no key generation, encapsulation or
  decapsulation in the C ABI.
- When you need a package: it is not published to any registry and ships
  no C header.
- When you need a stable ABI: the exported function may change in any
  `0.0.x` release.
- In production: it is an experimental preview, pre-1.0 (`0.0.26`), and
  not independently audited.

---

## Development

```bash
make build       # cargo build --release
make test        # cargo test
make lint        # cargo fmt --check, cargo clippy --all-targets -- -D warnings
make ci          # make lint, then make test
make coverage    # line and branch coverage (nightly, cargo-llvm-cov), fails under 80% of lines
make miri        # the tests under Miri (nightly)
make check-docs  # README headings, PR template sync, version carriers
make install     # make build, then install the libraries under PREFIX
make uninstall   # remove the installed libraries
```

`Cargo.lock` is committed, and every build, test and lint target passes
`--locked`, so local builds, CI and the release archive use the same
dependency versions.

GitHub Actions builds and tests the crate on Rust 1.89.0 and 1.100.1
with `RUSTFLAGS=-D warnings`, runs rustfmt and clippy with
`-D warnings`, runs the tests under Miri, and gates line and branch
coverage at 80% each, on every push to `main` or a `feat/**` branch and
on every pull request to `main`. It also runs the docs check,
markdownlint and REUSE lint, a DCO sign-off check and dependency review
on pull requests, and ClusterFuzzLite on pull requests to `main`.
Contribution rules, including the test policy and the review standards,
are in [`CONTRIBUTING.md`](CONTRIBUTING.md).

---

## Security

Report vulnerabilities according to [`SECURITY.md`](SECURITY.md).

---

## Documentation

- [`DEVELOPMENT.md`](DEVELOPMENT.md)
- [`docs/ARCHITECTURE.md`](docs/ARCHITECTURE.md)
- [`docs/ASSURANCE-CASE.md`](docs/ASSURANCE-CASE.md): threat model and security argument
- [`docs/VERIFYING.md`](docs/VERIFYING.md): check a release against its signed tag
- [`docs/ROADMAP.md`](docs/ROADMAP.md): what comes next
- [`GOVERNANCE.md`](GOVERNANCE.md): roles, continuity and bus factor
- [`CHANGELOG.md`](CHANGELOG.md)
- [`CONTRIBUTING.md`](CONTRIBUTING.md)

---

## Stability guarantees

`0.0.x` SemVer: the patch version is the breaking axis until `1.0.0`. The
C ABI is experimental and may change in any release.

---

## License

Dual-licensed under either of [Apache-2.0](LICENSE-APACHE) or [MIT](LICENSE-MIT).

### Independence disclaimer

kyberlib is an independent open-source project maintained in a personal capacity. It is not affiliated with or endorsed by any employer.
