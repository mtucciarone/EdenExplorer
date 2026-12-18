use std::collections::HashSet;
use std::fs::{copy, create_dir_all, read_dir};
use std::path::{Path, PathBuf};

pub fn format_size(size: u64) -> String {
    const UNITS: &[&str] = &["B", "KB", "MB", "GB", "TB"];
    let mut size_f = size as f64;
    let mut unit_index = 0;

    while size_f >= 1024.0 && unit_index < UNITS.len() - 1 {
        size_f /= 1024.0;
        unit_index += 1;
    }

    if unit_index == 0 {
        format!("{} {}", size, UNITS[unit_index])
    } else {
        format!("{:.1} {}", size_f, UNITS[unit_index])
    }
}

#[allow(dead_code)]
pub fn copy_dir_recursive(src: &Path, dest: &Path) -> std::io::Result<()> {
    create_dir_all(dest)?;

    for entry in read_dir(src)? {
        let entry = entry?;
        let file_type = entry.file_type()?;
        let new_path = dest.join(entry.file_name());

        if file_type.is_dir() {
            copy_dir_recursive(&entry.path(), &new_path)?;
        } else {
            copy(entry.path(), new_path)?;
        }
    }

    Ok(())
}

pub fn filename_has_valid_characters_realtime(name: &str) -> bool {
    if name.is_empty() || name.len() > 255 {
        return false;
    }

    let invalid_chars = ['<', '>', ':', '"', '/', '\\', '|', '?', '*'];
    if name.chars().any(|ch| invalid_chars.contains(&ch)) {
        return false;
    }

    let reserved_names = [
        "CON", "PRN", "AUX", "NUL", "COM1", "COM2", "COM3", "COM4", "COM5", "COM6", "COM7", "COM8",
        "COM9", "LPT1", "LPT2", "LPT3", "LPT4", "LPT5", "LPT6", "LPT7", "LPT8", "LPT9",
    ];

    !reserved_names
        .iter()
        .any(|reserved| name.eq_ignore_ascii_case(reserved))
}

pub fn directory_child_paths(dir: &Path) -> HashSet<PathBuf> {
    read_dir(dir)
        .map(|entries| {
            entries
                .filter_map(|entry| entry.ok().map(|entry| entry.path()))
                .collect()
        })
        .unwrap_or_default()
}

pub fn selection_paths_after_paste(
    target_dir: &Path,
    before_entries: &HashSet<PathBuf>,
    sources: &[PathBuf],
) -> Vec<PathBuf> {
    let mut pasted_paths: Vec<PathBuf> = directory_child_paths(target_dir)
        .difference(before_entries)
        .cloned()
        .collect();

    if pasted_paths.is_empty() {
        for source in sources {
            if let Some(name) = source.file_name() {
                let candidate = target_dir.join(name);
                if candidate.exists() {
                    pasted_paths.push(candidate);
                }
            }
        }
    }

    pasted_paths
}
