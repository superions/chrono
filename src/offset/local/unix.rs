// Copyright 2012-2014 The Rust Project Developers. See the COPYRIGHT
// file at the top-level directory of this distribution and at
// http://rust-lang.org/COPYRIGHT.
//
// Licensed under the Apache License, Version 2.0 <LICENSE-APACHE or
// http://www.apache.org/licenses/LICENSE-2.0> or the MIT license
// <LICENSE-MIT or http://opensource.org/licenses/MIT>, at your
// option. This file may not be copied, modified, or distributed
// except according to those terms.

use std::os::unix::fs::MetadataExt;
use std::path::Path;
use std::{cell::RefCell, collections::hash_map, env, fs, hash::Hasher, time::SystemTime};

use super::tz_info::{TimeZone, resolve_tz_file_path};
use super::{FixedOffset, NaiveDateTime};
#[cfg(not(any(target_os = "android", target_env = "ohos")))]
use super::{MAX_TZIF_BYTES, is_safe_relative_tz_path, read_regular_file_bounded};
use crate::MappedLocalTime;

pub(super) fn offset_from_utc_datetime(utc: &NaiveDateTime) -> MappedLocalTime<FixedOffset> {
    offset(utc, false)
}

pub(super) fn offset_from_local_datetime(local: &NaiveDateTime) -> MappedLocalTime<FixedOffset> {
    offset(local, true)
}

fn offset(d: &NaiveDateTime, local: bool) -> MappedLocalTime<FixedOffset> {
    TZ_INFO.with(|maybe_cache| {
        maybe_cache.borrow_mut().get_or_insert_with(Cache::default).offset(*d, local)
    })
}

