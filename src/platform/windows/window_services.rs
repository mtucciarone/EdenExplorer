use crate::core::platform_services::{
    ClipboardFileRead, FileOperationKind, FileOperationProgress, NewFileTemplate,
};
use crate::gui::services::{ContextMenuSession, GuiPlatformServices};
use crate::platform::WindowHandle;
use crate::platform::windows::as_hwnd;
use crossbeam_channel::Sender;
use std::collections::HashMap;
use std::ffi::OsStr;
use std::os::windows::ffi::OsStrExt;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::AtomicBool;
use windows::Win32::Foundation::{LPARAM, POINT, RECT, WPARAM};
use windows::Win32::Graphics::Gdi::ClientToScreen;
use windows::Win32::System::Com::{CLSCTX_ALL, CoCreateInstance};
use windows::Win32::System::Com::{CoTaskMemFree, IDataObject};
use windows::Win32::UI::Shell::Common::ITEMIDLIST;
use windows::Win32::UI::Shell::{
    FILEOPERATION_FLAGS, FOF_ALLOWUNDO, FOF_SIMPLEPROGRESS, FOFX_SHOWELEVATIONPROMPT,
    FileOperation, IFileOperation, ILCreateFromPathW, ILFindLastID, IShellItem,
    SEE_MASK_INVOKEIDLIST, SHCreateDataObject, SHCreateItemFromParsingName, SHELLEXECUTEINFOW,
    ShellExecuteExW,
};
use windows::Win32::UI::WindowsAndMessaging::SW_SHOW;
use windows::Win32::UI::WindowsAndMessaging::{
    GetClientRect, GetCursorPos, PostMessageW, SW_SHOWNORMAL, WM_CLOSE,
};
use windows::core::{HSTRING, PCWSTR, Result};

pub fn pointer_inside_window(handle: WindowHandle) -> bool {
    unsafe {
        let mut screen_point = POINT::default();
        if GetCursorPos(&mut screen_point).is_err() {
            return false;
        }

        let mut client_rect = RECT::default();
        if GetClientRect(as_hwnd(handle), &mut client_rect).is_err() {
            return false;
        }

        let mut top_left = POINT {
            x: client_rect.left,
            y: client_rect.top,
        };
        let mut bottom_right = POINT {
            x: client_rect.right,
            y: client_rect.bottom,
        };
        let hwnd = as_hwnd(handle);
        let _ = ClientToScreen(hwnd, &mut top_left);
        let _ = ClientToScreen(hwnd, &mut bottom_right);

        screen_point.x >= top_left.x
            && screen_point.x < bottom_right.x
            && screen_point.y >= top_left.y
            && screen_point.y < bottom_right.y
    }
}

pub fn close_window(handle: WindowHandle) {
    unsafe {
        let _ = PostMessageW(Some(as_hwnd(handle)), WM_CLOSE, WPARAM(0), LPARAM(0));
    }
}

pub fn open_url(url: &str) {
    let wide_url = wide(url);
    unsafe {
        let _ = windows::Win32::UI::Shell::ShellExecuteW(
            None,
            PCWSTR::null(),
            PCWSTR(wide_url.as_ptr()),
            PCWSTR::null(),
            PCWSTR::null(),
            SW_SHOWNORMAL,
        );
    }
}

pub fn open_file(path: &Path) -> bool {
    let wide_path = wide(&path.to_string_lossy());
    let working_dir = path.parent().map(|parent| wide(&parent.to_string_lossy()));
    let working_dir = working_dir
        .as_ref()
        .map_or(PCWSTR::null(), |directory| PCWSTR(directory.as_ptr()));

    let result = unsafe {
        windows::Win32::UI::Shell::ShellExecuteW(
            None,
            PCWSTR::null(),
            PCWSTR(wide_path.as_ptr()),
            PCWSTR::null(),
            working_dir,
            SW_SHOWNORMAL,
        )
    };

    result.0 > std::ptr::null_mut()
}

pub fn rename_item(source: &Path, new_name: &str) -> Result<()> {
    unsafe {
        let file_op: IFileOperation = CoCreateInstance(&FileOperation, None, CLSCTX_ALL)?;
        file_op.SetOperationFlags(FOF_ALLOWUNDO).ok();

        let source_item: IShellItem = SHCreateItemFromParsingName(
            &HSTRING::from(source.to_string_lossy().to_string()),
            None,
        )?;
        file_op
            .RenameItem(&source_item, &HSTRING::from(new_name), None)
            .ok();
        file_op.PerformOperations().ok();
    }
    Ok(())
}

