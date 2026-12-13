# Migrating from Chrono 0.4 to the 0.5 alpha

This branch is an unpublished compatibility break. Use a separate test checkout
and pin the reviewed Git revision when evaluating it. The library uses the Rust
2024 edition and requires Rust and Cargo 1.85 or newer. Consumers may keep their
own edition.

## Dependency boundaries

A library that exposes Chrono 0.4 values still requires 0.4. Check for duplicate
versions with `cargo tree -d` and inspect the users of each with `cargo tree -i`.
Coordinate upgrades across SQL, GraphQL, scheduling and other public boundaries.
Keep a 0.4 adapter at any boundary still using those types. Convert through typed
fields or a documented interchange format and test for loss of offset, fractional
precision and leap-second information.

## Features and APIs

| Removed in 0.5 | Migration |
| --- | --- |
| `rkyv`, `rkyv-16`, `rkyv-32`, `rkyv-64`, `rkyv-validation`, `chrono::rkyv` and archive derives | Migrate stored data before switching readers. See below. |
| Unconditional `num_traits::FromPrimitive` for `Month` and `Weekday` | Enable `num-traits` or use `TryFrom<u8>` (January = 1, Monday = 0). Large integers no longer wrap into a valid month. |
| `oldtime`, `libc` | Remove the empty feature selections. |
| `winapi`, implicit `windows-link` | Use `clock` for local time. The Windows dependency is private. |
| `core-error` | Remove the feature. Error types implement `core::error::Error` without `std`. Custom `DurationRound::Err` types must implement this trait. |
| `MIN_DATE`, `MAX_DATE`, `MIN_DATETIME`, `MAX_DATETIME` | Use `NaiveDate::{MIN, MAX}` or `NaiveDateTime::{MIN, MAX}` as associated constants. Use `DateTime::<Utc>::MIN_UTC` or `MAX_UTC` for UTC datetimes and `Date::<Utc>` constants for legacy dates. |
| `format::format`, `format::format_item` | Use `format_with_items` and write the resulting `DelayedFormat` with `write_to` or `Display`. For one item, pass `core::iter::once(item)`. |

`Month::num_days` now rejects years outside the supported date range for
every month. Signed duration division truncates once toward zero and floating
point conversions retain small negative fractions of a second.

Unpadded, untruncated `Display` now writes directly to the sink. On error
a prefix may have been written. Use an intermediate string when a destination
must receive a complete record. Width and precision still apply to the whole
formatted value.

## Legacy archives

The 0.7 archive backend is unsupported and affected by
[RUSTSEC-2026-0235](https://rustsec.org/advisories/RUSTSEC-2026-0235.html).
The alpha has no built-in rkyv reader. Enabling Serde cannot decode rkyv bytes.

1. Preserve the original records and identify the writer version, archive width,
   schema, byte order and application-specific wrappers. Reject unknown inputs.
2. Use the existing 0.4 application in isolation to export only trusted records
   whose origin and integrity can be established. For untrusted archives,
   regenerate from an authoritative source. Do not rely on legacy validation.
3. Choose a versioned application schema. For an instant with a fixed offset,
   retain Unix seconds, subsecond nanoseconds and signed offset seconds
   separately. Store the zone ID when needed for future civil-time calculations.
   Preserve naive dates and wall times as calendar fields. Avoid inferring UTC.
4. Reconstruct values with checked constructors. Compare counts and logical
   values, including negative timestamps, sub-minute offsets and leap seconds.
   Rehearse a rollback to the old reader on the untouched records before switching.
