<!-- SPDX-FileCopyrightText: 2026 Sebastien Rousseau -->
<!-- SPDX-License-Identifier: Apache-2.0 OR MIT -->

# Assurance case

An assurance case is an argument, backed by evidence, that the software
is adequately secure for what it does. This one is short, because
`kyberlib-c` does very little: it exports one C function,
`kyberlib_mlkem768_validate_ek`, that checks the length of a candidate
ML-KEM-768 encapsulation key.

## What this software is

A Rust crate built as a shared library, a static library and an `rlib`.
It is an experimental C ABI over
[`kyberlib`](https://github.com/sebastienrousseau/kyberlib), the Rust
FIPS 203 ML-KEM implementation. Its one exported function:

```c
int32_t kyberlib_mlkem768_validate_ek(const uint8_t *ptr, size_t len);
```

returns `-1` for a null `ptr`, `0` when `len` is 1184, and `-1` for any
other length. It does not inspect the bytes, allocate, or keep state. See
[`ARCHITECTURE.md`](ARCHITECTURE.md).

## Threat model

- **The caller is C code** and may pass anything: a null pointer, a zero
  or huge length, an unaligned pointer, or bytes chosen by an attacker
  who supplied the key.
- **The key bytes are untrusted.** A key that arrives over a network is
  attacker-controlled. The function must not crash, read out of bounds or
  leak through its return value anything beyond "length is 1184".
- **Out of scope:** a caller that breaks the documented safety contract
  (a non-null `ptr` that is not valid for `len` bytes), defects in
  `kyberlib`, the Rust compiler or the C toolchain, and side channels of
  the process as a whole.

## Trust boundary

The boundary is the C ABI. Everything on the C side is untrusted; inside
the boundary is safe Rust plus the one `unsafe` operation needed to turn
a raw pointer and a length into a slice. That operation is the only
`unsafe` code in the crate.

The contract, stated in the function's `# Safety` section and in the
README: when `ptr` is not null, it must be valid for reads of `len` bytes
that nothing writes to during the call. A null `ptr` is allowed and
returns `-1`. Rust cannot check the first half of that contract; it is
the C caller's obligation, as it is for `memcpy`.

## Input validation at the boundary

| Input | Validation | Evidence |
| :--- | :--- | :--- |
| `ptr` is null | Rejected with `-1` before any read, whatever `len` is (including `SIZE_MAX`) | `null_pointer_is_rejected_whatever_the_length` in [`tests/ffi_contract.rs`](../tests/ffi_contract.rs) |
| `len` is 0 | Rejected with `-1` | `empty_input_is_rejected` |
| `len` is not 1184 | Rejected with `-1`; every length from 0 to 1185 is checked | `every_length_but_the_key_length_is_rejected` |
| `len` shorter than the buffer | Only `len` bytes are viewed; nothing past them is read | `only_len_bytes_are_considered` |
| Unaligned `ptr` | Allowed: the input is bytes | `unaligned_pointer_is_accepted` |
| Key bytes | Not modified (`const` pointer, shared slice) | `input_is_not_modified` |
| Key bytes above q | Accepted on length alone: the FIPS 203 modulus check is **not** performed, and the docs say so | `coefficients_are_not_checked` in [`src/lib.rs`](../src/lib.rs) |

## Common weaknesses countered

| Weakness | How it is countered |
| :--- | :--- |
| CWE-476 NULL pointer dereference | `ptr` is checked for null before the slice is built |
| CWE-125 out-of-bounds read | The function reads at most `len` bytes, through a bounds-checked slice; a too-short or too-long input is rejected by length |
| CWE-787 out-of-bounds write | The function writes nothing; the input is a `const` pointer |
| CWE-401 / CWE-415 / CWE-416 memory leak, double free, use after free | The function allocates nothing and keeps no pointer after it returns |
| Undefined behaviour in the `unsafe` code | The tests run under Miri in CI, which reports undefined behaviour the native run cannot see |
| Panic unwinding across the FFI boundary | No path in the function panics: the null check precedes the slice, and the length check returns a `Result`, not a panic |
| CWE-20 improper input validation, from arbitrary input | The fuzz target [`fuzz_c_ffi`](../fuzz/fuzz_targets/fuzz_c_ffi.rs) calls the function with arbitrary bytes; ClusterFuzzLite runs it on every pull request to `main` |
| Vulnerable or malicious dependencies | One runtime dependency, `kyberlib`; Dependabot and the `Dependency review` check watch it, and no dependency is added without the maintainer's approval |

## The evidence

- The tests in [`src/lib.rs`](../src/lib.rs) and
  [`tests/ffi_contract.rs`](../tests/ffi_contract.rs), run on every pull
  request on Rust 1.89.0 and 1.100.1 with `RUSTFLAGS=-D warnings`.
- `cargo clippy --all-targets -- -D warnings` in CI.
- The same tests under Miri in CI.
- Line and branch coverage measured with `cargo-llvm-cov` and gated at
  80% each in CI.
- The `fuzz_c_ffi` target, run by ClusterFuzzLite on pull requests.
- Signed commits on a protected `main`, and REUSE-compliant licensing.

The CI jobs are defined in
[`.github/workflows/ci.yml`](../.github/workflows/ci.yml) and
[`.github/workflows/cifuzz.yml`](../.github/workflows/cifuzz.yml).

## What this case does not claim

- It does not claim that an accepted key is a valid ML-KEM-768 key. The
  function checks the length only.
- It does not claim safety for a caller that breaks the contract: a
  non-null pointer that is not valid for `len` bytes is undefined
  behaviour, and no Rust code can detect it.
- It does not claim the absence of defects in `kyberlib`, the compiler or
  the C toolchain.
- It does not claim independent review. The project has one maintainer,
  and no third party has audited it.

## Reporting a problem with this case

An input that makes the function crash, read outside `len` bytes, or
return anything other than what this case states is a vulnerability.
Report it as [`SECURITY.md`](../SECURITY.md) says.
