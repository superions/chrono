#![no_main]
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: (chrono::DateTime<chrono::FixedOffset>, String)| {
    use chrono::Locale;
    use chrono::format::StrftimeItems;

    let (dt, fmt) = data;
    let _ = dt.format_with_items(StrftimeItems::new(&fmt)).try_to_string();
    let _ = dt.format_with_items(StrftimeItems::new_lenient(&fmt)).try_to_string();
    let _ = dt
        .format_with_items(StrftimeItems::new_with_locale(&fmt, Locale::en_US))
        .try_to_string();
    let _ = dt.try_to_rfc2822();
});
