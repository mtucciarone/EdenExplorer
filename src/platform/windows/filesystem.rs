use crate::core::fs::{DateStyle, FileItem, filetime_to_string};
use crossbeam_channel::Sender;
use notify::{RecommendedWatcher, RecursiveMode, Watcher};
use ntapi::ntioapi::{FILE_DIRECTORY_INFORMATION, IO_STATUS_BLOCK, NtQueryDirectoryFile};
use std::collections::HashMap;
use std::ffi::OsString;
use std::os::windows::ffi::{OsStrExt, OsStringExt};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::{Duration, Instant};
use windows::Win32::Foundation::{CloseHandle, HANDLE};
use windows::Win32::Foundation::{FILETIME, PROPERTYKEY};
use windows::Win32::Storage::FileSystem::{
    BY_HANDLE_FILE_INFORMATION, CreateFileW, FILE_ATTRIBUTE_DIRECTORY, FILE_ATTRIBUTE_HIDDEN,
    FILE_ATTRIBUTE_REPARSE_POINT, FILE_FLAG_BACKUP_SEMANTICS, FILE_LIST_DIRECTORY,
    FILE_SHARE_DELETE, FILE_SHARE_READ, FILE_SHARE_WRITE, GetDiskFreeSpaceExW,
    GetFileInformationByHandle, OPEN_EXISTING,
};
use windows::Win32::UI::Shell::PropertiesSystem::PSGetPropertyKeyFromName;
use windows::Win32::UI::Shell::{IShellItem, IShellItem2};
use windows::core::w;
use windows::core::{GUID, Interface, PCWSTR};

const STATUS_NO_MORE_FILES: i32 = 0x80000006u32 as i32;
static RECYCLE_DATE_DELETED: OnceLock<PROPERTYKEY> = OnceLock::new();
static RECYCLE_NAME: OnceLock<PROPERTYKEY> = OnceLock::new();
static RECYCLE_ORIGINAL_DIRECTORY: OnceLock<PROPERTYKEY> = OnceLock::new();
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
struct DirectoryIdentity {
    volume_serial: u32,
    file_id: u64,
}

struct DirectorySizeCache {
    sizes: HashMap<DirectoryIdentity, u64>,
    paths: HashMap<PathBuf, DirectoryIdentity>,
}

static DIRECTORY_SIZE_CACHE: OnceLock<Mutex<DirectorySizeCache>> = OnceLock::new();

fn directory_size_cache() -> &'static Mutex<DirectorySizeCache> {
    DIRECTORY_SIZE_CACHE.get_or_init(|| {
        Mutex::new(DirectorySizeCache {
            sizes: HashMap::new(),
            paths: HashMap::new(),
        })
    })
}

fn directory_identity(handle: HANDLE) -> Option<DirectoryIdentity> {
    let mut info = BY_HANDLE_FILE_INFORMATION::default();
    unsafe {
        GetFileInformationByHandle(handle, &mut info).ok()?;
    }
    Some(DirectoryIdentity {
        volume_serial: info.dwVolumeSerialNumber,
        file_id: ((info.nFileIndexHigh as u64) << 32) | info.nFileIndexLow as u64,
    })
}

fn cached_directory_size(identity: DirectoryIdentity) -> Option<u64> {
    let cache = directory_size_cache()
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    cache.sizes.get(&identity).copied()
}

fn cache_directory_size(path: PathBuf, identity: DirectoryIdentity, size: u64) {
    let mut cache = directory_size_cache()
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    cache.paths.insert(path.clone(), identity);
    let previous = cache.sizes.insert(identity, size).unwrap_or(0);
    if previous == size {
        return;
    }

    let delta = size as i128 - previous as i128;
    let mut ancestor = path;
    while ancestor.pop() {
        let Some(ancestor_identity) = cache.paths.get(&ancestor).copied() else {
            continue;
        };
        let Some(ancestor_size) = cache.sizes.get_mut(&ancestor_identity) else {
            continue;
        };
        *ancestor_size = if delta.is_negative() {
            ancestor_size.saturating_sub(delta.unsigned_abs() as u64)
        } else {
            ancestor_size.saturating_add(delta as u64)
        };
    }
}

