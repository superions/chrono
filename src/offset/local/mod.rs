// This is a part of Chrono.
// See README.md and LICENSE.txt for details.

//! The local (system) time zone.

#[cfg(any(windows, test))]
use std::cmp::Ordering;
#[cfg(unix)]
use std::fs::{self, File};
#[cfg(unix)]
use std::io::{self, Read};
#[cfg(unix)]
use std::path::{Component, Path};

use super::fixed::FixedOffset;
use super::{MappedLocalTime, TimeZone};
#[allow(deprecated)]
use crate::Date;
use crate::naive::{NaiveDate, NaiveDateTime, NaiveTime};
use crate::{DateTime, Utc};

#[cfg(unix)]
#[path = "unix.rs"]
mod inner;

#[cfg(windows)]
#[path = "windows.rs"]
mod inner;

#[cfg(all(windows, feature = "clock"))]
#[allow(
    non_snake_case,
    non_upper_case_globals,
    non_camel_case_types,
    dead_code,
    unreachable_pub,
    clippy::all,
    clippy::undocumented_unsafe_blocks
)]
mod win_bindings;

#[cfg(all(
    any(target_os = "android", target_env = "ohos", test, feature = "__internal_bench"),
    feature = "clock"
))]
pub(crate) mod tz_data;

#[cfg(all(
    not(unix),
    not(windows),
    not(all(
        target_family = "wasm",
        feature = "wasmbind",
        not(any(target_os = "emscripten", target_os = "wasi"))
    ))
))]
mod inner {
    use crate::{FixedOffset, MappedLocalTime, NaiveDateTime};

    pub(super) fn offset_from_utc_datetime(
        _utc_time: &NaiveDateTime,
    ) -> MappedLocalTime<FixedOffset> {
        MappedLocalTime::Single(FixedOffset::east_opt(0).unwrap())
    }

    pub(super) fn offset_from_local_datetime(
        _local_time: &NaiveDateTime,
    ) -> MappedLocalTime<FixedOffset> {
        MappedLocalTime::Single(FixedOffset::east_opt(0).unwrap())
    }
}

#[cfg(all(
    target_family = "wasm",
    feature = "wasmbind",
    not(any(target_os = "emscripten", target_os = "wasi", target_os = "linux"))
))]
mod inner {
    use crate::{Datelike, FixedOffset, MappedLocalTime, NaiveDateTime, Timelike};

    fn offset_from_js_minutes(offset_minutes: f64) -> FixedOffset {
        if offset_minutes.is_finite() {
            let truncated = offset_minutes.trunc();
            if truncated >= i32::MIN as f64
                && truncated <= i32::MAX as f64
                && let Some(offset) =
                    (truncated as i32).checked_mul(60).and_then(FixedOffset::west_opt)
            {
                return offset;
            }
        }
        FixedOffset::east_opt(0).unwrap()
    }

    pub(super) fn offset_from_utc_datetime(utc: &NaiveDateTime) -> MappedLocalTime<FixedOffset> {
        let offset = js_sys::Date::from(utc.and_utc()).get_timezone_offset();
        MappedLocalTime::Single(offset_from_js_minutes(offset))
    }

    pub(super) fn offset_from_local_datetime(
        local: &NaiveDateTime,
    ) -> MappedLocalTime<FixedOffset> {
        let mut year = local.year();
        if year < 100 {
            // The API in `js_sys` does not let us create a `Date` with negative years.
            // And values for years from `0` to `99` map to the years `1900` to `1999`.
            // Shift the value by a multiple of 400 years until it is `>= 100`.
            let shift_cycles = (year - 100).div_euclid(400);
            year -= shift_cycles * 400;
        }
        let js_date = js_sys::Date::new_with_year_month_day_hr_min_sec(
            year as u32,
            local.month0() as i32,
            local.day() as i32,
            local.hour() as i32,
            local.minute() as i32,
            local.second() as i32,
            // ignore milliseconds, our representation of leap seconds may be problematic
        );
        let offset = js_date.get_timezone_offset();
        // We always get a result, even if this time does not exist or is ambiguous.
        MappedLocalTime::Single(offset_from_js_minutes(offset))
    }
}

#[cfg(unix)]
pub(crate) mod tz_info;

/// Maximum size in bytes read from a TZif file or a single `tzdata` index/entry region (1 MiB).
#[cfg(any(unix, test, feature = "__internal_bench"))]
pub(super) const MAX_TZIF_BYTES: usize = 1024 * 1024;