pub fn move_items(sources: &[PathBuf], target_dir: &Path) -> Result<Vec<PathBuf>> {
    unsafe {
        let file_op: IFileOperation = CoCreateInstance(&FileOperation, None, CLSCTX_ALL)?;
        file_op.SetOperationFlags(FILEOPERATION_FLAGS(
            FOF_SIMPLEPROGRESS.0 | FOF_ALLOWUNDO.0 | FOFX_SHOWELEVATIONPROMPT.0,
        ))?;

        let target_item: IShellItem = SHCreateItemFromParsingName(
            &HSTRING::from(target_dir.to_string_lossy().to_string()),
            None,
        )?;

        let mut moved_sources = Vec::new();
        for source in sources {
            let source_item: IShellItem = match SHCreateItemFromParsingName(
                &HSTRING::from(source.to_string_lossy().to_string()),
                None,
            ) {
                Ok(item) => item,
                Err(_) => continue,
            };

            file_op.MoveItem(&source_item, &target_item, None, None)?;
            moved_sources.push(source.clone());
        }

        if moved_sources.is_empty() {
            return Ok(moved_sources);
        }

        file_op.PerformOperations()?;
        Ok(moved_sources)
    }
}

pub struct WindowsGuiPlatformServices;

impl GuiPlatformServices for WindowsGuiPlatformServices {
    fn watch_directory(
        &self,
        path: &Path,
        changed_tx: Sender<()>,
        on_event: Box<dyn Fn() + Send + 'static>,
    ) -> notify::Result<notify::RecommendedWatcher> {
        crate::platform::windows::filesystem::watch_directory(path, changed_tx, on_event)
    }

    fn scan_directory(
        &self,
        path: PathBuf,
        tx: Sender<crate::core::fs::FileItem>,
        date_style: crate::core::fs::DateStyle,
        time_format_24h: bool,
    ) {
        crate::platform::windows::filesystem::scan_dir_async(path, tx, date_style, time_format_24h);
    }

    fn calculate_folder_size(
        &self,
        path: PathBuf,
        tx: Sender<(PathBuf, u64, bool)>,
        shutdown: &std::sync::Arc<std::sync::atomic::AtomicBool>,
    ) -> bool {
        crate::platform::windows::filesystem::parallel_directory_scan(path, tx, shutdown)
    }

    fn drive_infos(&self) -> Vec<crate::core::drives::DriveInfo> {
        crate::platform::windows::drives::get_drive_infos()
    }

    fn consume_drive_list_dirty(&self) -> bool {
        crate::platform::windows::drives::consume_drive_list_dirty()
    }

    fn is_raw_physical_drive_path(&self, path: &Path) -> bool {
        crate::platform::windows::drives::is_raw_physical_drive_path(&path.to_path_buf())
    }

    fn caption_controls_width(&self) -> f32 {
        crate::platform::windows::windowsoverrides::CAPTION_CONTROLS_WIDTH
    }

    fn title_bar_height(&self) -> f32 {
        crate::platform::windows::windowsoverrides::TITLE_BAR_HEIGHT
    }

    fn clamp_dialog_size(&self, size: [f32; 2], available: egui::Vec2) -> [f32; 2] {
        crate::platform::windows::windowsoverrides::clamp_dialog_size(size, available)
    }

    fn request_repaint(&self) {
        crate::platform::windows::windowsoverrides::request_repaint();
    }

    fn request_animation_frame(&self) {
        crate::platform::windows::windowsoverrides::request_animation_frame();
    }

    fn consume_clipboard_dirty(&self) -> bool {
        crate::platform::windows::windowsoverrides::consume_clipboard_dirty()
    }

    fn mark_clipboard_dirty(&self) {
        crate::platform::windows::windowsoverrides::mark_clipboard_dirty();
    }

    fn save_manual_window_size(&self, window_handle: WindowHandle) {
        crate::platform::windows::windowsoverrides::save_manual_window_size(window_handle);
    }

    fn toggle_window_fullscreen(&self, window_handle: WindowHandle) {
        crate::platform::windows::windowsoverrides::toggle_window_fullscreen(window_handle);
    }

    fn set_window_mode(
        &self,
        window_handle: WindowHandle,
        mode: &crate::core::indexer::WindowSizeMode,
    ) {
        crate::platform::windows::windowsoverrides::set_window_mode(window_handle, mode);
    }

