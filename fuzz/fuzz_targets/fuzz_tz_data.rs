#![no_main]
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: (&[u8], &[u8])| {
    chrono::__fuzz::fuzz_tz_data(data.0, data.1);
});