#[cfg(unix)]
const fn o_nonblock_flag() -> Option<i32> {
    #[cfg(any(
        target_os = "macos",
        target_os = "ios",
        target_os = "tvos",
        target_os = "watchos",
        target_os = "freebsd",
        target_os = "openbsd",
        target_os = "netbsd",
        target_os = "dragonfly",
        target_os = "aix",
    ))]
    {
        Some(0x4)
    }
    #[cfg(all(
        any(
            target_os = "linux",
            target_os = "android",
            target_os = "emscripten",
            target_os = "l4re"
        ),
        any(target_arch = "mips", target_arch = "mips64")
    ))]
    {
        Some(0x80)
    }
    #[cfg(all(
        any(
            target_os = "linux",
            target_os = "android",
            target_os = "emscripten",
            target_os = "l4re"
        ),
        any(target_arch = "sparc", target_arch = "sparc64")
    ))]
    {
        Some(0x4000)
    }
    #[cfg(all(
        any(
            target_os = "linux",
            target_os = "android",
            target_os = "emscripten",
            target_os = "l4re"
        ),
        not(any(
            target_arch = "mips",
            target_arch = "mips64",
            target_arch = "sparc",
            target_arch = "sparc64",
        ))
    ))]
    {
        Some(0x800)
    }
    #[cfg(any(
        target_os = "solaris",
        target_os = "illumos",
        target_os = "haiku",
        target_os = "nto"
    ))]
    {
        Some(0x80)
    }
    #[cfg(target_os = "hurd")]
    {
        Some(0x8)
    }
    #[cfg(target_os = "redox")]
    {
        Some(0x0004_0000)
    }
    #[cfg(target_os = "vxworks")]
    {
        Some(0x4000)
    }
    #[cfg(target_os = "fuchsia")]
    {
        Some(0x10)
    }
    #[cfg(not(any(
        target_os = "macos",
        target_os = "ios",
        target_os = "tvos",
        target_os = "watchos",
        target_os = "freebsd",
        target_os = "openbsd",
        target_os = "netbsd",
        target_os = "dragonfly",
        target_os = "aix",
        target_os = "linux",
        target_os = "android",
        target_os = "emscripten",
        target_os = "l4re",
        target_os = "solaris",
        target_os = "illumos",
        target_os = "haiku",
        target_os = "nto",
        target_os = "hurd",
        target_os = "redox",
        target_os = "vxworks",
        target_os = "fuchsia",
    )))]
    {
        None
    }
}

/// Returns `true` if `path` is a non-empty relative path containing no `..`, root/prefix,
/// or embedded NUL byte.
#[cfg(unix)]
pub(super) fn is_safe_relative_tz_path(path: &Path) -> bool {
    let raw = path.as_os_str().as_encoded_bytes();
    if raw.is_empty() || raw.contains(&0) {
        return false;
    }
    let mut has_normal = false;
    for comp in path.components() {
        match comp {
            Component::Normal(_) => has_normal = true,
            Component::CurDir => {}
            Component::ParentDir | Component::RootDir | Component::Prefix(_) => return false,
        }
    }
    has_normal
}

/// Open a regular file without blocking on FIFOs or special device nodes.
#[cfg(unix)]
pub(super) fn open_regular_file(path: impl AsRef<Path>) -> io::Result<File> {
    use std::os::unix::fs::OpenOptionsExt;

    let path = path.as_ref();
    if path.as_os_str().as_encoded_bytes().contains(&0) {
        return Err(io::Error::new(io::ErrorKind::InvalidInput, "path contains NUL byte"));
    }

    let mut opts = fs::OpenOptions::new();
    opts.read(true);
    if let Some(flag) = o_nonblock_flag() {
        opts.custom_flags(flag);
    } else if !fs::metadata(path)?.is_file() {
        return Err(io::Error::new(io::ErrorKind::InvalidInput, "not a regular file"));
    }

    let file = opts.open(path)?;
    if !file.metadata()?.is_file() {
        return Err(io::Error::new(io::ErrorKind::InvalidInput, "not a regular file"));
    }
    Ok(file)
}

/// Read an already-opened regular file up to `max_bytes`, failing if larger or non-regular.
#[cfg(unix)]
pub(super) fn read_bounded(file: &mut File, max_bytes: usize) -> io::Result<Vec<u8>> {
    let metadata = file.metadata()?;
    if !metadata.is_file() {
        return Err(io::Error::new(io::ErrorKind::InvalidInput, "not a regular file"));
    }
    if metadata.len() > max_bytes as u64 {
        return Err(io::Error::new(io::ErrorKind::InvalidData, "timezone file exceeds size limit"));
    }
    let mut bytes = Vec::with_capacity((metadata.len() as usize).min(max_bytes));
    file.take(max_bytes as u64 + 1).read_to_end(&mut bytes)?;
    if bytes.len() > max_bytes {
        return Err(io::Error::new(io::ErrorKind::InvalidData, "timezone file exceeds size limit"));
    }
    Ok(bytes)
}

/// Open and read a regular timezone file up to `max_bytes`.
#[cfg(unix)]
pub(super) fn read_regular_file_bounded(
    path: impl AsRef<Path>,
    max_bytes: usize,
) -> io::Result<Vec<u8>> {
    let mut file = open_regular_file(path)?;
    read_bounded(&mut file, max_bytes)
}

