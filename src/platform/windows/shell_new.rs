/*
 * Enumerates declarative Windows ShellNew registry entries under
 * HKEY_CLASSES_ROOT so new-file creation can offer installed native document
 * templates while skipping COM-handler and command-only shell entries.
 */
use crate::core::platform_services::{
    NewFileTemplate, NewFileTemplatePayload, normalize_file_extension,
};
use crate::core::utils::text::expand_environment_variables;
use crate::platform::windows::files::get_file_type_name;
use std::collections::{HashMap, HashSet};
use std::env;
use std::ffi::OsStr;
use std::os::windows::ffi::OsStrExt;
use std::path::PathBuf;
use std::sync::OnceLock;
use windows::Win32::Foundation::{ERROR_MORE_DATA, ERROR_NO_MORE_ITEMS, ERROR_SUCCESS};
use windows::Win32::System::Registry::{
    HKEY, HKEY_CLASSES_ROOT, KEY_READ, REG_BINARY, REG_EXPAND_SZ, REG_SZ, REG_VALUE_TYPE,
    RegCloseKey, RegEnumKeyExW, RegOpenKeyExW, RegQueryValueExW,
};
use windows::core::{PCWSTR, PWSTR};

static SHELL_NEW_TEMPLATES: OnceLock<Vec<NewFileTemplate>> = OnceLock::new();

struct RegKeyGuard(HKEY);

impl Drop for RegKeyGuard {
    fn drop(&mut self) {
        unsafe {
            let _ = RegCloseKey(self.0);
        }
    }
}

pub fn cached_shell_new_templates() -> Vec<NewFileTemplate> {
    SHELL_NEW_TEMPLATES
        .get_or_init(enumerate_shell_new_templates)
        .clone()
}

pub fn enumerate_shell_new_templates() -> Vec<NewFileTemplate> {
    let search_dirs = template_search_dirs();
    let mut type_cache = HashMap::new();
    let mut discovered = Vec::new();

    for subkey_name in enumerate_subkey_names(HKEY_CLASSES_ROOT) {
        if !is_valid_extension_key(&subkey_name) {
            continue;
        }

        let Some(ext_key) = open_subkey(HKEY_CLASSES_ROOT, &subkey_name) else {
            continue;
        };
        let prog_id = query_string_value(ext_key.0, "");
        let Some(shell_new_key) = open_shell_new_subkey(ext_key.0, prog_id.as_deref()) else {
            continue;
        };

        if has_value(shell_new_key.0, "Handler") || has_value(shell_new_key.0, "Directory") {
            continue;
        }

        let Some(payload) = read_shell_new_payload(shell_new_key.0, &search_dirs) else {
            continue;
        };

        let extension = normalize_file_extension(&subkey_name);
        let display_name = resolve_display_name(&extension, prog_id.as_deref(), &mut type_cache);

        discovered.push(NewFileTemplate {
            extension,
            display_name,
            payload,
        });
    }

    let fallback_text_label = {
        let label = get_file_type_name(".txt", &mut type_cache).trim();
        if label.is_empty() {
            "Text Document".to_string()
        } else {
            label.to_string()
        }
    };

    finalize_templates(discovered, fallback_text_label)
}

fn is_valid_extension_key(name: &str) -> bool {
    name.starts_with('.')
        && name.len() > 1
        && !name.chars().any(|ch| {
            ch.is_control() || matches!(ch, '<' | '>' | ':' | '"' | '/' | '\\' | '|' | '?' | '*')
        })
}

fn open_shell_new_subkey(ext_key: HKEY, prog_id: Option<&str>) -> Option<RegKeyGuard> {
    if let Some(direct) = open_subkey(ext_key, "ShellNew") {
        return Some(direct);
    }

    let prog_id = prog_id?.trim();
    if prog_id.is_empty() {
        return None;
    }

    let prog_key = open_subkey(ext_key, prog_id)?;
    open_subkey(prog_key.0, "ShellNew")
}

