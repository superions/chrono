//! Application code uses 0.5 directly. All three libraries still request 0.4.

use async_graphql::{EmptyMutation, EmptySubscription, Object, Request, Schema, Variables, value};
use chrono::{DateTime, FixedOffset, Utc, serde::ts_nanoseconds};
use serde_json::json;
use sqlx::{Connection, PgConnection, SqliteConnection};

struct Query;

#[Object]
impl Query {
    async fn echo(&self, instant: DateTime<FixedOffset>) -> DateTime<FixedOffset> {
        instant
    }
}

#[tokio::main(flavor = "current_thread")]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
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