/// The local timescale.
///
/// Using the [`TimeZone`](./trait.TimeZone.html) methods
/// on the Local struct is the preferred way to construct `DateTime<Local>`
/// instances.
///
/// # Example
///
/// ```
/// use chrono::{DateTime, Local, TimeZone};
///
/// let dt1: DateTime<Local> = Local::now();
/// let dt2: DateTime<Local> = Local.timestamp_opt(0, 0).unwrap();
/// assert!(dt1 >= dt2);
/// ```
#[derive(Copy, Clone, Debug)]
#[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub struct Local;

impl Local {
    /// Returns a `Date` which corresponds to the current date.
    #[deprecated(since = "0.4.23", note = "use `Local::now()` instead")]
    #[allow(deprecated)]
    #[must_use]
    pub fn today() -> Date<Local> {
        Local::now().date()
    }

    /// Returns a `DateTime<Local>` which corresponds to the current date, time and offset from
    /// UTC.
    ///
    /// See also the similar [`Utc::now()`] which returns `DateTime<Utc>`, i.e. without the local
    /// offset.
    ///
    /// # Example
    ///
    /// ```
    /// # #![allow(unused_variables)]
    /// # use chrono::{DateTime, FixedOffset, Local};
    /// // Current local time
    /// let now = Local::now();
    ///
    /// // Current local date
    /// let today = now.date_naive();
    ///
    /// // Current local time, converted to `DateTime<FixedOffset>`
    /// let now_fixed_offset = Local::now().fixed_offset();
    /// // or
    /// let now_fixed_offset: DateTime<FixedOffset> = Local::now().into();
    ///
    /// // Current time in some timezone (let's use +05:00)
    /// // Note that it is usually more efficient to use `Utc::now` for this use case.
    /// let offset = FixedOffset::east_opt(5 * 60 * 60).unwrap();
    /// let now_with_offset = Local::now().with_timezone(&offset);
    /// ```
    pub fn now() -> DateTime<Local> {
        Utc::now().with_timezone(&Local)
    }
}

impl TimeZone for Local {
    type Offset = FixedOffset;

    fn from_offset(_offset: &FixedOffset) -> Local {
        Local
    }

    #[allow(deprecated)]
    fn offset_from_local_date(&self, local: &NaiveDate) -> MappedLocalTime<FixedOffset> {
        // Get the offset at local midnight.
        self.offset_from_local_datetime(&local.and_time(NaiveTime::MIN))
    }

    fn offset_from_local_datetime(&self, local: &NaiveDateTime) -> MappedLocalTime<FixedOffset> {
        inner::offset_from_local_datetime(local)
    }

    #[allow(deprecated)]
    fn offset_from_utc_date(&self, utc: &NaiveDate) -> FixedOffset {
        // Get the offset at midnight.
        self.offset_from_utc_datetime(&utc.and_time(NaiveTime::MIN))
    }

    fn offset_from_utc_datetime(&self, utc: &NaiveDateTime) -> FixedOffset {
        inner::offset_from_utc_datetime(utc)
            .single()
            .unwrap_or_else(|| FixedOffset::east_opt(0).unwrap())
    }
}

#[cfg(any(windows, test))]
#[derive(Copy, Clone, Eq, PartialEq)]
struct Transition {
    transition_utc: NaiveDateTime,
    offset_before: FixedOffset,
    offset_after: FixedOffset,
}

#[cfg(any(windows, test))]
impl Transition {
    fn new(
        transition_local: NaiveDateTime,
        offset_before: FixedOffset,
        offset_after: FixedOffset,
    ) -> Transition {
        // It is no problem if the transition time in UTC falls a couple of hours inside the buffer
        // space around the `NaiveDateTime` range (although it is very theoretical to have a
        // transition at midnight around `NaiveDate::(MIN|MAX)`.
        let transition_utc = transition_local.overflowing_sub_offset(offset_before);
        Transition { transition_utc, offset_before, offset_after }
    }
}