    fn set_window_size_keep_origin(&self, window_handle: WindowHandle, width: f32, height: f32) {
        crate::platform::windows::windowsoverrides::set_window_size_keep_origin(
            window_handle,
            width,
            height,
        );
    }

    fn clamp_window_to_monitor_work_area(&self, window_handle: WindowHandle) {
        crate::platform::windows::windowsoverrides::clamp_window_to_monitor_work_area(
            window_handle,
        );
    }

    fn show_copy_move_dialog(
        &self,
        sources: Vec<PathBuf>,
        destination: &Path,
    ) -> std::result::Result<(), String> {
        crate::platform::windows::dialogs::show_copy_move_dialog(
            sources,
            &destination.to_path_buf(),
        )
        .map_err(|error| error.to_string())
    }

    fn pointer_inside_window(&self, window_handle: WindowHandle) -> bool {
        pointer_inside_window(window_handle)
    }

    fn close_window(&self, window_handle: WindowHandle) {
        close_window(window_handle);
    }

    fn open_url(&self, url: &str) {
        open_url(url);
    }

    fn open_file(&self, path: &Path) -> bool {
        open_file(path)
    }

    fn show_properties(&self, paths: &[PathBuf]) {
        show_properties(paths);
    }

    fn rename_item(&self, source: &Path, new_name: &str) -> std::result::Result<(), String> {
        rename_item(source, new_name).map_err(|error| error.to_string())
    }

    fn move_items(
        &self,
        sources: &[PathBuf],
        target_dir: &Path,
    ) -> std::result::Result<Vec<PathBuf>, String> {
        move_items(sources, target_dir).map_err(|error| error.to_string())
    }

    fn load_context_menu(
        &self,
        paths: &[PathBuf],
        window_handle: WindowHandle,
    ) -> std::result::Result<Box<dyn ContextMenuSession>, String> {
        crate::platform::windows::shell_context_menu::ShellContextMenu::for_paths(
            paths,
            window_handle,
        )
        .map(|menu| Box::new(menu) as Box<dyn ContextMenuSession>)
        .map_err(|error| error.to_string())
    }

    fn read_clipboard_files(&self) -> ClipboardFileRead {
        match crate::platform::windows::clipboard::read_clipboard_files() {
            crate::platform::windows::clipboard::ClipboardFileRead::Files(paths) => {
                ClipboardFileRead::Files(paths)
            }
            crate::platform::windows::clipboard::ClipboardFileRead::Empty => {
                ClipboardFileRead::Empty
            }
            crate::platform::windows::clipboard::ClipboardFileRead::Unavailable => {
                ClipboardFileRead::Unavailable
            }
        }
    }

    fn is_clipboard_cut(&self) -> bool {
        crate::platform::windows::clipboard::is_clipboard_cut()
    }

    fn set_clipboard_files(
        &self,
        window_handle: Option<WindowHandle>,
        paths: &[PathBuf],
        cut: bool,
    ) -> bool {
        crate::platform::windows::clipboard::set_clipboard_files(window_handle, paths, cut)
    }

    fn clear_clipboard_files(&self, window_handle: Option<WindowHandle>) {
        crate::platform::windows::clipboard::clear_clipboard_files(window_handle);
    }

    fn copy_text_to_clipboard(&self, window_handle: Option<WindowHandle>, text: &str) -> bool {
        crate::platform::windows::clipboard::copy_text_to_clipboard(window_handle, text)
    }

    fn start_file_operation(
        &self,
        kind: FileOperationKind,
        sources: Vec<PathBuf>,
        owner: Option<WindowHandle>,
        progress: Sender<FileOperationProgress>,
        cancel: Arc<AtomicBool>,
        notify: Arc<dyn Fn() + Send + Sync>,
    ) {
        let (native_tx, native_rx) = crossbeam_channel::unbounded();
        let native_kind = match kind {
            FileOperationKind::Delete { allow_undo } => {
                crate::platform::windows::files::FileOpKind::Delete { allow_undo }
            }
            FileOperationKind::Move { destination } => {
                crate::platform::windows::files::FileOpKind::Move { dest: destination }
            }
            FileOperationKind::Copy { destination } => {
                crate::platform::windows::files::FileOpKind::Copy { dest: destination }
            }
        };
        crate::platform::windows::files::file_op_async(
            native_kind,
            sources,
            owner,
            native_tx,
            cancel,
            notify,
        );
        std::thread::spawn(move || {
            while let Ok(message) = native_rx.recv() {
                let converted = match message {
                    crate::platform::windows::files::FileOpProgress::Started => {
                        FileOperationProgress::Started
                    }
                    crate::platform::windows::files::FileOpProgress::Progress { total, done } => {
                        FileOperationProgress::Progress { total, done }
                    }
                    crate::platform::windows::files::FileOpProgress::Item { name } => {
                        FileOperationProgress::Item { name }
                    }
                    crate::platform::windows::files::FileOpProgress::Finished {
                        cancelled,
                        error,
                    } => FileOperationProgress::Finished { cancelled, error },
                };
                if progress.send(converted).is_err() {
                    break;
                }
            }
        });
    }