pub fn invalidate_directory_size_cache(path: &Path) {
    let mut cache = directory_size_cache()
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    let mut current = path.to_path_buf();
    loop {
        if let Some(identity) = cache.paths.remove(&current) {
            cache.sizes.remove(&identity);
        }
        if !current.pop() {
            break;
        }
    }
}

// Watch a directory and its descendants for changes. The watcher is
// returned to the caller and must be kept alive for notifications to arrive.
// Cache invalidation covers all descendants, but the UI is refreshed only when
// an immediate child changes.
pub fn watch_directory(
    path: &Path,
    changed_tx: Sender<()>,
    on_event: impl Fn() + Send + 'static,
) -> notify::Result<RecommendedWatcher> {
    let watch_root = path.to_path_buf();
    let mut watcher = notify::recommended_watcher(move |event: notify::Result<notify::Event>| {
        if event.is_ok() {
            let mut immediate_change = false;
            if let Ok(event) = &event {
                for changed_path in &event.paths {
                    invalidate_directory_size_cache(changed_path);
                    if let Some(parent) = changed_path.parent() {
                        invalidate_directory_size_cache(parent);
                    }
                    immediate_change |= changed_path == &watch_root
                        || changed_path.parent() == Some(watch_root.as_path());
                }
            }
            if immediate_change {
                let _ = changed_tx.try_send(());
                on_event();
            }
        }
    })?;
    watcher.watch(path, RecursiveMode::Recursive)?;
    Ok(watcher)
}

// Convert PathBuf -> UTF-16
fn path_to_wide(path: &Path) -> Vec<u16> {
    let mut w: Vec<u16> = path.as_os_str().encode_wide().collect();
    w.push(0);
    w
}

// Open directory handle
fn open_directory_handle(path: &PathBuf) -> Option<HANDLE> {
    let wide = path_to_wide(path);
    let pcw = PCWSTR(wide.as_ptr());

    unsafe {
        match CreateFileW(
            pcw,
            FILE_LIST_DIRECTORY.0,
            FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE,
            None,
            OPEN_EXISTING,
            FILE_FLAG_BACKUP_SEMANTICS,
            None,
        ) {
            Ok(handle) => Some(handle),
            Err(_) => None,
        }
    }
}

// Get drive space
pub fn get_drive_space(path: &PathBuf) -> Option<(u64, u64)> {
    let wide = path_to_wide(path);
    let pcw = PCWSTR(wide.as_ptr());

    unsafe {
        let mut free: u64 = 0;
        let mut total: u64 = 0;
        let mut _total_free: u64 = 0;

        let res = GetDiskFreeSpaceExW(
            pcw,
            Some(&mut free),
            Some(&mut total),
            Some(&mut _total_free),
        );

        if res.is_ok() {
            Some((total, free))
        } else {
            None
        }
    }
}