#[cfg(any(windows, test))]
impl PartialOrd for Transition {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

#[cfg(any(windows, test))]
impl Ord for Transition {
    fn cmp(&self, other: &Self) -> Ordering {
        self.transition_utc.cmp(&other.transition_utc)
    }
}

#[cfg(any(windows, test))]
#[derive(Copy, Clone)]
struct WindowsTzInfo {
    std_offset: FixedOffset,
    dst_offset: FixedOffset,
    std_transition: Option<NaiveDateTime>,
    dst_transition: Option<NaiveDateTime>,
}

#[cfg(any(windows, test))]
impl WindowsTzInfo {
    fn push_transitions(&self, out: &mut Vec<Transition>) -> bool {
        match (self.std_transition, self.dst_transition) {
            (Some(std_t), Some(dst_t)) => {
                let std_tr = Transition::new(std_t, self.dst_offset, self.std_offset);
                let dst_tr = Transition::new(dst_t, self.std_offset, self.dst_offset);
                if std_tr == dst_tr {
                    return false;
                }
                out.push(std_tr);
                out.push(dst_tr);
            }
            (Some(std_t), None) => {
                out.push(Transition::new(std_t, self.dst_offset, self.std_offset));
            }
            (None, Some(dst_t)) => {
                out.push(Transition::new(dst_t, self.std_offset, self.dst_offset));
            }
            (None, None) => {}
        }
        true
    }
}

/// Collect sorted transitions for `dt`'s year, including any transition from a neighboring year
/// that falls close enough to Dec 31 / Jan 1 to affect `dt` across the year boundary.
#[cfg(any(windows, test))]
fn collect_windows_transitions(
    dt: NaiveDateTime,
    for_year: impl Fn(i32) -> Option<WindowsTzInfo>,
) -> Option<(FixedOffset, Vec<Transition>)> {
    use crate::Datelike;

    let year = dt.year();
    let tz_info = for_year(year)?;
    let mut transitions = Vec::with_capacity(4);
    if !tz_info.push_transitions(&mut transitions) {
        return Some((tz_info.std_offset, Vec::new()));
    }

    // Only query a neighboring year when `dt` is within 2 days of a year boundary,
    // and only merge transitions from that neighbor that lie near the boundary.
    if dt.month() == 1 && dt.day() <= 2 && year > NaiveDate::MIN.year() {
        if let Some(prev) = for_year(year - 1) {
            let mut prev_tr = Vec::with_capacity(2);
            if prev.push_transitions(&mut prev_tr) {
                let cutoff =
                    NaiveDate::from_ymd_opt(year - 1, 12, 30).unwrap().and_time(NaiveTime::MIN);
                transitions.extend(prev_tr.into_iter().filter(|t| t.transition_utc >= cutoff));
            }
        }
    } else if dt.month() == 12
        && dt.day() >= 30
        && year < NaiveDate::MAX.year()
        && let Some(next) = for_year(year + 1)
    {
        let mut next_tr = Vec::with_capacity(2);
        if next.push_transitions(&mut next_tr) {
            let cutoff = NaiveDate::from_ymd_opt(year + 1, 1, 3).unwrap().and_time(NaiveTime::MIN);
            transitions.extend(next_tr.into_iter().filter(|t| t.transition_utc < cutoff));
        }
    }

    transitions.sort();
    Some((tz_info.std_offset, transitions))
}

#[cfg(any(windows, test))]
fn lookup_utc_with_windows_tz(
    utc: NaiveDateTime,
    for_year: impl Fn(i32) -> Option<WindowsTzInfo>,
) -> MappedLocalTime<FixedOffset> {
    let Some((std_offset, transitions)) = collect_windows_transitions(utc, for_year) else {
        return MappedLocalTime::Single(FixedOffset::east_opt(0).unwrap());
    };
    if transitions.is_empty() {
        return MappedLocalTime::Single(std_offset);
    }
    for t in &transitions {
        if utc < t.transition_utc {
            return MappedLocalTime::Single(t.offset_before);
        }
    }
    MappedLocalTime::Single(transitions.last().unwrap().offset_after)
}

#[cfg(any(windows, test))]
fn lookup_local_with_windows_tz(
    local: NaiveDateTime,
    for_year: impl Fn(i32) -> Option<WindowsTzInfo>,
) -> MappedLocalTime<FixedOffset> {
    let Some((std_offset, transitions)) = collect_windows_transitions(local, for_year) else {
        return MappedLocalTime::None;
    };
    if transitions.is_empty() {
        return MappedLocalTime::Single(std_offset);
    }
    lookup_with_dst_transitions(&transitions, local)
}

// Find the offsets for a local time given Windows transition data.
// `transitions` must be sorted.
#[cfg(any(windows, test))]
fn lookup_with_dst_transitions(
    transitions: &[Transition],
    dt: NaiveDateTime,
) -> MappedLocalTime<FixedOffset> {
    for t in transitions.iter() {
        // The new offset applies from the instant of the transition. The corresponding
        // gap or fold includes the earlier wall time and excludes the later one.
        let (offset_min, offset_max) =
            match t.offset_after.local_minus_utc() > t.offset_before.local_minus_utc() {
                true => (t.offset_before, t.offset_after),
                false => (t.offset_after, t.offset_before),
            };
        let wall_earliest = t.transition_utc.overflowing_add_offset(offset_min);
        let wall_latest = t.transition_utc.overflowing_add_offset(offset_max);

        if dt < wall_earliest {
            return MappedLocalTime::Single(t.offset_before);
        }
        if dt < wall_latest {
            return if t.offset_after == offset_max {
                MappedLocalTime::None
            } else {
                MappedLocalTime::Ambiguous(t.offset_before, t.offset_after)
            };
        }
    }
    MappedLocalTime::Single(transitions.last().unwrap().offset_after)
}

#[cfg(test)]
mod tests {
    use super::Local;
    use crate::offset::TimeZone;
    #[cfg(windows)]
    use crate::offset::local::{Transition, lookup_with_dst_transitions};
    use crate::{Datelike, Days, Utc};
    #[cfg(windows)]
    use crate::{FixedOffset, MappedLocalTime, NaiveDate, NaiveDateTime};

