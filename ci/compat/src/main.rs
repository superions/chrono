//! Exercise the wire boundary without introducing a second Chrono into the library.

use chrono::{DateTime, FixedOffset, TimeDelta, Utc};
use serde_json::{from_slice, to_vec};

fn main() {
    // DateTime equality ignores the original offset. Check it independently.
    for wire in [
        "1969-12-31T23:59:59.999999999+00:00",
        "2000-02-29T05:45:00.123456789+05:45",
        "2016-12-31T23:59:60.125+00:00",
        "2026-10-25T01:30:00-03:30",
    ] {
        let old = chrono04::DateTime::parse_from_rfc3339(wire).unwrap();
        let new: DateTime<FixedOffset> = from_slice(&to_vec(&old).unwrap()).unwrap();
        assert_eq!(new.timestamp(), old.timestamp());
        assert_eq!(new.timestamp_subsec_nanos(), old.timestamp_subsec_nanos());
        assert_eq!(new.offset().local_minus_utc(), old.offset().local_minus_utc());
        let restored: chrono04::DateTime<chrono04::FixedOffset> =
            from_slice(&to_vec(&new).unwrap()).unwrap();
        assert_eq!(restored, old);
        assert_eq!(restored.offset(), old.offset());
    }

    // RFC 3339 cannot represent offsets containing seconds. Transfer typed fields.
    let offset = chrono04::FixedOffset::west_opt(2_471).unwrap();
    let old = chrono04::DateTime::from_timestamp(-1, 123).unwrap().with_timezone(&offset);
    let new = DateTime::<Utc>::from_timestamp(old.timestamp(), old.timestamp_subsec_nanos())
        .unwrap()
        .with_timezone(&FixedOffset::east_opt(old.offset().local_minus_utc()).unwrap());
    assert_eq!(new.offset().local_minus_utc(), -2_471);
    assert_eq!(new.naive_local().to_string(), old.naive_local().to_string());

    let new = TimeDelta::nanoseconds(-1);
    let old: chrono04::TimeDelta = from_slice(&to_vec(&new).unwrap()).unwrap();
    assert_eq!(old.num_nanoseconds(), Some(-1));
    assert_eq!(from_slice::<TimeDelta>(&to_vec(&old).unwrap()).unwrap(), new);
}