fn read_shell_new_payload(
    shell_new_key: HKEY,
    search_dirs: &[PathBuf],
) -> Option<NewFileTemplatePayload> {
    if let Some(raw_filename) = query_string_value(shell_new_key, "FileName") {
        let trimmed = raw_filename.trim();
        if !trimmed.is_empty() {
            let expanded = expand_environment_variables(trimmed);
            let resolved = resolve_template_file_path(&expanded, search_dirs)?;
            return Some(NewFileTemplatePayload::TemplateFile(resolved));
        }
    }

    if let Some(bytes) = query_data_value(shell_new_key, "Data") {
        return Some(NewFileTemplatePayload::Data(bytes));
    }

    if has_value(shell_new_key, "NullFile") {
        return Some(NewFileTemplatePayload::Empty);
    }

    None
}

fn resolve_display_name(
    extension: &str,
    prog_id: Option<&str>,
    type_cache: &mut HashMap<String, String>,
) -> String {
    let shell_name = get_file_type_name(extension, type_cache).trim().to_string();
    if !shell_name.is_empty() {
        return shell_name;
    }

    if let Some(prog_id) = prog_id.map(str::trim).filter(|value| !value.is_empty())
        && let Some(prog_key) = open_subkey(HKEY_CLASSES_ROOT, prog_id)
        && let Some(prog_name) = query_string_value(prog_key.0, "")
    {
        let trimmed = prog_name.trim();
        if !trimmed.is_empty() {
            return trimmed.to_string();
        }
    }

    format!(
        "{} File",
        extension.trim_start_matches('.').to_ascii_uppercase()
    )
}

fn template_search_dirs() -> Vec<PathBuf> {
    let mut dirs = Vec::new();

    if let Ok(appdata) = env::var("APPDATA") {
        dirs.push(PathBuf::from(appdata).join("Microsoft\\Windows\\Templates"));
    }
    if let Ok(user_profile) = env::var("USERPROFILE") {
        dirs.push(PathBuf::from(user_profile).join("Templates"));
    }
    if let Ok(program_data) = env::var("ProgramData") {
        dirs.push(PathBuf::from(program_data).join("Microsoft\\Windows\\Templates"));
    }
    if let Ok(system_root) = env::var("SystemRoot") {
        dirs.push(PathBuf::from(system_root).join("ShellNew"));
    }

    dirs
}

fn resolve_template_file_path(raw: &str, search_dirs: &[PathBuf]) -> Option<PathBuf> {
    let cleaned = raw.trim().trim_matches('"').trim();
    if cleaned.is_empty() {
        return None;
    }

    let candidate = PathBuf::from(cleaned);
    if candidate.is_absolute() {
        return candidate.is_file().then_some(candidate);
    }

    for dir in search_dirs {
        let joined = dir.join(&candidate);
        if joined.is_file() {
            return Some(joined);
        }
    }

    None
}

fn finalize_templates(
    raw: Vec<NewFileTemplate>,
    fallback_text_label: String,
) -> Vec<NewFileTemplate> {
    let mut seen = HashSet::new();
    let mut unique = Vec::new();

    for mut template in raw {
        template.extension = normalize_file_extension(&template.extension);
        if seen.insert(template.extension.clone()) {
            unique.push(template);
        }
    }

    if !seen.contains(".txt") {
        unique.push(NewFileTemplate {
            extension: ".txt".to_string(),
            display_name: fallback_text_label,
            payload: NewFileTemplatePayload::Empty,
        });
    }

    unique.sort_by(|left, right| {
        let left_is_txt = left.extension == ".txt";
        let right_is_txt = right.extension == ".txt";
        right_is_txt
            .cmp(&left_is_txt)
            .then_with(|| {
                left.display_name
                    .to_ascii_lowercase()
                    .cmp(&right.display_name.to_ascii_lowercase())
            })
            .then_with(|| left.extension.cmp(&right.extension))
    });

    unique
}

fn open_subkey(root: HKEY, subkey: &str) -> Option<RegKeyGuard> {
    let wide_subkey = wide(subkey);
    let mut handle = HKEY::default();
    let status = unsafe {
        RegOpenKeyExW(
            root,
            PCWSTR(wide_subkey.as_ptr()),
            Some(0),
            KEY_READ,
            &mut handle,
        )
    };
    if status == ERROR_SUCCESS {
        Some(RegKeyGuard(handle))
    } else {
        None
    }
}