    #[test]
    fn verify_correct_offsets() {
        let now = Local::now();
        let from_local = Local.from_local_datetime(&now.naive_local()).unwrap();
        let from_utc = Local.from_utc_datetime(&now.naive_utc());

        assert_eq!(now.offset().local_minus_utc(), from_local.offset().local_minus_utc());
        assert_eq!(now.offset().local_minus_utc(), from_utc.offset().local_minus_utc());

        assert_eq!(now, from_local);
        assert_eq!(now, from_utc);
    }

    #[test]
    fn verify_correct_offsets_distant_past() {
        let distant_past = Local::now() - Days::new(365 * 500);
        let from_local = Local.from_local_datetime(&distant_past.naive_local()).unwrap();
        let from_utc = Local.from_utc_datetime(&distant_past.naive_utc());

        assert_eq!(distant_past.offset().local_minus_utc(), from_local.offset().local_minus_utc());
        assert_eq!(distant_past.offset().local_minus_utc(), from_utc.offset().local_minus_utc());

        assert_eq!(distant_past, from_local);
        assert_eq!(distant_past, from_utc);
    }

    #[test]
    fn verify_correct_offsets_distant_future() {
        let distant_future = Local::now() + Days::new(365 * 35000);
        let from_local = Local.from_local_datetime(&distant_future.naive_local()).unwrap();
        let from_utc = Local.from_utc_datetime(&distant_future.naive_utc());

        assert_eq!(
            distant_future.offset().local_minus_utc(),
            from_local.offset().local_minus_utc()
        );
        assert_eq!(distant_future.offset().local_minus_utc(), from_utc.offset().local_minus_utc());

        assert_eq!(distant_future, from_local);
        assert_eq!(distant_future, from_utc);
    }

    #[test]
    fn test_local_date_sanity_check() {
        // issue #27
        assert_eq!(Local.with_ymd_and_hms(2999, 12, 28, 0, 0, 0).unwrap().day(), 28);
    }

    #[test]
    fn test_leap_second() {
        // issue #123
        let today = Utc::now().date_naive();

        if let Some(dt) = today.and_hms_milli_opt(15, 2, 59, 1000) {
            let timestr = dt.time().to_string();
            // the OS API may or may not support the leap second,
            // but there are only two sensible options.
            assert!(
                timestr == "15:02:60" || timestr == "15:03:00",
                "unexpected timestr {timestr:?}"
            );
        }

        if let Some(dt) = today.and_hms_milli_opt(15, 2, 3, 1234) {
            let timestr = dt.time().to_string();
            assert!(
                timestr == "15:02:03.234" || timestr == "15:02:04.234",
                "unexpected timestr {timestr:?}"
            );
        }
    }

