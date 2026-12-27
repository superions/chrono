#![no_main]
use libfuzzer_sys::fuzz_target;
use serde::{Deserialize, Serialize};

#[derive(Deserialize, Serialize)]
struct TsAll {
    #[serde(with = "chrono::serde::ts_seconds")]
    s: chrono::DateTime<chrono::Utc>,
}

#[derive(Deserialize, Serialize)]
struct TsMillis {
    #[serde(with = "chrono::serde::ts_milliseconds")]
    ms: chrono::DateTime<chrono::Utc>,
}

#[derive(Deserialize, Serialize)]
struct TsMicros {
    #[serde(with = "chrono::serde::ts_microseconds")]
    us: chrono::DateTime<chrono::Utc>,
}

#[derive(Deserialize, Serialize)]
struct TsNanos {
    #[serde(with = "chrono::serde::ts_nanoseconds")]
    ns: chrono::DateTime<chrono::Utc>,
}

#[derive(Deserialize, Serialize)]
struct NaiveTsNanos {
    #[serde(with = "chrono::naive::serde::ts_nanoseconds")]
    ns: chrono::NaiveDateTime,
}

fuzz_target!(|data: &[u8]| {
    if let Ok(s) = std::str::from_utf8(data) {
        if let Ok(v) = serde_json::from_str::<TsAll>(s) {
            let _ = serde_json::to_string(&v);
        }
        if let Ok(v) = serde_json::from_str::<TsMillis>(s) {
            let _ = serde_json::to_string(&v);
        }
        if let Ok(v) = serde_json::from_str::<TsMicros>(s) {
            let _ = serde_json::to_string(&v);
        }
        if let Ok(v) = serde_json::from_str::<TsNanos>(s) {
            let _ = serde_json::to_string(&v).expect("deserialized ts_nanoseconds must serialize");
        }
        if let Ok(v) = serde_json::from_str::<NaiveTsNanos>(s) {
            let _ = serde_json::to_string(&v)
                .expect("deserialized naive ts_nanoseconds must serialize");
        }
        let _ = serde_json::from_str::<chrono::DateTime<chrono::FixedOffset>>(s);
        let _ = serde_json::from_str::<chrono::NaiveDateTime>(s);
    }
    let _ = postcard::from_bytes::<TsNanos>(data);
    let _ = postcard::from_bytes::<NaiveTsNanos>(data);
});