// 🚀 FAST NT-based folder size calculation
#[allow(dead_code)]
pub fn calculate_folder_size_fast(path: PathBuf) -> u64 {
    let mut total_size = 0u64;
    let mut stack = vec![path];

    // Reuse buffer (good)
    let mut buffer = vec![0u8; 256 * 1024];

    while let Some(dir) = stack.pop() {
        let handle = match open_directory_handle(&dir) {
            Some(h) => h,
            None => continue,
        };

        unsafe {
            let mut io_status: IO_STATUS_BLOCK = std::mem::zeroed();

            loop {
                let status = NtQueryDirectoryFile(
                    handle.0 as *mut _,
                    std::ptr::null_mut(),
                    None,
                    std::ptr::null_mut(),
                    &mut io_status,
                    buffer.as_mut_ptr() as *mut _,
                    buffer.len() as u32,
                    1,
                    0,
                    std::ptr::null_mut(),
                    0,
                );

                if status == STATUS_NO_MORE_FILES || status < 0 {
                    break;
                }

                let mut offset = 0usize;
                let end = io_status.Information as usize;

                while offset < end {
                    let entry_ptr =
                        buffer.as_ptr().add(offset) as *const FILE_DIRECTORY_INFORMATION;
                    let entry = &*entry_ptr;

                    let name_len = entry.FileNameLength as usize / 2;
                    let name_ptr = entry.FileName.as_ptr();

                    // 🚀 FAST "." and ".." check (no allocation)
                    let is_dot = name_len == 1 && *name_ptr == b'.' as u16;
                    let is_dotdot = name_len == 2
                        && *name_ptr == b'.' as u16
                        && *name_ptr.add(1) == b'.' as u16;

                    if !is_dot && !is_dotdot {
                        let is_dir = (entry.FileAttributes & FILE_ATTRIBUTE_DIRECTORY.0) != 0;

                        if is_dir {
                            // Only allocate when needed (directory)
                            let name =
                                OsString::from_wide(std::slice::from_raw_parts(name_ptr, name_len));
                            stack.push(dir.join(name));
                        } else {
                            total_size =
                                total_size.saturating_add(*entry.EndOfFile.QuadPart() as u64);
                        }
                    }

                    if entry.NextEntryOffset == 0 {
                        break;
                    }

                    offset += entry.NextEntryOffset as usize;
                }
            }

            let _ = CloseHandle(handle);
        }
    }

    total_size
}

// 🚀 Async directory scan
pub fn scan_dir_async(
    path: PathBuf,
    tx: Sender<FileItem>,
    date_style: DateStyle,
    time_format_24h: bool,
) {
    thread::spawn(move || {
        if crate::platform::path_service().is_my_pc(&path) {
            return;
        }

        if crate::platform::path_service().is_portable_path(&path) {
            crate::platform::path_service().scan_portable_async(path, tx);
            return;
        }

        let handle = match open_directory_handle(&path) {
            Some(h) => h,
            None => return,
        };

        unsafe {
            let mut buffer = vec![0u8; 64 * 1024];
            let mut io_status: IO_STATUS_BLOCK = std::mem::zeroed();

            loop {
                let status = NtQueryDirectoryFile(
                    handle.0 as *mut _,
                    std::ptr::null_mut(),
                    None,
                    std::ptr::null_mut(),
                    &mut io_status,
                    buffer.as_mut_ptr() as *mut _,
                    buffer.len() as u32,
                    1,
                    0,
                    std::ptr::null_mut(),
                    0,
                );

                if status == STATUS_NO_MORE_FILES || status < 0 {
                    break;
                }

                let mut offset = 0;

                while offset < io_status.Information as usize {
                    let entry_ptr =
                        buffer.as_ptr().add(offset) as *const FILE_DIRECTORY_INFORMATION;
                    let entry = &*entry_ptr;

                    let name_len = entry.FileNameLength as usize / 2;

                    let name_os = OsString::from_wide(std::slice::from_raw_parts(
                        entry.FileName.as_ptr(),
                        name_len,
                    ));

                    let name = name_os.to_string_lossy().to_string();

                    if name == "." || name == ".." {
                        if entry.NextEntryOffset == 0 {
                            break;
                        }
                        offset += entry.NextEntryOffset as usize;
                        continue;
                    }

                    let full_path = path.join(&name_os);

                    let is_dir = (entry.FileAttributes & FILE_ATTRIBUTE_DIRECTORY.0) != 0;
                    let is_hidden = (entry.FileAttributes & FILE_ATTRIBUTE_HIDDEN.0) != 0;

                    let file_size = if is_dir {
                        None
                    } else {
                        Some(*entry.EndOfFile.QuadPart() as u64)
                    };

                    let modified_time_filetime = *entry.LastWriteTime.QuadPart();
                    let created_time_filetime = *entry.CreationTime.QuadPart();

                    let modified_time =
                        filetime_to_string(modified_time_filetime, date_style, time_format_24h);
                    let created_time =
                        filetime_to_string(created_time_filetime, date_style, time_format_24h);

                    let modified_time_raw = if modified_time_filetime == 0 {
                        None
                    } else {
                        Some(modified_time_filetime)
                    };
                    let created_time_raw = if created_time_filetime == 0 {
                        None
                    } else {
                        Some(created_time_filetime)
                    };

                    let item = FileItem::new(
                        name,
                        full_path.clone(),
                        is_dir,
                        is_hidden,
                        None,
                        file_size,
                        modified_time,
                        created_time,
                        None,
                        modified_time_raw,
                        created_time_raw,
                        None,
                        None,
                    );

                    let _ = tx.send(item);

                    if entry.NextEntryOffset == 0 {
                        break;
                    }

                    offset += entry.NextEntryOffset as usize;
                }
            }

            let _ = CloseHandle(handle);
        }
    });
}