    fn restore_paths(&self, pidls: Vec<Vec<u8>>) -> std::result::Result<(), String> {
        crate::platform::windows::files::restore_paths_native(pidls)
            .map_err(|error| error.to_string())
    }

    fn resolve_shortcut_target(&self, path: &Path) -> Option<PathBuf> {
        crate::platform::windows::files::resolve_shortcut_target(path)
    }

    fn file_type_name(&self, extension: &str, cache: &mut HashMap<String, String>) -> String {
        crate::platform::windows::files::get_file_type_name(extension, cache).to_string()
    }

    fn new_file_templates(&self) -> Vec<NewFileTemplate> {
        crate::platform::windows::shell_new::cached_shell_new_templates()
    }
}

pub fn show_properties(paths: &[PathBuf]) {
    if paths.is_empty() {
        return;
    }

    if paths.len() == 1 {
        let path = wide(&paths[0].to_string_lossy());
        let verb = wide("properties");
        unsafe {
            let mut info = SHELLEXECUTEINFOW {
                cbSize: std::mem::size_of::<SHELLEXECUTEINFOW>() as u32,
                fMask: SEE_MASK_INVOKEIDLIST,
                lpVerb: PCWSTR(verb.as_ptr()),
                lpFile: PCWSTR(path.as_ptr()),
                nShow: SW_SHOW.0,
                ..Default::default()
            };
            let _ = ShellExecuteExW(&mut info);
        }
    } else if let Some(data_object) = create_data_object(paths) {
        unsafe {
            let _ = windows::Win32::UI::Shell::SHMultiFileProperties(&data_object, 0);
        }
    }
}

pub fn create_data_object(paths: &[PathBuf]) -> Option<IDataObject> {
    let (parent, children) = split_parent(paths)?;

    unsafe {
        let parent_w = wide(&parent.to_string_lossy());
        let parent_pidl = ILCreateFromPathW(PCWSTR(parent_w.as_ptr()));
        if parent_pidl.is_null() {
            return None;
        }

        let mut child_pidls: Vec<*const ITEMIDLIST> = Vec::new();
        let mut full_pidls: Vec<*mut ITEMIDLIST> = Vec::new();

        for child in children {
            let full = parent.join(child);
            let wide_path = wide(&full.to_string_lossy());
            let full_pidl = ILCreateFromPathW(PCWSTR(wide_path.as_ptr()));
            if !full_pidl.is_null() {
                child_pidls.push(ILFindLastID(full_pidl));
                full_pidls.push(full_pidl);
            }
        }

        let result = SHCreateDataObject(Some(parent_pidl), Some(&child_pidls), None).ok();
        for full_pidl in full_pidls {
            CoTaskMemFree(Some(full_pidl as _));
        }
        CoTaskMemFree(Some(parent_pidl as _));
        result
    }
}

fn split_parent(paths: &[PathBuf]) -> Option<(PathBuf, Vec<PathBuf>)> {
    if paths.is_empty() {
        return None;
    }

    let parent = paths[0].parent()?.to_path_buf();
    if !paths
        .iter()
        .all(|path| path.parent() == Some(parent.as_path()))
    {
        return None;
    }

    let children = paths
        .iter()
        .filter_map(|path| path.file_name().map(PathBuf::from))
        .collect();
    Some((parent, children))
}

fn wide(value: &str) -> Vec<u16> {
    OsStr::new(value)
        .encode_wide()
        .chain(std::iter::once(0))
        .collect()
}

#[cfg(test)]
#[path = "../../../tests/unit/platform_services.rs"]
mod tests;
