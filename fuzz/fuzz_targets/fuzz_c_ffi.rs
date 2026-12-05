#![no_main]
use libfuzzer_sys::fuzz_target;
fuzz_target!(|data: &[u8]| {
    let _ = unsafe { kyberlib_c::kyberlib_mlkem768_validate_ek(data.as_ptr(), data.len()) };
});
