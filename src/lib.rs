// SPDX-License-Identifier: Apache-2.0 OR MIT
use core::slice;
use kyberlib::{MlKem768, MlKem768Ciphertext, MlKem768EncapKey};

#[no_mangle]
pub unsafe extern "C" fn kyberlib_mlkem768_validate_ek(ptr: *const u8, len: usize) -> i32 {
    if ptr.is_null() { return -1; }
    let bytes = slice::from_raw_parts(ptr, len);
    if MlKem768EncapKey::try_from_slice(bytes).is_ok() { 0 } else { -1 }
}
