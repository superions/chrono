#![no_main]
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    use chrono::FixedOffset;
    use std::str::FromStr;

    if let Ok(s) = std::str::from_utf8(data)
        && let Ok(off) = FixedOffset::from_str(s)
    {
        let formatted = off.to_string();
        assert_eq!(FixedOffset::from_str(&formatted), Ok(off));
    }
});
