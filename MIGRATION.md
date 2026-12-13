# Migrating from Chrono 0.4 to 0.5

0.5 introduces breaking changes. Use the same release tag or full commit ID
for both package selectors. The library uses the Rust
2024 edition and requires Rust and Cargo 1.85 or newer. Consumers may keep their
own edition.

## Dependency boundaries

### Applications with 0.4 dependencies

Rust treats timestamps from two independently compiled versions as distinct
types. For applications whose dependencies use the shared API, the opt-in
[`chrono` 0.4 bridge](compat/chrono-04/src/lib.rs) re-exports the 0.5 types
directly. There is one implementation and no timestamp conversion. This
uses Cargo's [semver trick](https://doc.rust-lang.org/cargo/reference/resolver.html#version-incompatibility-hazards).
The Git-only bridge requires the same compiler as 0.5.

At the **application workspace root**, use both entries below. Single packages
use `[dependencies]` in place of `[workspace.dependencies]`. Keep the version selectors so Cargo
can distinguish both packages in the same repository.

```toml
[workspace.dependencies]
chrono = { version = "=0.5.0", git = "https://github.com/superions/chrono.git", tag = "v0.5.0", features = ["serde"] }

[patch.crates-io]
chrono = { version = "=0.4.47", git = "https://github.com/superions/chrono.git", tag = "v0.5.0" }
```

1. Resolve in an isolated checkout. Inspect the lock diff and `cargo tree -d`.
   Expect exactly `chrono 0.4.47+bridge.2` and `chrono 0.5.0` from
   the same commit. The former depends only on the latter. Reject any
   additional Chrono implementation, unused patch or registry fallback.
   Review the source identity and license of both packages in audit and
   distribution tooling. Both are covered by the repository's LICENSE.txt.
2. Check each dependency's feature requests. The bridge enables `num-traits`
   for the old conversion traits and forwards the [listed features](compat/chrono-04/Cargo.toml).
   It does not restore removed APIs, archive support, or the old compiler
   minimum. If a dependency needs those, keep the application on 0.4 until
   it can migrate. Never read old archives through this bridge.
3. Run all application checks with the resolved lock. Exercise actual storage,
   wire and scheduling boundaries. See [the executable example](ci/downstream/src/main.rs)
   for SQLx, async-graphql and cron. Run `bash ci/check-downstream.sh`
   with `DATABASE_URL` pointing to an isolated PostgreSQL test database.
4. Remove the patch once `cargo tree -i chrono@0.4.47` has no remaining
   consumers. Keep the original manifests and lock revision available for
   rollback until persisted data has been read successfully by both builds.

For applications adopting 0.5 without any 0.4 dependencies, omit the patch.
The [wire fixture](ci/compat/src/main.rs) separately exercises data exchange
with upstream 0.4.46 and the [0.4.47 fork](https://github.com/superions/chrono/commit/7cdf2da2e4804e1063bac979eaec6b9c7ddc0804), including leap seconds.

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

Use `DelayedFormat::write_to` to stream into an existing buffer. A format
error may leave a prefix in the destination. `Display` formats the full
value before writing, preserving 0.4 padding and precision semantics.

For timestamps from files and other external sources, prefer
`DateTime::<Utc>::from_system_time(value)` and `datetime.to_system_time()`.
They return `None` on range failure. Existing `From` conversions still panic
outside the destination range. System clocks may have lower precision or
normalize leap seconds.

## Legacy archives

The 0.7 archive backend is unsupported and affected by
[RUSTSEC-2026-0235](https://rustsec.org/advisories/RUSTSEC-2026-0235.html).
Chrono 0.5 has no built-in rkyv reader. Enabling Serde cannot decode rkyv bytes.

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
