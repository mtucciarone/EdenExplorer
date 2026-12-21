use crate::core::fs::DateStyle;
use crate::gui::theme::{THEME_VERSION, ThemePalette, get_default_palette};
use crate::gui::utils::SortKey;
use crate::gui::windows::containers::enums::ItemViewerHeaderColumn;
use crate::gui::windows::containers::structs::{GalleryThumbnailSize, ItemViewerDisplayMode};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Serialize, Deserialize)]
struct FavoritesSnapshot {
    favorites: Vec<String>,
}

#[derive(Serialize, Deserialize)]
pub struct TagGroupSnapshot {
    pub id: u64,
    pub name: String,
    pub color: [u8; 4],
    pub items: Vec<PathBuf>,
}

#[derive(Serialize, Deserialize)]
pub struct TagsSnapshot {
    #[serde(default = "default_tags_version")]
    pub version: u32,
    #[serde(default = "default_next_tag_group_id")]
    pub next_group_id: u64,
    #[serde(default)]
    pub groups: Vec<TagGroupSnapshot>,
}

#[derive(Serialize, Deserialize)]
struct AppSettingsSnapshot {
    folder_scanning_enabled: bool,
    #[serde(default = "default_show_hidden_files_folders")]
    show_hidden_files_folders: bool,
    #[serde(default = "default_show_item_viewer_icons")]
    show_item_viewer_icons: bool,
    #[serde(default = "default_show_file_extensions")]
    show_file_extensions: bool,
    #[serde(default)]
    windows_context_menu_enabled: bool,
    #[serde(default)]
    extra_actions_bar: bool,
    window_size_mode: WindowSizeMode,
    pub start_path: Option<PathBuf>,
    theme: Option<String>,
    #[serde(default)]
    pinned_tabs: Vec<PathBuf>,
    #[serde(default)]
    remember_open_tabs: bool,
    #[serde(default)]
    unremembered_tabs: Vec<PathBuf>,
    #[serde(default)]
    remembered_active_tab: Option<PathBuf>,
    #[serde(default)]
    time_format_24h: bool,
    #[serde(default = "default_date_style")]
    date_style: DateStyle,
    #[serde(default = "default_sort_column")]
    sort_column: crate::gui::utils::SortColumn,
    #[serde(default)]
    sort_ascending: bool,
    #[serde(default = "default_language")]
    language: String,
    #[serde(default = "default_item_viewer_file_column_order")]
    item_viewer_file_column_order: Vec<ItemViewerHeaderColumn>,
    #[serde(default = "default_item_viewer_drive_column_order")]
    item_viewer_drive_column_order: Vec<ItemViewerHeaderColumn>,
    #[serde(default = "default_recycle_bin_column_order")]
    recycle_bin_column_order: Vec<ItemViewerHeaderColumn>,
    #[serde(default = "default_item_viewer_file_column_size")]
    item_viewer_file_column_sizes: Vec<f32>,
    #[serde(default = "default_item_viewer_drive_column_size")]
    item_viewer_drive_column_sizes: Vec<f32>,
    #[serde(default = "default_recycle_bin_column_size")]
    recycle_bin_column_sizes: Vec<f32>,
    #[serde(default)]
    directory_settings: Vec<DirectorySettingsSnapshot>,
    #[serde(default)]
    hotkey_values: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct DirectorySettingsSnapshot {
    pub directory: PathBuf,
    #[serde(default = "default_item_viewer_file_column_order")]
    pub item_viewer_file_column_order: Vec<ItemViewerHeaderColumn>,
    #[serde(default = "default_item_viewer_drive_column_order")]
    pub item_viewer_drive_column_order: Vec<ItemViewerHeaderColumn>,
    #[serde(default = "default_recycle_bin_column_order")]
    pub recycle_bin_column_order: Vec<ItemViewerHeaderColumn>,
    #[serde(default = "default_item_viewer_file_column_size")]
    pub item_viewer_file_column_sizes: Vec<f32>,
    #[serde(default = "default_item_viewer_drive_column_size")]
    pub item_viewer_drive_column_sizes: Vec<f32>,
    #[serde(default = "default_recycle_bin_column_size")]
    pub recycle_bin_column_sizes: Vec<f32>,
    #[serde(default)]
    pub filter_query: String,
    #[serde(default)]
    pub display_mode: ItemViewerDisplayMode,
    #[serde(default = "default_gallery_thumbnail_size")]
    pub gallery_thumbnail_size: GalleryThumbnailSize,
    #[serde(default = "default_sort_column")]
    pub sort_column: crate::gui::utils::SortColumn,
    #[serde(default)]
    pub sort_ascending: bool,
    #[serde(default)]
    pub sort_keys: Vec<SortKey>,
}

fn default_gallery_thumbnail_size() -> GalleryThumbnailSize {
    GalleryThumbnailSize::Medium
}

// Legacy snapshot struct for deserializing old settings with HalfScreen
#[derive(Serialize, Deserialize)]
struct LegacyAppSettingsSnapshot {
    folder_scanning_enabled: bool,
    #[serde(default)]
    windows_context_menu_enabled: bool,
    window_size_mode: LegacyWindowSizeMode,
    pub start_path: Option<PathBuf>,
    theme: Option<String>,
    #[serde(default)]
    pinned_tabs: Vec<PathBuf>,
    #[serde(default)]
    time_format_24h: bool,
    #[serde(default = "default_sort_column")]
    sort_column: crate::gui::utils::SortColumn,
    #[serde(default)]
    sort_ascending: bool,
}

impl From<LegacyAppSettingsSnapshot> for AppSettingsSnapshot {
    fn from(legacy: LegacyAppSettingsSnapshot) -> Self {
        Self {
            folder_scanning_enabled: legacy.folder_scanning_enabled,
            show_hidden_files_folders: true,
            show_item_viewer_icons: true,
            show_file_extensions: true,
            windows_context_menu_enabled: legacy.windows_context_menu_enabled,
            extra_actions_bar: false,
            window_size_mode: legacy.window_size_mode.into(),
            start_path: legacy.start_path,
            theme: legacy.theme,
            pinned_tabs: legacy.pinned_tabs,
            remember_open_tabs: false,
            unremembered_tabs: Vec::new(),
            remembered_active_tab: None,
            time_format_24h: legacy.time_format_24h,
            date_style: default_date_style(),
            sort_column: legacy.sort_column,
            sort_ascending: legacy.sort_ascending,
            language: default_language(),
            item_viewer_file_column_order: default_item_viewer_file_column_order(),
            item_viewer_drive_column_order: default_item_viewer_drive_column_order(),
            recycle_bin_column_order: default_recycle_bin_column_order(),
            item_viewer_file_column_sizes: default_item_viewer_file_column_size(),
            item_viewer_drive_column_sizes: default_item_viewer_drive_column_size(),
            recycle_bin_column_sizes: default_recycle_bin_column_size(),
            directory_settings: Vec::new(),
            hotkey_values: Vec::new(),
        }
    }
}

#[derive(Serialize, Deserialize)]
struct ThemeSettingsSnapshot {
    version: u32,
    light: ThemePalette,
    dark: ThemePalette,
    #[serde(default = "default_preset_name")]
    light_preset_name: String,
    #[serde(default = "default_preset_name")]
    dark_preset_name: String,
}

#[derive(Serialize, Deserialize)]
struct WindowPositionSnapshot {
    x: i32,
    y: i32,
}

#[derive(Serialize, Deserialize)]
struct WindowStateSnapshot {
    was_maximized: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum WindowSizeMode {
    FullScreen,
    Custom { width: f32, height: f32 },
}

// Temporary enum for deserializing old settings with HalfScreen
#[derive(Clone, Debug, Serialize, Deserialize)]
enum LegacyWindowSizeMode {
    FullScreen,
    HalfScreen,
    Custom { width: f32, height: f32 },
}

impl From<LegacyWindowSizeMode> for WindowSizeMode {
    fn from(legacy: LegacyWindowSizeMode) -> Self {
        match legacy {
            LegacyWindowSizeMode::FullScreen => WindowSizeMode::FullScreen,
            LegacyWindowSizeMode::HalfScreen => WindowSizeMode::Custom {
                width: 960.0,
                height: 540.0,
            },
            LegacyWindowSizeMode::Custom { width, height } => {
                WindowSizeMode::Custom { width, height }
            }
        }
    }
}

impl Default for WindowSizeMode {
    fn default() -> Self {
        Self::Custom {
            width: 1200.0,
            height: 800.0,
        }
    }
}

fn load_or_migrate_bincode_to_postcard<T>(path: &std::path::Path) -> Option<T>
where
    T: serde::de::DeserializeOwned + serde::Serialize,
{
    let data = std::fs::read(path).ok()?;

    // 1️⃣ Try OLD format first (bincode)
    if let Ok(v) = bincode::deserialize::<T>(&data) {
        // migrate → postcard
        if let Ok(new_bytes) = postcard::to_allocvec(&v) {
            let tmp_path = path.with_extension("tmp");

            if std::fs::write(&tmp_path, new_bytes).is_ok() {
                let _ = std::fs::rename(tmp_path, path);
            }
        }

        return Some(v);
    }

    // 2️⃣ Try NEW format (postcard)
    if let Ok(v) = postcard::from_bytes::<T>(&data) {
        return Some(v);
    }

    // 3️⃣ Corrupt
    None
}

fn default_sort_column() -> crate::gui::utils::SortColumn {
    crate::gui::utils::SortColumn::Name
}

fn default_language() -> String {
    "en-US".to_string()
}

fn default_item_viewer_file_column_order() -> Vec<ItemViewerHeaderColumn> {
    vec![
        ItemViewerHeaderColumn::Type,
        ItemViewerHeaderColumn::Size,
        ItemViewerHeaderColumn::Tags,
        ItemViewerHeaderColumn::Modified,
        ItemViewerHeaderColumn::Created,
    ]
}

fn default_item_viewer_drive_column_order() -> Vec<ItemViewerHeaderColumn> {
    vec![
        ItemViewerHeaderColumn::Type,
        ItemViewerHeaderColumn::Size,
        ItemViewerHeaderColumn::Usage,
    ]
}

fn default_recycle_bin_column_order() -> Vec<ItemViewerHeaderColumn> {
    vec![
        ItemViewerHeaderColumn::OriginalDirectory,
        ItemViewerHeaderColumn::Type,
        ItemViewerHeaderColumn::Size,
        ItemViewerHeaderColumn::Deleted,
        ItemViewerHeaderColumn::Created,
    ]
}

pub fn default_item_viewer_file_column_size() -> Vec<f32> {
    vec![180.0, 60.0, 75.0, 100.0, 100.0, 100.0]
}

pub fn default_item_viewer_drive_column_size() -> Vec<f32> {
    vec![180.0, 120.0, 150.0]
}

pub fn default_recycle_bin_column_size() -> Vec<f32> {
    vec![180.0, 200.0, 60.0, 120.0, 100.0, 100.0]
}

fn default_date_style() -> DateStyle {
    DateStyle::UsShort
}

fn default_show_hidden_files_folders() -> bool {
    true
}

fn default_show_item_viewer_icons() -> bool {
    true
}

fn default_show_file_extensions() -> bool {
    true
}

fn default_tags_version() -> u32 {
    1
}

fn default_next_tag_group_id() -> u64 {
    1
}

fn favorites_cache_path(drive: char) -> Option<PathBuf> {
    let base = dirs::data_local_dir()?;
    Some(
        base.join("ExplorerEden")
            .join("favorites")
            .join(format!("drive_{}.bin", drive)),
    )
}

fn settings_cache_path() -> Option<PathBuf> {
    let base = dirs::data_local_dir()?;
    Some(base.join("ExplorerEden").join("settings.bin"))
}

fn window_position_cache_path() -> Option<PathBuf> {
    let base = dirs::data_local_dir()?;
    Some(base.join("ExplorerEden").join("window_position.bin"))
}

fn window_state_cache_path() -> Option<PathBuf> {
    let base = dirs::data_local_dir()?;
    Some(base.join("ExplorerEden").join("window_state.bin"))
}

pub fn load_window_position_on_start() -> Option<(i32, i32)> {
    let path = window_position_cache_path()?;
    load_or_migrate_bincode_to_postcard::<WindowPositionSnapshot>(&path)
        .map(|snapshot| (snapshot.x, snapshot.y))
}

pub fn save_window_position(x: i32, y: i32) {
    let Some(path) = window_position_cache_path() else {
        return;
    };
    let _ = std::fs::create_dir_all(path.parent().unwrap());
    let snapshot = WindowPositionSnapshot { x, y };
    if let Ok(data) = postcard::to_allocvec(&snapshot) {
        let _ = std::fs::write(path, data);
    }
}

pub fn load_window_was_maximized_on_start() -> bool {
    let Some(path) = window_state_cache_path() else {
        return false;
    };
    load_or_migrate_bincode_to_postcard::<WindowStateSnapshot>(&path)
        .map(|snapshot| snapshot.was_maximized)
        .unwrap_or(false)
}

pub fn save_window_was_maximized(was_maximized: bool) {
    let Some(path) = window_state_cache_path() else {
        return;
    };
    let _ = std::fs::create_dir_all(path.parent().unwrap());
    let snapshot = WindowStateSnapshot { was_maximized };
    if let Ok(data) = postcard::to_allocvec(&snapshot) {
        let _ = std::fs::write(path, data);
    }
}

fn theme_cache_path() -> Option<PathBuf> {
    let base = dirs::data_local_dir()?;
    Some(base.join("ExplorerEden").join("theme.bin"))
}

fn tags_cache_path() -> Option<PathBuf> {
    let base = dirs::data_local_dir()?;
    Some(base.join("ExplorerEden").join("tags.bin"))
}

pub fn load_favorites(drive: char) -> Vec<String> {
    let path = match favorites_cache_path(drive) {
        Some(path) => path,
        None => return Vec::new(),
    };

    load_or_migrate_bincode_to_postcard::<FavoritesSnapshot>(&path)
        .map(|s| s.favorites)
        .unwrap_or_default()
}

pub fn save_favorites(drive: char, favorites: &[String]) {
    let path = match favorites_cache_path(drive) {
        Some(path) => path,
        None => return,
    };
    let _ = std::fs::create_dir_all(path.parent().unwrap());
    let snapshot = FavoritesSnapshot {
        favorites: favorites.to_vec(),
    };
    if let Ok(data) = postcard::to_allocvec(&snapshot) {
        let _ = std::fs::write(path, data);
    }
}

pub fn load_tags() -> Option<TagsSnapshot> {
    let path = tags_cache_path()?;
    load_or_migrate_bincode_to_postcard::<TagsSnapshot>(&path)
}

pub fn save_tags(snapshot: &TagsSnapshot) {
    let path = match tags_cache_path() {
        Some(path) => path,
        None => return,
    };
    let _ = std::fs::create_dir_all(path.parent().unwrap());
    if let Ok(data) = postcard::to_allocvec(snapshot) {
        let _ = std::fs::write(path, data);
    }
}

pub fn load_windows_size_mode_on_start() -> WindowSizeMode {
    let path = match settings_cache_path() {
        Some(path) => path,
        None => return WindowSizeMode::default(),
    };

    let snapshot =
        load_or_migrate_bincode_to_postcard::<AppSettingsSnapshot>(&path).or_else(|| {
            load_or_migrate_bincode_to_postcard::<LegacyAppSettingsSnapshot>(&path).map(Into::into)
        });

    let snapshot = match snapshot {
        Some(s) => s,
        None => return WindowSizeMode::default(),
    };

    snapshot.window_size_mode
}

pub fn load_app_settings() -> (
    bool,
    bool,
    bool,
    bool,
    bool,
    bool,
    WindowSizeMode,
    PathBuf,
    Option<String>,
    Vec<PathBuf>,
    bool,
    Vec<PathBuf>,
    Option<PathBuf>,
    bool,
    crate::gui::utils::SortColumn,
    bool,
    String,
    DateStyle,
    Vec<ItemViewerHeaderColumn>,
    Vec<ItemViewerHeaderColumn>,
    Vec<ItemViewerHeaderColumn>,
    Vec<f32>,
    Vec<f32>,
    Vec<f32>,
    Vec<DirectorySettingsSnapshot>,
    Vec<String>,
) {
    let default_path = crate::platform::path_service().my_pc_path();

    let path = match settings_cache_path() {
        Some(path) => path,
        None => return default_app_settings(default_path),
    };

    let snapshot =
        load_or_migrate_bincode_to_postcard::<AppSettingsSnapshot>(&path).or_else(|| {
            load_or_migrate_bincode_to_postcard::<LegacyAppSettingsSnapshot>(&path).map(Into::into)
        });

    let snapshot = match snapshot {
        Some(s) => s,
        None => return default_app_settings(default_path),
    };

    (
        snapshot.folder_scanning_enabled,
        snapshot.show_hidden_files_folders,
        snapshot.show_item_viewer_icons,
        snapshot.show_file_extensions,
        snapshot.windows_context_menu_enabled,
        snapshot.extra_actions_bar,
        snapshot.window_size_mode,
        snapshot.start_path.unwrap_or(default_path),
        snapshot.theme,
        snapshot.pinned_tabs,
        snapshot.remember_open_tabs,
        snapshot.unremembered_tabs,
        snapshot.remembered_active_tab,
        snapshot.time_format_24h,
        snapshot.sort_column,
        snapshot.sort_ascending,
        snapshot.language,
        snapshot.date_style,
        snapshot.item_viewer_file_column_order,
        snapshot.item_viewer_drive_column_order,
        snapshot.recycle_bin_column_order,
        snapshot.item_viewer_file_column_sizes,
        snapshot.item_viewer_drive_column_sizes,
        snapshot.recycle_bin_column_sizes,
        snapshot.directory_settings,
        snapshot.hotkey_values,
    )
}

fn default_app_settings(
    default_path: PathBuf,
) -> (
    bool,
    bool,
    bool,
    bool,
    bool,
    bool,
    WindowSizeMode,
    PathBuf,
    Option<String>,
    Vec<PathBuf>,
    bool,
    Vec<PathBuf>,
    Option<PathBuf>,
    bool,
    crate::gui::utils::SortColumn,
    bool,
    String,
    DateStyle,
    Vec<ItemViewerHeaderColumn>,
    Vec<ItemViewerHeaderColumn>,
    Vec<ItemViewerHeaderColumn>,
    Vec<f32>,
    Vec<f32>,
    Vec<f32>,
    Vec<DirectorySettingsSnapshot>,
    Vec<String>,
) {
    (
        true,
        true,
        true,
        true,
        false,
        false,
        WindowSizeMode::default(),
        default_path,
        None,
        Vec::new(),
        false,
        Vec::new(),
        None,
        false,
        crate::gui::utils::SortColumn::Name,
        true,
        default_language(),
        DateStyle::default(),
        default_item_viewer_file_column_order(),
        default_item_viewer_drive_column_order(),
        default_recycle_bin_column_order(),
        default_item_viewer_file_column_size(),
        default_item_viewer_drive_column_size(),
        default_recycle_bin_column_size(),
        Vec::new(),
        crate::gui::windows::settings::default_hotkey_values(),
    )
}

pub fn save_app_settings(
    folder_scanning_enabled: bool,
    show_hidden_files_folders: bool,
    show_item_viewer_icons: bool,
    show_file_extensions: bool,
    windows_context_menu_enabled: bool,
    extra_actions_bar: bool,
    window_size_mode: &WindowSizeMode,
    start_path: &Option<PathBuf>,
    theme: Option<&str>,
    pinned_tabs: &[PathBuf],
    remember_open_tabs: bool,
    unremembered_tabs: &[PathBuf],
    remembered_active_tab: Option<&PathBuf>,
    time_format_24h: bool,
    sort_column: crate::gui::utils::SortColumn,
    sort_ascending: bool,
    language: &str,
    date_style: DateStyle,
    item_viewer_file_column_order: &[ItemViewerHeaderColumn],
    item_viewer_drive_column_order: &[ItemViewerHeaderColumn],
    recycle_bin_column_order: &[ItemViewerHeaderColumn],
    item_viewer_file_column_sizes: &[f32],
    item_viewer_drive_column_sizes: &[f32],
    recycle_bin_column_sizes: &[f32],
    directory_settings: &[DirectorySettingsSnapshot],
    hotkey_values: &[String],
) {
    let path = match settings_cache_path() {
        Some(path) => path,
        None => return,
    };
    let _ = std::fs::create_dir_all(path.parent().unwrap());
    let snapshot = AppSettingsSnapshot {
        folder_scanning_enabled,
        show_hidden_files_folders,
        show_item_viewer_icons,
        show_file_extensions,
        windows_context_menu_enabled,
        extra_actions_bar,
        window_size_mode: window_size_mode.clone(),
        start_path: start_path.clone(),
        theme: theme.map(|s| s.to_string()),
        pinned_tabs: pinned_tabs.to_vec(),
        remember_open_tabs,
        unremembered_tabs: unremembered_tabs.to_vec(),
        remembered_active_tab: remembered_active_tab.cloned(),
        time_format_24h,
        date_style,
        sort_column,
        sort_ascending,
        language: language.to_string(),
        item_viewer_file_column_order: item_viewer_file_column_order.to_vec(),
        item_viewer_drive_column_order: item_viewer_drive_column_order.to_vec(),
        recycle_bin_column_order: recycle_bin_column_order.to_vec(),
        item_viewer_file_column_sizes: item_viewer_file_column_sizes.to_vec(),
        item_viewer_drive_column_sizes: item_viewer_drive_column_sizes.to_vec(),
        recycle_bin_column_sizes: recycle_bin_column_sizes.to_vec(),
        directory_settings: directory_settings.to_vec(),
        hotkey_values: hotkey_values.to_vec(),
    };
    if let Ok(data) = postcard::to_allocvec(&snapshot) {
        let _ = std::fs::write(path, data);
    }
}

pub fn load_theme_settings() -> Option<(ThemePalette, ThemePalette, String, String)> {
    let path = theme_cache_path()?;

    // Load the current format.
    if let Some(snapshot) = load_or_migrate_bincode_to_postcard::<ThemeSettingsSnapshot>(&path) {
        if snapshot.version == THEME_VERSION {
            return Some((
                snapshot.light,
                snapshot.dark,
                snapshot.light_preset_name,
                snapshot.dark_preset_name,
            ));
        }
    }

    // Migrate the previous format (version 10).
    if let Some(legacy) = load_or_migrate_bincode_to_postcard::<LegacyThemeSettingsSnapshot>(&path)
    {
        if legacy.version == 10 {
            let snapshot = ThemeSettingsSnapshot {
                version: THEME_VERSION,
                light: legacy.light.clone(),
                dark: legacy.dark.clone(),
                light_preset_name: "Eden".to_string(),
                dark_preset_name: "Eden".to_string(),
            };

            if let Ok(data) = postcard::to_allocvec(&snapshot) {
                let _ = std::fs::write(&path, data);
            }

            return Some((
                legacy.light,
                legacy.dark,
                "Eden".to_string(),
                "Eden".to_string(),
            ));
        }
    }

    eprintln!("Theme version mismatch or corruption. Resetting.");
    reset_theme_to_defaults();
    None
}

fn default_preset_name() -> String {
    "Eden".to_string()
}

// Previous theme snapshot format (version 10).
#[derive(Serialize, Deserialize)]
struct LegacyThemeSettingsSnapshot {
    version: u32,
    light: ThemePalette,
    dark: ThemePalette,
}

pub fn save_theme_settings(
    light: &ThemePalette,
    dark: &ThemePalette,
    light_preset_name: &str,
    dark_preset_name: &str,
) {
    let Some(path) = theme_cache_path() else {
        return;
    };

    let _ = std::fs::create_dir_all(path.parent().unwrap());

    let snapshot = ThemeSettingsSnapshot {
        version: THEME_VERSION,
        light: light.clone(),
        dark: dark.clone(),
        light_preset_name: light_preset_name.to_string(),
        dark_preset_name: dark_preset_name.to_string(),
    };

    if let Ok(data) = postcard::to_allocvec(&snapshot) {
        let _ = std::fs::write(path, data);
    }
}

// Resets theme settings to defaults by deleting the corrupted theme file
fn reset_theme_to_defaults() {
    if let Some(path) = theme_cache_path() {
        // Remove the corrupted theme file
        if let Err(e) = std::fs::remove_file(&path) {
            eprintln!("Failed to remove corrupted theme file: {}", e);
        } else {
            eprintln!("Corrupted theme file removed. Will use defaults on next startup.");
        }

        // Save fresh default themes
        let light_default = get_default_palette(crate::gui::theme::ThemeMode::Light);
        let dark_default = get_default_palette(crate::gui::theme::ThemeMode::Dark);
        save_theme_settings(&light_default, &dark_default, "Eden", "Eden");
    }
}

#[cfg(test)]
#[path = "../../tests/unit/indexer.rs"]
mod tests;
