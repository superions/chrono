#![no_main]
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    chrono::__fuzz::fuzz_posix_tz(data);
});
