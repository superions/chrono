//! Exchange only locally generated fixtures between the release and the candidate.

use chrono::{Month, NaiveDate, TimeDelta};
use std::path::PathBuf;

fn main() {
    let mut args = std::env::args_os().skip(1);
    let output = PathBuf::from(args.next().expect("output path"));
    let sample = (
        NaiveDate::from_ymd_opt(1968, 2, 29).unwrap().and_hms_nano_opt(23, 59, 59, 123).unwrap(),
        TimeDelta::nanoseconds(-1),
        Month::February,
    );
    let bytes = rkyv::to_bytes::<_, 64>(&sample).unwrap();
    std::fs::write(output, &bytes).unwrap();
    if let Some(input) = args.next() {
        let mut archive = rkyv::AlignedVec::new();
        archive.extend_from_slice(&std::fs::read(input).unwrap());
        let decoded =
            rkyv::from_bytes::<(chrono::NaiveDateTime, TimeDelta, Month)>(&archive).unwrap();
        assert_eq!(decoded, sample);
    }
    // A Month discriminant outside the enum must fail structural validation.
    let mut invalid = rkyv::to_bytes::<_, 1>(&Month::January).unwrap();
    invalid[0] = u8::MAX;
    assert!(rkyv::from_bytes::<Month>(&invalid).is_err());
}