    #[test]
    #[cfg(windows)]
    fn test_lookup_with_dst_transitions() {
        let ymdhms = |y, m, d, h, n, s| {
            NaiveDate::from_ymd_opt(y, m, d).unwrap().and_hms_opt(h, n, s).unwrap()
        };

        #[track_caller]
        #[allow(clippy::too_many_arguments)]
        fn compare_lookup(
            transitions: &[Transition],
            y: i32,
            m: u32,
            d: u32,
            h: u32,
            n: u32,
            s: u32,
            result: MappedLocalTime<FixedOffset>,
        ) {
            let dt = NaiveDate::from_ymd_opt(y, m, d).unwrap().and_hms_opt(h, n, s).unwrap();
            assert_eq!(lookup_with_dst_transitions(transitions, dt), result);
        }

        // dst transition before std transition
        // dst offset > std offset
        let std = FixedOffset::east_opt(3 * 60 * 60).unwrap();
        let dst = FixedOffset::east_opt(4 * 60 * 60).unwrap();
        let transitions = [
            Transition::new(ymdhms(2023, 3, 26, 2, 0, 0), std, dst),
            Transition::new(ymdhms(2023, 10, 29, 3, 0, 0), dst, std),
        ];
        compare_lookup(&transitions, 2023, 3, 26, 1, 0, 0, MappedLocalTime::Single(std));
        compare_lookup(&transitions, 2023, 3, 26, 2, 0, 0, MappedLocalTime::None);
        compare_lookup(&transitions, 2023, 3, 26, 2, 30, 0, MappedLocalTime::None);
        compare_lookup(&transitions, 2023, 3, 26, 3, 0, 0, MappedLocalTime::Single(dst));
        compare_lookup(&transitions, 2023, 3, 26, 4, 0, 0, MappedLocalTime::Single(dst));

        compare_lookup(&transitions, 2023, 10, 29, 1, 0, 0, MappedLocalTime::Single(dst));
        compare_lookup(&transitions, 2023, 10, 29, 2, 0, 0, MappedLocalTime::Ambiguous(dst, std));
        compare_lookup(&transitions, 2023, 10, 29, 2, 30, 0, MappedLocalTime::Ambiguous(dst, std));
        compare_lookup(&transitions, 2023, 10, 29, 3, 0, 0, MappedLocalTime::Single(std));
        compare_lookup(&transitions, 2023, 10, 29, 4, 0, 0, MappedLocalTime::Single(std));

        // std transition before dst transition
        // dst offset > std offset
        let std = FixedOffset::east_opt(-5 * 60 * 60).unwrap();
        let dst = FixedOffset::east_opt(-4 * 60 * 60).unwrap();
        let transitions = [
            Transition::new(ymdhms(2023, 3, 24, 3, 0, 0), dst, std),
            Transition::new(ymdhms(2023, 10, 27, 2, 0, 0), std, dst),
        ];
        compare_lookup(&transitions, 2023, 3, 24, 1, 0, 0, MappedLocalTime::Single(dst));
        compare_lookup(&transitions, 2023, 3, 24, 2, 0, 0, MappedLocalTime::Ambiguous(dst, std));
        compare_lookup(&transitions, 2023, 3, 24, 2, 30, 0, MappedLocalTime::Ambiguous(dst, std));
        compare_lookup(&transitions, 2023, 3, 24, 3, 0, 0, MappedLocalTime::Single(std));
        compare_lookup(&transitions, 2023, 3, 24, 4, 0, 0, MappedLocalTime::Single(std));

        compare_lookup(&transitions, 2023, 10, 27, 1, 0, 0, MappedLocalTime::Single(std));
        compare_lookup(&transitions, 2023, 10, 27, 2, 0, 0, MappedLocalTime::None);
        compare_lookup(&transitions, 2023, 10, 27, 2, 30, 0, MappedLocalTime::None);
        compare_lookup(&transitions, 2023, 10, 27, 3, 0, 0, MappedLocalTime::Single(dst));
        compare_lookup(&transitions, 2023, 10, 27, 4, 0, 0, MappedLocalTime::Single(dst));

        // dst transition before std transition
        // dst offset < std offset
        let std = FixedOffset::east_opt(3 * 60 * 60).unwrap();
        let dst = FixedOffset::east_opt((2 * 60 + 30) * 60).unwrap();
        let transitions = [
            Transition::new(ymdhms(2023, 3, 26, 2, 30, 0), std, dst),
            Transition::new(ymdhms(2023, 10, 29, 2, 0, 0), dst, std),
        ];
        compare_lookup(&transitions, 2023, 3, 26, 1, 0, 0, MappedLocalTime::Single(std));
        compare_lookup(&transitions, 2023, 3, 26, 2, 0, 0, MappedLocalTime::Ambiguous(std, dst));
        compare_lookup(&transitions, 2023, 3, 26, 2, 15, 0, MappedLocalTime::Ambiguous(std, dst));
        compare_lookup(&transitions, 2023, 3, 26, 2, 30, 0, MappedLocalTime::Single(dst));
        compare_lookup(&transitions, 2023, 3, 26, 3, 0, 0, MappedLocalTime::Single(dst));

        compare_lookup(&transitions, 2023, 10, 29, 1, 0, 0, MappedLocalTime::Single(dst));
        compare_lookup(&transitions, 2023, 10, 29, 2, 0, 0, MappedLocalTime::None);
        compare_lookup(&transitions, 2023, 10, 29, 2, 15, 0, MappedLocalTime::None);
        compare_lookup(&transitions, 2023, 10, 29, 2, 30, 0, MappedLocalTime::Single(std));
        compare_lookup(&transitions, 2023, 10, 29, 3, 0, 0, MappedLocalTime::Single(std));

        // std transition before dst transition
        // dst offset < std offset
        let std = FixedOffset::east_opt(-(4 * 60 + 30) * 60).unwrap();
        let dst = FixedOffset::east_opt(-5 * 60 * 60).unwrap();
        let transitions = [
            Transition::new(ymdhms(2023, 3, 24, 2, 0, 0), dst, std),
            Transition::new(ymdhms(2023, 10, 27, 2, 30, 0), std, dst),
        ];
        compare_lookup(&transitions, 2023, 3, 24, 1, 0, 0, MappedLocalTime::Single(dst));
        compare_lookup(&transitions, 2023, 3, 24, 2, 0, 0, MappedLocalTime::None);
        compare_lookup(&transitions, 2023, 3, 24, 2, 15, 0, MappedLocalTime::None);
        compare_lookup(&transitions, 2023, 3, 24, 2, 30, 0, MappedLocalTime::Single(std));
        compare_lookup(&transitions, 2023, 3, 24, 3, 0, 0, MappedLocalTime::Single(std));

        compare_lookup(&transitions, 2023, 10, 27, 1, 0, 0, MappedLocalTime::Single(std));
        compare_lookup(&transitions, 2023, 10, 27, 2, 0, 0, MappedLocalTime::Ambiguous(std, dst));
        compare_lookup(&transitions, 2023, 10, 27, 2, 15, 0, MappedLocalTime::Ambiguous(std, dst));
        compare_lookup(&transitions, 2023, 10, 27, 2, 30, 0, MappedLocalTime::Single(dst));
        compare_lookup(&transitions, 2023, 10, 27, 3, 0, 0, MappedLocalTime::Single(dst));

        // offset stays the same
        let std = FixedOffset::east_opt(3 * 60 * 60).unwrap();
        let transitions = [
            Transition::new(ymdhms(2023, 3, 26, 2, 0, 0), std, std),
            Transition::new(ymdhms(2023, 10, 29, 3, 0, 0), std, std),
        ];
        compare_lookup(&transitions, 2023, 3, 26, 2, 0, 0, MappedLocalTime::Single(std));
        compare_lookup(&transitions, 2023, 10, 29, 3, 0, 0, MappedLocalTime::Single(std));

        // single transition
        let std = FixedOffset::east_opt(3 * 60 * 60).unwrap();
        let dst = FixedOffset::east_opt(4 * 60 * 60).unwrap();
        let transitions = [Transition::new(ymdhms(2023, 3, 26, 2, 0, 0), std, dst)];
        compare_lookup(&transitions, 2023, 3, 26, 1, 0, 0, MappedLocalTime::Single(std));
        compare_lookup(&transitions, 2023, 3, 26, 2, 0, 0, MappedLocalTime::None);
        compare_lookup(&transitions, 2023, 3, 26, 2, 30, 0, MappedLocalTime::None);
        compare_lookup(&transitions, 2023, 3, 26, 3, 0, 0, MappedLocalTime::Single(dst));
        compare_lookup(&transitions, 2023, 3, 26, 4, 0, 0, MappedLocalTime::Single(dst));
    }