// we have to store the `Cache` in an option as it can't
// be initialized in a static context.
thread_local! {
    static TZ_INFO: RefCell<Option<Cache>> = Default::default();
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
struct FileStamp {
    dev: u64,
    ino: u64,
    size: u64,
    ctime: i64,
    ctime_nsec: i64,
    mtime: i64,
    mtime_nsec: i64,
}

impl FileStamp {
    fn from_metadata(meta: &fs::Metadata) -> Self {
        Self {
            dev: meta.dev(),
            ino: meta.ino(),
            size: meta.len(),
            ctime: meta.ctime(),
            ctime_nsec: meta.ctime_nsec(),
            mtime: meta.mtime(),
            mtime_nsec: meta.mtime_nsec(),
        }
    }
}

/// Metadata snapshot of both a path entry (`symlink_metadata`) and its target (`metadata`),
/// so in-place target updates behind a symlink and atomic replacements both invalidate caches.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
struct PathStamp {
    symlink: Option<FileStamp>,
    target: Option<FileStamp>,
}

impl PathStamp {
    fn inspect(path: &Path) -> Option<Self> {
        let symlink = fs::symlink_metadata(path).ok().map(|m| FileStamp::from_metadata(&m));
        let target = fs::metadata(path).ok().map(|m| FileStamp::from_metadata(&m));
        if symlink.is_none() && target.is_none() { None } else { Some(Self { symlink, target }) }
    }
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
enum Source {
    LocalTime { stamp: Option<PathStamp> },
    Environment { hash: u64, stamp: Option<PathStamp> },
}

impl Source {
    fn new(env_tz: Option<&str>) -> Source {
        match env_tz {
            Some(tz) => {
                let mut hasher = hash_map::DefaultHasher::new();
                hasher.write(tz.as_bytes());
                let hash = hasher.finish();
                let stamp = resolve_tz_file_path(tz).and_then(|p| PathStamp::inspect(&p));
                Source::Environment { hash, stamp }
            }
            None => Source::LocalTime { stamp: PathStamp::inspect(Path::new("/etc/localtime")) },
        }
    }

    fn is_out_of_date(&self, new: &Source) -> bool {
        match (self, new) {
            // Change from env to file or file to env: always reload.
            (Source::Environment { .. }, Source::LocalTime { .. })
            | (Source::LocalTime { .. }, Source::Environment { .. }) => true,
            // When `/etc/localtime` is absent, re-check fallback timezone periodically.
            (Source::LocalTime { stamp: None }, Source::LocalTime { stamp: None }) => true,
            // Reload if either the symlink itself or its target changed.
            (Source::LocalTime { stamp: old }, Source::LocalTime { stamp }) => old != stamp,
            // Reload if `TZ` value or the underlying TZif file/symlink target changed.
            (
                Source::Environment { hash: old_hash, stamp: old_stamp },
                Source::Environment { hash, stamp },
            ) => old_hash != hash || old_stamp != stamp,
        }
    }
}

struct Cache {
    zone: TimeZone,
    source: Source,
    last_checked: SystemTime,
}

#[cfg(target_os = "aix")]
const TZDB_LOCATION: &str = "/usr/share/lib/zoneinfo";

#[cfg(not(any(target_os = "android", target_os = "aix", target_env = "ohos")))]
const TZDB_LOCATION: &str = "/usr/share/zoneinfo";

fn fallback_timezone() -> Option<TimeZone> {
    let tz_name = iana_time_zone::get_timezone().ok()?;
    if tz_name.contains('\0') {
        return None;
    }
    #[cfg(not(any(target_os = "android", target_env = "ohos")))]
    let bytes = {
        let rel = Path::new(&tz_name);
        if rel.is_absolute() || !is_safe_relative_tz_path(rel) {
            return None;
        }
        read_regular_file_bounded(Path::new(TZDB_LOCATION).join(rel), MAX_TZIF_BYTES).ok()?
    };
    #[cfg(any(target_os = "android", target_env = "ohos"))]
    let bytes = crate::offset::local::tz_data::for_zone(&tz_name).ok()??;
    TimeZone::from_tz_data(&bytes).ok()
}

impl Default for Cache {
    fn default() -> Cache {
        let env_tz = env::var("TZ").ok();
        Cache::from_env(env_tz.as_deref())
    }
}

fn current_zone(var: Option<&str>) -> TimeZone {
    TimeZone::local(var).ok().or_else(fallback_timezone).unwrap_or_else(TimeZone::utc)
}

impl Cache {
    fn from_env(env_tz: Option<&str>) -> Cache {
        // default to UTC if no local timezone can be found
        Cache {
            last_checked: SystemTime::now(),
            source: Source::new(env_tz),
            zone: current_zone(env_tz),
        }
    }

    fn offset(&mut self, d: NaiveDateTime, local: bool) -> MappedLocalTime<FixedOffset> {
        self.offset_with(d, local, || env::var("TZ").ok())
    }

    fn offset_with(
        &mut self,
        d: NaiveDateTime,
        local: bool,
        get_env_tz: impl FnOnce() -> Option<String>,
    ) -> MappedLocalTime<FixedOffset> {
        let now = SystemTime::now();

        match now.duration_since(self.last_checked) {
            // If the cache has been around for less than a second then we reuse it
            // unconditionally. This is a reasonable tradeoff because the timezone
            // generally won't be changing _that_ often, but if the time zone does
            // change, it will reflect sufficiently quickly from an application
            // user's perspective.
            Ok(d) if d.as_secs() < 1 => (),
            Ok(_) | Err(_) => {
                let env_tz = get_env_tz();
                let env_ref = env_tz.as_deref();
                let new_source = Source::new(env_ref);

                if self.source.is_out_of_date(&new_source) {
                    self.zone = current_zone(env_ref);
                }

                self.last_checked = now;
                self.source = new_source;
            }
        }

        if !local {
            let offset = self
                .zone
                .find_local_time_type(d.and_utc().timestamp())
                .ok()
                .and_then(|ty| FixedOffset::east_opt(ty.offset()))
                .unwrap_or_else(|| FixedOffset::east_opt(0).unwrap());

            return MappedLocalTime::Single(offset);
        }

        match self.zone.find_local_time_type_from_local(d) {
            Ok(mapped) => mapped.and_then(|o| FixedOffset::east_opt(o.offset())),
            Err(_) => MappedLocalTime::None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::NaiveDate;
    use std::os::unix::fs::symlink;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::time::Duration;

    fn make_minimal_tzif(ut_offset: i32, name: &[u8]) -> Vec<u8> {
        let mut bytes = Vec::new();
        bytes.extend_from_slice(b"TZif");
        bytes.extend_from_slice(&[0; 16]);
        bytes.extend_from_slice(&0u32.to_be_bytes());
        bytes.extend_from_slice(&0u32.to_be_bytes());
        bytes.extend_from_slice(&0u32.to_be_bytes());
        bytes.extend_from_slice(&0u32.to_be_bytes());
        bytes.extend_from_slice(&1u32.to_be_bytes());
        bytes.extend_from_slice(&((name.len() + 1) as u32).to_be_bytes());
        bytes.extend_from_slice(&ut_offset.to_be_bytes());
        bytes.extend_from_slice(&[0, 0]);
        bytes.extend_from_slice(name);
        bytes.push(0);
        bytes
    }

    #[test]
    fn test_cache_reloads_when_tz_file_or_symlink_target_changes() {
        static COUNTER: AtomicUsize = AtomicUsize::new(0);
        let dir = env::temp_dir().join(format!(
            "chrono-unix-cache-{}-{}",
            std::process::id(),
            COUNTER.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir_all(&dir).unwrap();

        let target = dir.join("zone_target");
        let link = dir.join("zone_link");
        fs::write(&target, make_minimal_tzif(3600, b"TST")).unwrap();
        symlink(&target, &link).unwrap();

        let dt = NaiveDate::from_ymd_opt(2024, 6, 1).unwrap().and_hms_opt(12, 0, 0).unwrap();
        let tz_path = format!(":{}", link.display());
        let mut cache = Cache::from_env(Some(&tz_path));
        assert_eq!(
            cache.offset_with(dt, false, || Some(tz_path.clone())),
            MappedLocalTime::Single(FixedOffset::east_opt(3600).unwrap())
        );

        // Update the symlink target in place without touching the symlink itself.
        fs::write(&target, make_minimal_tzif(7200, b"TST2")).unwrap();
        cache.last_checked -= Duration::from_secs(2);
        assert_eq!(
            cache.offset_with(dt, false, || Some(tz_path.clone())),
            MappedLocalTime::Single(FixedOffset::east_opt(7200).unwrap())
        );

        // Atomically replace the target via rename (new inode).
        let replacement = dir.join("zone_replacement");
        fs::write(&replacement, make_minimal_tzif(-10_800, b"TST")).unwrap();
        fs::rename(&replacement, &target).unwrap();
        cache.last_checked -= Duration::from_secs(2);
        assert_eq!(
            cache.offset_with(dt, false, || Some(tz_path.clone())),
            MappedLocalTime::Single(FixedOffset::east_opt(-10_800).unwrap())
        );

        // Also check direct TZ=/path replacement (without leading ':').
        let direct_tz = target.to_string_lossy().into_owned();
        let mut direct_cache = Cache::from_env(Some(&direct_tz));
        assert_eq!(
            direct_cache.offset_with(dt, false, || Some(direct_tz.clone())),
            MappedLocalTime::Single(FixedOffset::east_opt(-10_800).unwrap())
        );
        let replacement2 = dir.join("zone_replacement_2");
        fs::write(&replacement2, make_minimal_tzif(14_400, b"TST")).unwrap();
        fs::rename(&replacement2, &target).unwrap();
        direct_cache.last_checked -= Duration::from_secs(2);
        assert_eq!(
            direct_cache.offset_with(dt, false, || Some(direct_tz.clone())),
            MappedLocalTime::Single(FixedOffset::east_opt(14_400).unwrap())
        );

        let _ = fs::remove_dir_all(&dir);
    }
}
