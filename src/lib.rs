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
