//! Exercise the wire boundary without introducing a second Chrono into the library.

use chrono::{DateTime, FixedOffset, TimeDelta, Utc};
use serde_json::{from_slice, to_vec};

// Both historical implementations must write and read the same values.
// A patched 0.4 bridge would turn this into a same-version round trip.
macro_rules! check_wire {
    ($legacy:ident) => {{
        // DateTime equality ignores the original offset. Check it independently.
        for wire in [
            "1969-12-31T23:59:59.999999999+00:00",
            "2000-02-29T05:45:00.123456789+05:45",
            "2016-12-31T23:59:60.125+00:00",
            "2026-10-25T01:30:00-03:30",
        ] {
            let old = $legacy::DateTime::parse_from_rfc3339(wire).unwrap();
            let new: DateTime<FixedOffset> = from_slice(&to_vec(&old).unwrap()).unwrap();
            assert_eq!(new.timestamp(), old.timestamp());
            assert_eq!(new.timestamp_subsec_nanos(), old.timestamp_subsec_nanos());
            assert_eq!(new.offset().local_minus_utc(), old.offset().local_minus_utc());
            let restored: $legacy::DateTime<$legacy::FixedOffset> =
                from_slice(&to_vec(&new).unwrap()).unwrap();
            assert_eq!(restored, old);
            assert_eq!(restored.offset(), old.offset());
        }

        // RFC 3339 cannot represent offsets containing seconds. Transfer typed fields.
        let offset = $legacy::FixedOffset::west_opt(2_471).unwrap();
        let old = $legacy::DateTime::from_timestamp(-1, 123).unwrap().with_timezone(&offset);
        let new = DateTime::<Utc>::from_timestamp(old.timestamp(), old.timestamp_subsec_nanos())
            .unwrap()
            .with_timezone(&FixedOffset::east_opt(old.offset().local_minus_utc()).unwrap());
        assert_eq!(new.offset().local_minus_utc(), -2_471);
        assert_eq!(new.naive_local().to_string(), old.naive_local().to_string());

        let new = TimeDelta::nanoseconds(-1);
        let old: $legacy::TimeDelta = from_slice(&to_vec(&new).unwrap()).unwrap();
        assert_eq!(old.num_nanoseconds(), Some(-1));
        assert_eq!(from_slice::<TimeDelta>(&to_vec(&old).unwrap()).unwrap(), new);
    }};
}

fn main() {
    check_wire!(chrono04);
    check_wire!(fork047);
}
