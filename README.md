# Chrono 0.5 for Rust

[API documentation](https://superions.github.io/chrono/chrono/) · [Releases](https://github.com/superions/chrono/releases) · [Migration from 0.4](MIGRATION.md) · [Security](SECURITY.md)

This is the independent [superions fork](https://github.com/superions/chrono).
Its 0.5 releases are distributed through GitHub. The crate named `chrono` on
crates.io is maintained separately. See the [upstream maintenance notice](https://github.com/chronotope/chrono/issues/1768).

## Installation

For a standalone application on Rust 1.85 or newer:

```toml
[dependencies]
chrono = { git = "https://github.com/superions/chrono.git", tag = "v0.5.0", version = "=0.5.0" }
```

```rust
use chrono::{DateTime, Utc};

let instant = DateTime::parse_from_rfc3339("2027-03-28T09:00:00+02:00").unwrap();
assert_eq!(instant.with_timezone(&Utc).to_rfc3339(), "2027-03-28T07:00:00+00:00");
```

If other libraries exchange Chrono 0.4 types with your application, follow
the [bridge instructions](MIGRATION.md#applications-with-04-dependencies)
before updating. Mixing separate implementations gives you different Rust types.

## Scope

Chrono aims to provide all functionality needed to do correct operations on dates and times in the
[proleptic Gregorian calendar](https://en.wikipedia.org/wiki/Proleptic_Gregorian_calendar):

* The [`DateTime`](https://superions.github.io/chrono/chrono/struct.DateTime.html) type is timezone-aware
  by default, with separate timezone-naive types.
* Operations that may produce an invalid or ambiguous date and time return `Option` or
  [`MappedLocalTime`](https://superions.github.io/chrono/chrono/offset/type.MappedLocalTime.html).
* Configurable parsing and formatting with an `strftime` inspired date and time formatting syntax.
* The [`Local`](https://superions.github.io/chrono/chrono/offset/struct.Local.html) timezone works with
  the current timezone of the OS.
* Types and operations are implemented to be reasonably efficient.

Chrono uses system timezone data for local time. No timezone database is bundled.

## Documentation

GitHub Pages tracks `main`. For the exact API of a release, check out its tag
and run `cargo doc --all-features --no-deps --open`. See [maintenance and release policy](MAINTENANCE.md).

## Limitations

* Only the proleptic Gregorian calendar (i.e. extended to support older dates) is supported.
* Date types are limited to about +/- 262,000 years from the common epoch.
* Time types are limited to nanosecond accuracy.
* Leap seconds can be represented, but Chrono does not fully support them.
  See [Leap Second Handling](https://superions.github.io/chrono/chrono/naive/struct.NaiveTime.html#leap-second-handling).

## Crate features

Default features:

* `alloc`: Enable features that depend on allocation (primarily string formatting).
* `std`: Enables functionality that depends on the standard library. This is a superset of `alloc`
  and adds interoperation with standard library types and traits.
* `clock`: Enables reading the local timezone (`Local`). This is a superset of `now`.
* `now`: Enables reading the system time (`now`).
* `wasmbind`: Interface with the JS Date API for the `wasm32` target.

Optional features:

* `serde`: Enable serialization/deserialization via [serde].
* `defmt`: Enable compact formatting on embedded targets.
* `num-traits`: Enable `FromPrimitive` for `Month` and `Weekday`.
* `arbitrary`: Construct arbitrary instances of a type with the Arbitrary crate.
* `unstable-locales`: Enable localization. This adds various methods with a `_localized` suffix.
  The implementation and API may change or even be removed in a patch release. Feedback welcome.

[serde]: https://github.com/serde-rs/serde

## Rust version requirements

The Minimum Supported Rust Version (MSRV) is currently **Rust 1.85.0**.

The 0.5.x line keeps this minimum. CI checks the core with and without optional features.

## License

This project is licensed under either of

* [Apache License, Version 2.0](https://www.apache.org/licenses/LICENSE-2.0)
* [MIT License](https://opensource.org/licenses/MIT)

at your option.
