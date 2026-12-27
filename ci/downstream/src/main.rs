//! Application code uses 0.5 directly. All three libraries still request 0.4.

use async_graphql::{EmptyMutation, EmptySubscription, Object, Request, Schema, Variables, value};
use chrono::{DateTime, FixedOffset, Month, Utc, Weekday, serde::ts_nanoseconds};
use num_traits::FromPrimitive;
use serde::{Deserialize, Serialize};
use serde_json::json;
use sqlx::{Connection, PgConnection, SqliteConnection};

struct Query;

#[Object]
impl Query {
    async fn echo(&self, instant: DateTime<FixedOffset>) -> DateTime<FixedOffset> {
        instant
    }
}

#[derive(Debug, PartialEq, Eq, Serialize, Deserialize)]
struct BridgeTimestampSerde {
    #[serde(with = "chrono04::serde::ts_seconds")]
    sec: DateTime<Utc>,
    #[serde(with = "chrono04::serde::ts_seconds_option")]
    sec_opt: Option<DateTime<Utc>>,
    #[serde(with = "chrono04::serde::ts_milliseconds")]
    milli: DateTime<Utc>,
    #[serde(with = "chrono04::serde::ts_milliseconds_option")]
    milli_opt: Option<DateTime<Utc>>,
    #[serde(with = "chrono04::serde::ts_microseconds")]
    micro: DateTime<Utc>,
    #[serde(with = "chrono04::serde::ts_microseconds_option")]
    micro_opt: Option<DateTime<Utc>>,
    #[serde(with = "chrono04::serde::ts_nanoseconds")]
    nano: DateTime<Utc>,
    #[serde(with = "chrono04::serde::ts_nanoseconds_option")]
    nano_opt: Option<DateTime<Utc>>,
}

fn check_bridge_traits_and_serde() -> Result<(), Box<dyn std::error::Error>> {
    // The 0.4 bridge unconditionally enables `num-traits` so 0.4 callers retain FromPrimitive.
    assert_eq!(chrono04::Month::from_u32(2), Some(Month::February));
    assert_eq!(chrono04::Month::from_u32(0), None);
    assert_eq!(chrono04::Month::from_u32(13), None);
    assert_eq!(chrono04::Weekday::from_u32(0), Some(Weekday::Mon));
    assert_eq!(chrono04::Weekday::from_u32(6), Some(Weekday::Sun));
    assert_eq!(chrono04::Weekday::from_u32(7), None);

    // Exercise every chrono04::serde::ts_* adapter on 0.5 DateTime<Utc> values (including pre-1970).
    let sample = BridgeTimestampSerde {
        sec: DateTime::from_timestamp(-42, 0).unwrap(),
        sec_opt: Some(DateTime::from_timestamp(1_700_000_000, 0).unwrap()),
        milli: DateTime::from_timestamp(-1, 500_000_000).unwrap(),
        milli_opt: None,
        micro: DateTime::from_timestamp(-1, 999_999_000).unwrap(),
        micro_opt: Some(DateTime::from_timestamp(0, 123_000).unwrap()),
        nano: DateTime::from_timestamp(-1, 999_999_999).unwrap(),
        nano_opt: Some(DateTime::from_timestamp(946_684_800, 123_456_789).unwrap()),
    };
    let encoded = serde_json::to_value(&sample)?;
    assert_eq!(
        encoded,
        json!({
            "sec": -42,
            "sec_opt": 1_700_000_000_i64,
            "milli": -500,
            "milli_opt": null,
            "micro": -1,
            "micro_opt": 123,
            "nano": -1,
            "nano_opt": 946_684_800_123_456_789_i64,
        })
    );
    let decoded: BridgeTimestampSerde = serde_json::from_value(encoded)?;
    assert_eq!(decoded, sample);
    Ok(())
}

#[tokio::main(flavor = "current_thread")]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    check_bridge_traits_and_serde()?;

    // A cast or conversion here would hide a split in type identity.
    let schedule: cron::Schedule = "0 0 0 29 2 *".parse()?;
    let start: chrono04::DateTime<FixedOffset> =
        DateTime::parse_from_rfc3339("2023-03-01T00:00:00+05:45")?;
    let leap_day: DateTime<FixedOffset> = schedule.after(&start).next().unwrap();
    assert_eq!(leap_day.to_rfc3339(), "2024-02-29T00:00:00+05:45");

    let schema = Schema::new(Query, EmptyMutation, EmptySubscription);
    let mut sqlite = SqliteConnection::connect("sqlite::memory:").await?;
    let mut db = PgConnection::connect(&std::env::var("DATABASE_URL")?).await?;

    // SQLx truncates to whole microseconds relative to PostgreSQL's 2000-01-01 epoch.
    // The final nanosecond before 1970 therefore maps to the Unix epoch on this path.
    for (wire, nanos, pg_micros) in [
        ("1970-01-01T00:00:00Z", 0_i64, 0_i64),
        ("1969-12-31T23:59:59.999999Z", -1_000, -1),
        ("1969-12-31T23:59:59.999999999Z", -1, 0),
        ("1969-12-31T20:30:00.123456-03:30", 123_456_000, 123_456),
        ("2000-01-01T05:45:00.123456789+05:45", 946_684_800_123_456_789, 946_684_800_123_456),
    ] {
        let local: DateTime<FixedOffset> = serde_json::from_value(json!(wire))?;
        let utc = local.with_timezone(&Utc);
        assert_eq!(serde_json::to_value(local)?, json!(wire));
        assert_eq!(ts_nanoseconds::serialize(&utc, serde_json::value::Serializer)?, json!(nanos));
        assert_eq!(ts_nanoseconds::deserialize(json!(nanos))?, utc);

        // A genuine GraphQL variable passes through both the input and output scalar.
        let request = Request::new("query($ts: DateTime!) { echo(instant: $ts) }")
            .variables(Variables::from_json(json!({ "ts": wire })));
        let response = schema.execute(request).await;
        assert!(response.errors.is_empty(), "{wire}: {:?}", response.errors);
        let expected = wire.replace('Z', "+00:00");
        assert_eq!(response.data, value!({ "echo": expected }), "{wire}");

        let stored: DateTime<Utc> =
            sqlx::query_scalar("SELECT ?").bind(utc).fetch_one(&mut sqlite).await?;
        assert_eq!(stored.timestamp_nanos_opt(), Some(nanos));

        // TIMESTAMPTZ preserves the instant, not the original numeric offset. Compare
        // PostgreSQL's own epoch calculation as well, so encode/decode errors cannot cancel.
        let (from_local, from_utc, epoch): (DateTime<Utc>, DateTime<Utc>, i64) = sqlx::query_as(
            "SELECT $1::timestamptz, $2::timestamptz, (EXTRACT(EPOCH FROM $1) * 1000000)::bigint",
        )
        .bind(local)
        .bind(utc)
        .fetch_one(&mut db)
        .await?;
        assert_eq!(epoch, pg_micros, "{wire}");
        assert_eq!(from_local, from_utc, "{wire}");
        assert_eq!(from_utc.timestamp_nanos_opt(), Some(pg_micros * 1_000), "{wire}");
    }
    sqlite.close().await?;
    db.close().await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::check_bridge_traits_and_serde;

    #[test]
    fn bridge_traits_and_serde() {
        check_bridge_traits_and_serde().unwrap();
    }
}
