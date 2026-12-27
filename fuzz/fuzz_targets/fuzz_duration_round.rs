#![no_main]
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: (chrono::DateTime<chrono::FixedOffset>, i64, u32, u16)| {
    use chrono::{DurationRound, SubsecRound, TimeDelta};

    let (dt, secs, nanos, digits) = data;
    if let Some(delta) = TimeDelta::new(secs, nanos) {
        let _ = dt.duration_round(delta);
        let _ = dt.duration_trunc(delta);
        let _ = dt.duration_round_up(delta);
        let naive = dt.naive_utc();
        let _ = naive.duration_round(delta);
        let _ = naive.duration_trunc(delta);
        let _ = naive.duration_round_up(delta);
    }
    let _ = dt.try_round_subsecs(digits);
    let _ = dt.naive_utc().try_round_subsecs(digits);
});
