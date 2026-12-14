// SPDX-FileCopyrightText: 2026 Sebastien Rousseau
// SPDX-License-Identifier: Apache-2.0 OR MIT
use core::slice;
use kyberlib::MlKem768EncapKey;

/// Checks the length of a candidate ML-KEM-768 encapsulation key.
///
/// Returns `0` when `len` is 1184, the FIPS 203 ML-KEM-768 encapsulation
/// key length, and `-1` otherwise, including when `ptr` is null.
///
/// Only the length is checked. The bytes are not inspected: the FIPS 203
/// modulus check (every coefficient below q = 3329) is not performed, so a
/// `0` result does not mean the key would pass that check.
///
/// # Safety
///
/// When `ptr` is not null, it must be valid for reads of `len` bytes, and
/// that memory must not be written to while the function runs. A null
/// `ptr` is allowed and returns `-1`.
#[no_mangle]
pub unsafe extern "C" fn kyberlib_mlkem768_validate_ek(ptr: *const u8, len: usize) -> i32 {
    if ptr.is_null() {
        return -1;
    }
    let bytes = slice::from_raw_parts(ptr, len);
    if MlKem768EncapKey::try_from_slice(bytes).is_ok() {
        0
    } else {
        -1
    }
}

#[cfg(test)]
mod tests {
    use super::kyberlib_mlkem768_validate_ek;

    const EK_LEN: usize = 1184;

    fn validate(bytes: &[u8]) -> i32 {
        // SAFETY: `bytes` is a live slice, valid for `bytes.len()` reads.
        unsafe { kyberlib_mlkem768_validate_ek(bytes.as_ptr(), bytes.len()) }
    }

    #[test]
    fn null_pointer_is_rejected() {
        // SAFETY: a null pointer is part of the documented contract.
        let rc = unsafe { kyberlib_mlkem768_validate_ek(core::ptr::null(), EK_LEN) };
        assert_eq!(rc, -1);
    }

    #[test]
    fn wrong_lengths_are_rejected() {
        for len in [0, 1, EK_LEN - 1, EK_LEN + 1, 800, 1568] {
            assert_eq!(validate(&vec![0u8; len]), -1, "len {len}");
        }
    }

    #[test]
    fn correct_length_is_accepted() {
        assert_eq!(validate(&[0u8; EK_LEN]), 0);
    }

    #[test]
    fn coefficients_are_not_checked() {
        // 0xFF bytes decode to coefficients of 4095, above q = 3329, so the
        // FIPS 203 modulus check would reject this key. This function does
        // not run that check and accepts it on length alone.
        assert_eq!(validate(&[0xFFu8; EK_LEN]), 0);
    }
}