struct DirectoryFrame {
    handle: HANDLE,
    depth: usize,
    cache_path: PathBuf,
    identity: Option<DirectoryIdentity>,
    size: u64,
    pending_directories: Vec<OsString>,
    offset: usize,
    bytes: usize,
}

fn close_directory_frames(frames: &mut Vec<DirectoryFrame>) {
    while let Some(frame) = frames.pop() {
        unsafe {
            let _ = CloseHandle(frame.handle);
        }
    }
}

// Fast, accurate folder size calculation with progress updates.
// Returns false if it stopped early because of shutdown or because the
// receiver was dropped (the view navigated away, or its tab was closed).
pub fn parallel_directory_scan(
    path: PathBuf,
    tx: Sender<(PathBuf, u64, bool)>,
    shutdown: &AtomicBool,
) -> bool {
    let root_path = path.clone();
    let mut total_size = 0u64;
    let mut traversal_path = path;
    let mut last_emit = Instant::now();
    let mut buffer = vec![0u8; 64 * 1024];

    let Some(root_handle) = open_directory_handle(&traversal_path) else {
        return tx.send((root_path, total_size, true)).is_ok();
    };
    let root_identity = directory_identity(root_handle);
    if let Some(identity) = root_identity {
        if let Some(cached_size) = cached_directory_size(identity) {
            unsafe {
                let _ = CloseHandle(root_handle);
            }
            return tx.send((root_path, cached_size, true)).is_ok();
        }
    }

    let mut frames = vec![DirectoryFrame {
        handle: root_handle,
        depth: 0,
        cache_path: root_path.clone(),
        identity: root_identity,
        size: 0,
        pending_directories: Vec::new(),
        offset: 0,
        bytes: 0,
    }];

    while !frames.is_empty() {
        if shutdown.load(Ordering::Relaxed) {
            close_directory_frames(&mut frames);
            return false;
        }

        let needs_batch = frames
            .last()
            .is_some_and(|frame| frame.offset >= frame.bytes);
        if needs_batch {
            if let Some(name) = frames
                .last_mut()
                .and_then(|frame| frame.pending_directories.pop())
            {
                traversal_path.push(&name);
                if let Some(handle) = open_directory_handle(&traversal_path) {
                    let identity = directory_identity(handle);
                    if let Some(identity) = identity {
                        if let Some(cached_size) = cached_directory_size(identity) {
                            unsafe {
                                let _ = CloseHandle(handle);
                            }
                            let _ = traversal_path.pop();
                            if let Some(frame) = frames.last_mut() {
                                frame.size = frame.size.saturating_add(cached_size);
                            }
                            continue;
                        }
                    }
                    let depth = frames.last().map_or(1, |frame| frame.depth + 1);
                    frames.push(DirectoryFrame {
                        handle,
                        depth,
                        cache_path: traversal_path.clone(),
                        identity,
                        size: 0,
                        pending_directories: Vec::new(),
                        offset: 0,
                        bytes: 0,
                    });
                    continue;
                }
                let _ = traversal_path.pop();
            }

            let frame = frames.last_mut().expect("frame exists while traversing");
            let mut io_status: IO_STATUS_BLOCK = unsafe { std::mem::zeroed() };
            let status = unsafe {
                NtQueryDirectoryFile(
                    frame.handle.0 as *mut _,
                    std::ptr::null_mut(),
                    None,
                    std::ptr::null_mut(),
                    &mut io_status,
                    buffer.as_mut_ptr() as *mut _,
                    buffer.len() as u32,
                    1,
                    0,
                    std::ptr::null_mut(),
                    0,
                )
            };

            if status == STATUS_NO_MORE_FILES || status < 0 || io_status.Information == 0 {
                let finished = frames.pop().expect("frame exists while traversing");
                unsafe {
                    let _ = CloseHandle(finished.handle);
                }
                if finished.depth > 0 {
                    let _ = traversal_path.pop();
                }
                if let Some(identity) = finished.identity {
                    cache_directory_size(finished.cache_path, identity, finished.size);
                }
                if let Some(parent) = frames.last_mut() {
                    parent.size = parent.size.saturating_add(finished.size);
                } else {
                    total_size = finished.size;
                }
                continue;
            }

            frame.offset = 0;
            frame.bytes = io_status.Information as usize;
        }

        if shutdown.load(Ordering::Relaxed) {
            close_directory_frames(&mut frames);
            return false;
        }

        let frame_offset = frames.last().expect("frame exists while traversing").offset;
        let entry =
            unsafe { &*(buffer.as_ptr().add(frame_offset) as *const FILE_DIRECTORY_INFORMATION) };
        let name_len = entry.FileNameLength as usize / 2;
        let name = unsafe {
            OsString::from_wide(std::slice::from_raw_parts(
                entry.FileName.as_ptr(),
                name_len,
            ))
        };
        let next_offset = entry.NextEntryOffset as usize;
        frames
            .last_mut()
            .expect("frame exists while traversing")
            .offset = if next_offset == 0 {
            frames.last().expect("frame exists while traversing").bytes
        } else {
            frame_offset + next_offset
        };

        if name != "." && name != ".." {
            let is_dir = (entry.FileAttributes & FILE_ATTRIBUTE_DIRECTORY.0) != 0;
            let is_reparse = (entry.FileAttributes & FILE_ATTRIBUTE_REPARSE_POINT.0) != 0;

            if is_dir && !is_reparse {
                if let Some(frame) = frames.last_mut() {
                    frame.pending_directories.push(name);
                }
            } else if !is_dir {
                let file_size = unsafe { *entry.EndOfFile.QuadPart() as u64 };
                if let Some(frame) = frames.last_mut() {
                    frame.size = frame.size.saturating_add(file_size);
                }
            }
        }

        if last_emit.elapsed() > Duration::from_millis(100) {
            let progress_size = frames.first().map_or(total_size, |frame| frame.size);
            if tx.send((root_path.clone(), progress_size, false)).is_err() {
                close_directory_frames(&mut frames);
                return false;
            }
            last_emit = Instant::now();
        }
    }

    tx.send((root_path, total_size, true)).is_ok()
}

