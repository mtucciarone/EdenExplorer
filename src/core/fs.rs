use chrono::{DateTime, Local, TimeZone, Utc};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

pub const WATCH_DEBOUNCE: std::time::Duration = std::time::Duration::from_millis(300);
pub const WATCH_MAX_WAIT: std::time::Duration = std::time::Duration::from_secs(2);

#[derive(Debug, Default, Clone)]
pub struct ChangeDebouncer {
    first: Option<std::time::Instant>,
    last: Option<std::time::Instant>,
}

impl ChangeDebouncer {
    pub fn record_event(&mut self, now: std::time::Instant) {
        self.first.get_or_insert(now);
        self.last = Some(now);
    }

    #[cfg(test)]
    pub fn is_pending(&self) -> bool {
        self.last.is_some()
    }

    pub fn time_until_due(&self, now: std::time::Instant) -> Option<std::time::Duration> {
        let (first, last) = (self.first?, self.last?);
        let due = (last + WATCH_DEBOUNCE).min(first + WATCH_MAX_WAIT);
        Some(due.saturating_duration_since(now))
    }

    pub fn take_due(&mut self, now: std::time::Instant) -> bool {
        match self.time_until_due(now) {
            Some(d) if d.is_zero() => {
                self.first = None;
                self.last = None;
                true
            }
            _ => false,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum DateStyle {
    Iso,
    UsShort,
    Long,
}

impl Default for DateStyle {
    fn default() -> Self {
        DateStyle::UsShort
    }
}

pub fn filetime_to_string(
    filetime: i64,
    date_style: DateStyle,
    time_format_24h: bool,
) -> Option<String> {
    if filetime == 0 {
        return None;
    }

    let unix_time = (filetime / 10_000_000) - 11_644_473_600;
    if unix_time <= 0 {
        return None;
    }

    let dt_utc = Utc.timestamp_opt(unix_time, 0).single()?;
    let dt_local: DateTime<Local> = dt_utc.into();
    let date_fmt = match date_style {
        DateStyle::Iso => "%Y-%m-%d",
        DateStyle::UsShort => "%-m/%-d/%Y",
        DateStyle::Long => "%B %-d, %Y",
    };
    let time_fmt = if time_format_24h {
        "%H:%M"
    } else {
        "%-I:%M %p"
    };

    Some(
        dt_local
            .format(&format!("{date_fmt} {time_fmt}"))
            .to_string(),
    )
}

#[derive(Clone, Debug)]
pub struct FileItem {
    pub name: String,
    pub path: PathBuf,
    pub is_dir: bool,
    pub is_hidden: bool,
    pub recycle_bin_pidl: Option<Vec<u8>>,
    pub file_size: Option<u64>,
    pub modified_time: Option<String>,
    pub created_time: Option<String>,
    pub deleted_time: Option<String>,
    pub modified_time_raw: Option<i64>,
    pub created_time_raw: Option<i64>,
    pub deleted_time_raw: Option<i64>,
    pub original_directory: Option<String>,
    pub total_space: Option<u64>,
    pub free_space: Option<u64>,
}

impl FileItem {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        name: String,
        path: PathBuf,
        is_dir: bool,
        is_hidden: bool,
        recycle_bin_pidl: Option<Vec<u8>>,
        file_size: Option<u64>,
        modified_time: Option<String>,
        created_time: Option<String>,
        deleted_time: Option<String>,
        modified_time_raw: Option<i64>,
        created_time_raw: Option<i64>,
        deleted_time_raw: Option<i64>,
        original_directory: Option<String>,
    ) -> Self {
        Self {
            name,
            path,
            is_dir,
            is_hidden,
            recycle_bin_pidl,
            file_size,
            modified_time,
            created_time,
            deleted_time,
            modified_time_raw,
            created_time_raw,
            deleted_time_raw,
            original_directory,
            total_space: None,
            free_space: None,
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub fn with_drive_info(
        name: String,
        path: PathBuf,
        is_dir: bool,
        is_hidden: bool,
        recycle_bin_pidl: Option<Vec<u8>>,
        file_size: Option<u64>,
        modified_time: Option<String>,
        created_time: Option<String>,
        deleted_time: Option<String>,
        modified_time_raw: Option<i64>,
        created_time_raw: Option<i64>,
        deleted_time_raw: Option<i64>,
        original_directory: Option<String>,
        total: u64,
        free: u64,
    ) -> Self {
        let mut item = Self::new(
            name,
            path,
            is_dir,
            is_hidden,
            recycle_bin_pidl,
            file_size,
            modified_time,
            created_time,
            deleted_time,
            modified_time_raw,
            created_time_raw,
            deleted_time_raw,
            original_directory,
        );
        item.total_space = Some(total);
        item.free_space = Some(free);
        item
    }
}

#[cfg(test)]
#[path = "../../tests/unit/fs.rs"]
mod tests;