    #[test]
    #[cfg(windows)]
    fn test_transition_endpoints() {
        use crate::LocalResult::{Ambiguous, None, Single};
        let lower = NaiveDate::from_ymd_opt(2026, 3, 29).unwrap().and_hms_opt(2, 0, 0).unwrap();
        let upper = lower + crate::TimeDelta::hours(1);
        let ns = crate::TimeDelta::nanoseconds(1);
        let std = FixedOffset::east_opt(3600).unwrap();
        let dst = FixedOffset::east_opt(7200).unwrap();
        let gap = [Transition::new(lower, std, dst)];
        let fold = [Transition::new(upper, dst, std)];
        for (dt, forward, backward) in [
            (lower - ns, Single(std), Single(dst)),
            (lower, None, Ambiguous(dst, std)),
            (lower + ns, None, Ambiguous(dst, std)),
            (upper - ns, None, Ambiguous(dst, std)),
            (upper, Single(dst), Single(std)),
            (upper + ns, Single(dst), Single(std)),
        ] {
            for (transitions, expected) in [(&gap, forward), (&fold, backward)] {
                let result = lookup_with_dst_transitions(transitions, dt);
                assert_eq!(result, expected);
                let transition = transitions[0];
                for offset in [result.earliest(), result.latest()].into_iter().flatten() {
                    let utc = dt - offset;
                    let actual = if utc < transition.transition_utc {
                        transition.offset_before
                    } else {
                        transition.offset_after
                    };
                    assert_eq!(utc + actual, dt);
                }
            }
        }
    }