#[inline]
pub fn filetime_struct_to_i64(ft: FILETIME) -> Option<i64> {
    let value = ((ft.dwHighDateTime as u64) << 32) | (ft.dwLowDateTime as u64);

    if value == 0 { None } else { Some(value as i64) }
}

// Source: Windows SDK propkey.h
pub const PKEY_SIZE: PROPERTYKEY = PROPERTYKEY {
    fmtid: GUID::from_u128(0xB725F130_47EF_101A_A5F1_02608C9EEBAC),
    pid: 12,
};

// Source: Windows SDK propkey.h
pub const PKEY_DATE_MODIFIED: PROPERTYKEY = PROPERTYKEY {
    fmtid: GUID::from_u128(0xB725F130_47EF_101A_A5F1_02608C9EEBAC),
    pid: 14,
};

// Source: Windows SDK propkey.h
pub const PKEY_DATE_CREATED: PROPERTYKEY = PROPERTYKEY {
    fmtid: GUID::from_u128(0xB725F130_47EF_101A_A5F1_02608C9EEBAC),
    pid: 15,
};

pub fn get_shell_item_metadata(
    item: &IShellItem,
    date_style: DateStyle,
    time_format_24h: bool,
) -> (
    Option<u64>,
    Option<String>,
    Option<String>,
    Option<String>,
    Option<i64>,
    Option<i64>,
    Option<i64>,
    Option<String>,
    Option<String>,
) {
    let Ok(item2) = item.cast::<IShellItem2>() else {
        return (None, None, None, None, None, None, None, None, None);
    };

    let (
        file_size,
        modified_time_raw,
        created_time_raw,
        deleted_time_raw,
        original_name,
        original_directory,
    ) = unsafe {
        (
            item2.GetUInt64(&PKEY_SIZE).ok(),
            item2
                .GetFileTime(&PKEY_DATE_MODIFIED)
                .ok()
                .and_then(filetime_struct_to_i64),
            item2
                .GetFileTime(&PKEY_DATE_CREATED)
                .ok()
                .and_then(filetime_struct_to_i64),
            item2
                .GetFileTime(recycle_date_deleted_key())
                .ok()
                .and_then(filetime_struct_to_i64),
            item2.GetString(recycle_name_key()).ok(),
            item2.GetString(recycle_original_directory_key()).ok(),
        )
    };

    let modified_time =
        modified_time_raw.and_then(|ft| filetime_to_string(ft, date_style, time_format_24h));

    let created_time =
        created_time_raw.and_then(|ft| filetime_to_string(ft, date_style, time_format_24h));

    let deleted_time =
        deleted_time_raw.and_then(|ft| filetime_to_string(ft, date_style, time_format_24h));

    let original_name = unsafe { original_name.and_then(|name| name.to_string().ok()) };

    let original_directory = unsafe { original_directory.and_then(|dir| dir.to_string().ok()) };

    (
        file_size,
        modified_time,
        created_time,
        deleted_time,
        modified_time_raw,
        created_time_raw,
        deleted_time_raw,
        original_name,
        original_directory,
    )
}

fn recycle_date_deleted_key() -> &'static PROPERTYKEY {
    RECYCLE_DATE_DELETED.get_or_init(|| {
        let mut key = PROPERTYKEY::default();
        unsafe {
            PSGetPropertyKeyFromName(w!("System.Recycle.DateDeleted"), &mut key)
                .expect("System.Recycle.DateDeleted");
        }
        key
    })
}

fn recycle_name_key() -> &'static PROPERTYKEY {
    RECYCLE_NAME.get_or_init(|| {
        let mut key = PROPERTYKEY::default();
        unsafe {
            PSGetPropertyKeyFromName(w!("System.ItemNameDisplay"), &mut key)
                .expect("PKEY_ItemNameDisplay");
        }
        key
    })
}

fn recycle_original_directory_key() -> &'static PROPERTYKEY {
    RECYCLE_ORIGINAL_DIRECTORY.get_or_init(|| {
        let mut key = PROPERTYKEY::default();

        unsafe {
            PSGetPropertyKeyFromName(w!("System.Recycle.DeletedFrom"), &mut key)
                .expect("System.Recycle.DeletedFrom");
        }

        key
    })
}
