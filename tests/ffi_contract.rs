// SPDX-FileCopyrightText: 2026 Sebastien Rousseau
// SPDX-License-Identifier: Apache-2.0 OR MIT

//! Edge cases of the C ABI contract, called from outside the crate as a C
//! caller would: through an `extern "C"` function pointer.

use kyberlib_c::kyberlib_mlkem768_validate_ek;

type ValidateEk = unsafe extern "C" fn(*const u8, usize) -> i32;

const EK_LEN: usize = 1184;
const VALIDATE: ValidateEk = kyberlib_mlkem768_validate_ek;

fn call(bytes: &[u8], len: usize) -> i32 {
    assert!(len <= bytes.len(), "test bug: len exceeds the buffer");
    // SAFETY: `bytes` is live and valid for reads of `len <= bytes.len()` bytes.
    unsafe { VALIDATE(bytes.as_ptr(), len) }
}

#[test]
fn null_pointer_is_rejected_whatever_the_length() {
    for len in [0, 1, EK_LEN, usize::MAX] {
        // SAFETY: a null pointer is allowed by the contract and never read.
        let rc = unsafe { VALIDATE(core::ptr::null(), len) };
        assert_eq!(rc, -1, "null with len {len}");
    }
}

#[test]
fn empty_input_is_rejected() {
    let empty: [u8; 0] = [];
    assert_eq!(call(&empty, 0), -1);
}

#[test]
fn only_len_bytes_are_considered() {
    // A larger buffer passed with the exact key length is accepted, and the
    // same buffer passed with its full length is not.
    let buf = vec![0u8; EK_LEN + 16];
    assert_eq!(call(&buf, EK_LEN), 0);
    assert_eq!(call(&buf, buf.len()), -1);
}

#[test]
fn every_length_but_the_key_length_is_rejected() {
    let buf = vec![0u8; EK_LEN + 1];
    for len in 0..=buf.len() {
        let want = if len == EK_LEN { 0 } else { -1 };
        assert_eq!(call(&buf, len), want, "len {len}");
    }
}

#[test]
fn unaligned_pointer_is_accepted() {
    // The function reads bytes, so any address is valid; start at offset 1.
    let buf = vec![0u8; EK_LEN + 1];
    assert_eq!(call(&buf[1..], EK_LEN), 0);
}

#[test]
fn input_is_not_modified() {
    let buf: Vec<u8> = (0..EK_LEN).map(|i| (i % 251) as u8).collect();
    let before = buf.clone();
    assert_eq!(call(&buf, EK_LEN), 0);
    assert_eq!(buf, before);
}
