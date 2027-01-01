use crate::core::drives::DriveInfo;
use crate::core::fs::{DateStyle, FileItem};
use crate::core::platform_services::{
    ClipboardFileRead, FileOperationKind, FileOperationProgress, NewFileTemplate,
};
use crate::platform::WindowHandle;
use crossbeam_channel::Sender;
use notify::RecommendedWatcher;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;

#[derive(Clone, Debug)]
pub struct ContextMenuItem {
    pub action_id: u32,
    pub label: String,
    pub disabled: bool,
    pub children: Vec<ContextMenuItem>,
    pub send_to_path: Option<PathBuf>,
}

pub trait ContextMenuSession {
    fn items(&self) -> &[ContextMenuItem];
    fn invoke_item(
        &self,
        window_handle: WindowHandle,
        item: &ContextMenuItem,
    ) -> Result<(), String>;
    fn show_native(&self, window_handle: WindowHandle) -> Result<(), String>;
}

pub trait GuiPlatformServices: Send + Sync {
    fn watch_directory(
        &self,
        path: &Path,
        changed_tx: Sender<()>,
        on_event: Box<dyn Fn() + Send + 'static>,
    ) -> notify::Result<RecommendedWatcher>;
    fn scan_directory(
        &self,
        path: PathBuf,
        tx: Sender<FileItem>,
        date_style: DateStyle,
        time_format_24h: bool,
    );
    fn calculate_folder_size(
        &self,
        path: PathBuf,
        tx: Sender<(PathBuf, u64, bool)>,
        shutdown: &std::sync::Arc<std::sync::atomic::AtomicBool>,
    ) -> bool;
    fn drive_infos(&self) -> Vec<DriveInfo>;
    fn consume_drive_list_dirty(&self) -> bool;
    fn is_raw_physical_drive_path(&self, path: &Path) -> bool;
    fn caption_controls_width(&self) -> f32;
    fn title_bar_height(&self) -> f32;
    fn clamp_dialog_size(&self, size: [f32; 2], available: egui::Vec2) -> [f32; 2];
    fn request_repaint(&self);
    fn request_animation_frame(&self);
    fn consume_clipboard_dirty(&self) -> bool;
    fn mark_clipboard_dirty(&self);
    fn save_manual_window_size(&self, window_handle: WindowHandle);
    fn toggle_window_fullscreen(&self, window_handle: WindowHandle);
    fn set_window_mode(
        &self,
        window_handle: WindowHandle,
        mode: &crate::core::indexer::WindowSizeMode,
    );
    fn set_window_size_keep_origin(&self, window_handle: WindowHandle, width: f32, height: f32);
    fn clamp_window_to_monitor_work_area(&self, window_handle: WindowHandle);
    fn show_copy_move_dialog(
        &self,
        sources: Vec<PathBuf>,
        destination: &Path,
    ) -> Result<(), String>;
    fn pointer_inside_window(&self, window_handle: WindowHandle) -> bool;
    fn close_window(&self, window_handle: WindowHandle);
    fn open_url(&self, url: &str);
    fn open_file(&self, path: &Path) -> bool;
    fn show_properties(&self, paths: &[PathBuf]);
    fn rename_item(&self, source: &Path, new_name: &str) -> Result<(), String>;
    fn move_items(&self, sources: &[PathBuf], target_dir: &Path) -> Result<Vec<PathBuf>, String>;
    fn load_context_menu(
        &self,
        paths: &[PathBuf],
        window_handle: WindowHandle,
    ) -> Result<Box<dyn ContextMenuSession>, String>;
    fn read_clipboard_files(&self) -> ClipboardFileRead;
    fn is_clipboard_cut(&self) -> bool;
    fn set_clipboard_files(
        &self,
        window_handle: Option<WindowHandle>,
        paths: &[PathBuf],
        cut: bool,
    ) -> bool;
    fn clear_clipboard_files(&self, window_handle: Option<WindowHandle>);
    fn copy_text_to_clipboard(&self, window_handle: Option<WindowHandle>, text: &str) -> bool;
    fn start_file_operation(
        &self,
        kind: FileOperationKind,
        sources: Vec<PathBuf>,
        owner: Option<WindowHandle>,
        progress: Sender<FileOperationProgress>,
        cancel: Arc<std::sync::atomic::AtomicBool>,
        notify: Arc<dyn Fn() + Send + Sync>,
    );
    fn restore_paths(&self, pidls: Vec<Vec<u8>>) -> Result<(), String>;
    fn resolve_shortcut_target(&self, path: &Path) -> Option<PathBuf>;
    fn file_type_name(&self, extension: &str, cache: &mut HashMap<String, String>) -> String;
    fn new_file_templates(&self) -> Vec<NewFileTemplate>;
}
