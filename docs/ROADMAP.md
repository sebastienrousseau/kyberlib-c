<!-- SPDX-FileCopyrightText: 2026 Sebastien Rousseau -->
<!-- SPDX-License-Identifier: Apache-2.0 OR MIT -->

# Roadmap

This is the intended order of work, not a schedule. Nothing here has a
date, and an item moves only when the one before it is done and tested.

## Where this is

`kyberlib-c` exports one C function, `kyberlib_mlkem768_validate_ek`,
which accepts 1184 bytes and rejects a null pointer or any other length.
It does not inspect the bytes, ships no C header, and is not published to
any registry. See [`ARCHITECTURE.md`](ARCHITECTURE.md).

## The order

1. **The FIPS 203 modulus check.** Make `kyberlib_mlkem768_validate_ek`
   reject a key whose coefficients are not all below q = 3329, so that
   `0` means the key passes FIPS 203's encapsulation-key check, not only
   that its length is right. The test `coefficients_are_not_checked`
   documents today's behaviour and will change with it.
2. **A C header.** Ship a `kyberlib_c.h` that declares every exported
   function with its safety contract, so callers stop declaring the
   function by hand as the README's Quick Start does today.
3. **Key generation, encapsulation and decapsulation for ML-KEM-768.**
   The functions that make the library useful for key exchange, each
   with a `# Safety` section, null and length checks at the boundary,
   tests that run under Miri, and a fuzz target.
4. **ML-KEM-512 and ML-KEM-1024**, once the ML-KEM-768 surface is stable.
5. **Testing on macOS and Windows.** CI builds and tests on Linux only
   today.

## What is deliberately absent

- **Cryptography of its own.** All ML-KEM work is done by
  [`kyberlib`](https://github.com/sebastienrousseau/kyberlib); this crate
  is only the C ABI over it.
- **A stable ABI before 1.0.** The exported functions may change in any
  `0.0.x` release, as the README's stability section says.

## Changing this roadmap

Propose a change in an issue or a pull request against this file.
