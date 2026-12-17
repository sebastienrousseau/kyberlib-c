<!-- SPDX-FileCopyrightText: 2026 Sebastien Rousseau -->
<!-- SPDX-License-Identifier: Apache-2.0 OR MIT -->

# Architecture

`kyberlib-c` is one Rust source file, [`src/lib.rs`](../src/lib.rs),
built as a `cdylib`, a `staticlib` and an `rlib`. Its only dependency is
`kyberlib` 0.0.26.

It exports one C function:

```c
int32_t kyberlib_mlkem768_validate_ek(const uint8_t *ptr, size_t len);
```

The function returns `-1` for a null `ptr`. Otherwise it views the `len`
bytes at `ptr` as a slice and passes it to
`kyberlib::MlKem768EncapKey::try_from_slice`, which accepts exactly 1184
bytes (the ML-KEM-768 encapsulation key length) and does not inspect them.
The function returns `0` on success and `-1` on failure. It allocates
nothing on the heap and keeps no state.

There is no C header, no `cbindgen` step, and no key generation,
encapsulation or decapsulation in the C ABI yet.

The fuzz target [`fuzz/fuzz_targets/fuzz_c_ffi.rs`](../fuzz/fuzz_targets/fuzz_c_ffi.rs)
calls the function with arbitrary bytes.

The unit tests in [`src/lib.rs`](../src/lib.rs) and the C ABI contract
tests in [`tests/ffi_contract.rs`](../tests/ffi_contract.rs) cover the
null-pointer and length edge cases; CI also runs them under Miri. The
security argument is in [`ASSURANCE-CASE.md`](ASSURANCE-CASE.md).