fn enumerate_subkey_names(root: HKEY) -> Vec<String> {
    let mut names = Vec::new();
    let mut index = 0u32;

    loop {
        let mut buffer = vec![0u16; 256];
        let mut len = buffer.len() as u32;
        let status = unsafe {
            RegEnumKeyExW(
                root,
                index,
                Some(PWSTR(buffer.as_mut_ptr())),
                &mut len,
                None,
                None,
                None,
                None,
            )
        };

        if status == ERROR_NO_MORE_ITEMS {
            break;
        }

        if status == ERROR_SUCCESS {
            names.push(String::from_utf16_lossy(&buffer[..len as usize]));
        }

        index += 1;
    }

    names
}

fn has_value(key: HKEY, value_name: &str) -> bool {
    let wide_name = wide(value_name);
    let status =
        unsafe { RegQueryValueExW(key, PCWSTR(wide_name.as_ptr()), None, None, None, None) };
    status == ERROR_SUCCESS || status == ERROR_MORE_DATA
}

fn query_string_value(key: HKEY, value_name: &str) -> Option<String> {
    let wide_name = wide(value_name);
    let mut value_type = REG_VALUE_TYPE::default();
    let mut byte_len = 0u32;

    let status = unsafe {
        RegQueryValueExW(
            key,
            PCWSTR(wide_name.as_ptr()),
            None,
            Some(&mut value_type),
            None,
            Some(&mut byte_len),
        )
    };
    if status != ERROR_SUCCESS || (value_type != REG_SZ && value_type != REG_EXPAND_SZ) {
        return None;
    }
    if byte_len == 0 {
        return Some(String::new());
    }

    let mut raw_bytes = vec![0u8; byte_len as usize];
    let status = unsafe {
        RegQueryValueExW(
            key,
            PCWSTR(wide_name.as_ptr()),
            None,
            Some(&mut value_type),
            Some(raw_bytes.as_mut_ptr()),
            Some(&mut byte_len),
        )
    };
    if status != ERROR_SUCCESS {
        return None;
    }

    let words: Vec<u16> = raw_bytes[..byte_len as usize]
        .as_chunks::<2>()
        .0
        .iter()
        .map(|&pair| u16::from_le_bytes(pair))
        .collect();
    let end = words.iter().position(|&ch| ch == 0).unwrap_or(words.len());
    Some(String::from_utf16_lossy(&words[..end]))
}

fn query_data_value(key: HKEY, value_name: &str) -> Option<Vec<u8>> {
    let wide_name = wide(value_name);
    let mut value_type = REG_VALUE_TYPE::default();
    let mut byte_len = 0u32;

    let status = unsafe {
        RegQueryValueExW(
            key,
            PCWSTR(wide_name.as_ptr()),
            None,
            Some(&mut value_type),
            None,
            Some(&mut byte_len),
        )
    };
    if status != ERROR_SUCCESS {
        return None;
    }

    if value_type == REG_SZ || value_type == REG_EXPAND_SZ {
        return query_string_value(key, value_name).map(String::into_bytes);
    }

    if value_type != REG_BINARY {
        return None;
    }

    let mut raw_bytes = vec![0u8; byte_len as usize];
    if byte_len > 0 {
        let status = unsafe {
            RegQueryValueExW(
                key,
                PCWSTR(wide_name.as_ptr()),
                None,
                Some(&mut value_type),
                Some(raw_bytes.as_mut_ptr()),
                Some(&mut byte_len),
            )
        };
        if status != ERROR_SUCCESS {
            return None;
        }
        raw_bytes.truncate(byte_len as usize);
    }

    Some(raw_bytes)
}

fn wide(value: &str) -> Vec<u16> {
    OsStr::new(value)
        .encode_wide()
        .chain(std::iter::once(0))
        .collect()
}

#[cfg(test)]
#[path = "../../../tests/unit/shell_new.rs"]
mod tests;