    #[test]
    #[cfg(windows)]
    fn test_lookup_with_dst_transitions_limits() {
        // Transition beyond UTC year end doesn't panic in year of `NaiveDate::MAX`
        let std = FixedOffset::east_opt(3 * 60 * 60).unwrap();
        let dst = FixedOffset::east_opt(4 * 60 * 60).unwrap();
        let transitions = [
            Transition::new(NaiveDateTime::MAX.with_month(7).unwrap(), std, dst),
            Transition::new(NaiveDateTime::MAX, dst, std),
        ];
        assert_eq!(
            lookup_with_dst_transitions(&transitions, NaiveDateTime::MAX.with_month(3).unwrap()),
            MappedLocalTime::Single(std)
        );
        assert_eq!(
            lookup_with_dst_transitions(&transitions, NaiveDateTime::MAX.with_month(8).unwrap()),
            MappedLocalTime::Single(dst)
        );
        // Doesn't panic with `NaiveDateTime::MAX` as argument (which would be out of range when
        // converted to UTC).
        assert_eq!(
            lookup_with_dst_transitions(&transitions, NaiveDateTime::MAX),
            MappedLocalTime::Single(std)
        );

        // Transition before UTC year end doesn't panic in year of `NaiveDate::MIN`
        let std = FixedOffset::west_opt(3 * 60 * 60).unwrap();
        let dst = FixedOffset::west_opt(4 * 60 * 60).unwrap();
        let transitions = [
            Transition::new(NaiveDateTime::MIN, std, dst),
            Transition::new(NaiveDateTime::MIN.with_month(6).unwrap(), dst, std),
        ];
        assert_eq!(
            lookup_with_dst_transitions(&transitions, NaiveDateTime::MIN.with_month(3).unwrap()),
            MappedLocalTime::Single(dst)
        );
        assert_eq!(
            lookup_with_dst_transitions(&transitions, NaiveDateTime::MIN.with_month(8).unwrap()),
            MappedLocalTime::Single(std)
        );
        // Doesn't panic with `NaiveDateTime::MIN` as argument (which would be out of range when
        // converted to UTC).
        assert_eq!(
            lookup_with_dst_transitions(&transitions, NaiveDateTime::MIN),
            MappedLocalTime::Single(dst)
        );
    }

    #[test]
    fn test_windows_year_boundary_dst_transitions() {
        use super::{WindowsTzInfo, lookup_local_with_windows_tz, lookup_utc_with_windows_tz};
        use crate::{FixedOffset, MappedLocalTime, NaiveDate};

        let ymdhms = |y, m, d, h, n, s| {
            NaiveDate::from_ymd_opt(y, m, d).unwrap().and_hms_opt(h, n, s).unwrap()
        };

        // Case 1: Fall-back (fold) at Jan 1 00:30 local (+03:00 -> +02:00) spills into Dec 31 23:30..24:00.
        let std_off = FixedOffset::east_opt(2 * 3600).unwrap();
        let dst_off = FixedOffset::east_opt(3 * 3600).unwrap();
        let fold_tz = |year| {
            Some(WindowsTzInfo {
                std_offset: std_off,
                dst_offset: dst_off,
                std_transition: Some(ymdhms(year, 1, 1, 0, 30, 0)),
                dst_transition: Some(ymdhms(year, 3, 31, 2, 0, 0)),
            })
        };
        // Local 2024-12-31 23:45 is inside the fold caused by 2025-01-01 00:30 transition.
        assert_eq!(
            lookup_local_with_windows_tz(ymdhms(2024, 12, 31, 23, 45, 0), fold_tz),
            MappedLocalTime::Ambiguous(dst_off, std_off)
        );
        // UTC 2024-12-31 21:00 is before 2025's transition (21:30 UTC) -> +03:00.
        assert_eq!(
            lookup_utc_with_windows_tz(ymdhms(2024, 12, 31, 21, 0, 0), fold_tz),
            MappedLocalTime::Single(dst_off)
        );
        // UTC 2024-12-31 22:00 is after 2025's transition (21:30 UTC) -> +02:00.
        assert_eq!(
            lookup_utc_with_windows_tz(ymdhms(2024, 12, 31, 22, 0, 0), fold_tz),
            MappedLocalTime::Single(std_off)
        );

        // Case 2: Spring-forward (gap) at Dec 31 23:30 local (-02:00 -> -01:00) spills into Jan 1 00:00..00:30.
        let std_w = FixedOffset::west_opt(2 * 3600).unwrap();
        let dst_w = FixedOffset::west_opt(3600).unwrap();
        let gap_tz = |year| {
            Some(WindowsTzInfo {
                std_offset: std_w,
                dst_offset: dst_w,
                std_transition: Some(ymdhms(year, 6, 1, 2, 0, 0)),
                dst_transition: Some(ymdhms(year, 12, 31, 23, 30, 0)),
            })
        };
        // Local 2025-01-01 00:15 falls in the gap started at 2024-12-31 23:30.
        assert_eq!(
            lookup_local_with_windows_tz(ymdhms(2025, 1, 1, 0, 15, 0), gap_tz),
            MappedLocalTime::None
        );
        // UTC 2025-01-01 01:00 is before 2024's transition (2025-01-01 01:30 UTC) -> -02:00.
        assert_eq!(
            lookup_utc_with_windows_tz(ymdhms(2025, 1, 1, 1, 0, 0), gap_tz),
            MappedLocalTime::Single(std_w)
        );
        // UTC 2025-01-01 02:00 is after 2024's transition (2025-01-01 01:30 UTC) -> -01:00.
        assert_eq!(
            lookup_utc_with_windows_tz(ymdhms(2025, 1, 1, 2, 0, 0), gap_tz),
            MappedLocalTime::Single(dst_w)
        );
    }
}
