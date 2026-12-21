use crate::core::i18n::I18n;
use crate::core::indexer::{
    load_app_settings, load_favorites, load_tags, load_theme_settings,
    load_window_position_on_start, load_window_was_maximized_on_start,
};
use crate::core::platform_services::ClipboardFileRead;
use crate::core::plugins::PluginManager;
use crate::core::utils::tabs::update_tab_infos_cache;
use crate::gui::dragdrop::{DragDropBackend, DropTargets};
use crate::gui::services::GuiPlatformServices;
use crate::gui::theme::{
    ThemeMode, apply_font_to_context, apply_theme, get_default_palette, get_palette, set_palette,
};
use crate::gui::utils::{SortColumn, sort_files_by_keys};
use crate::gui::windows::containers::enums::ItemViewerAction;
use crate::gui::windows::containers::explorer::draw_tab_content;
use crate::gui::windows::containers::sidebar::draw_sidebar;
use crate::gui::windows::containers::structs::{
    FavoriteItem, FileOpState, ItemViewerColumnState, ItemViewerFolderSizeState,
    ItemViewerNavBarAction, RenameState, SidebarAction, SplitSide, TabInfo, TabState, TabsAction,
    TagsState, UpdateWindow,
};
use crate::gui::windows::containers::tabs::draw_tabs;
use crate::gui::windows::containers::tags::{
    draw_delete_confirmation_popup, draw_tag_picker_popup, draw_tags,
};
use crate::gui::windows::containers::topbar::draw_topbar;
use crate::gui::windows::mainwindow_imp::{
    apply_directory_settings_to_view, directory_settings_snapshot_for_view, draw_file_op_window,
    font_needs_reload, handle_draw_customizetheme_window, handle_pending_actions,
    persist_directory_settings_snapshot,
};
use crate::gui::windows::structs::{
    AboutWindow, AppSettings, Navigation, SettingsWindow, SidebarState, ThemeCustomizer,
};
use crate::platform::WindowHandle;
use crate::platform::windows::icons::IconCache;
use crate::platform::windows::launch::take_forwarded_paths;
use crate::platform::windows::windowsoverrides::{
    apply_window_override, apply_window_theme, handle_draw_windows_buttons, install_wndproc,
    set_window_position,
};
use eframe::egui;
use std::collections::HashMap;
use std::collections::HashSet;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::AtomicBool;
use std::time::Instant;

const WINDOW_TITLE_SUFFIX: &str = " - EdenExplorer";

pub struct MainWindow {
    // MainWindow General Variables
    pub(crate) theme: ThemeMode,
    pub(crate) theme_dirty: bool,
    applied_font_name: Option<String>,
    theme_save_pending: bool,
    pub(crate) window_override_set: bool,
    pub(crate) theme_customizer: ThemeCustomizer,
    pub(crate) settings_window: SettingsWindow,
    pub(crate) about_window: AboutWindow,
    pub(crate) update_window: UpdateWindow,
    pub(crate) dropped_files: Vec<PathBuf>,
    pub(crate) external_drag_to_internal_hover: bool,
    pub(crate) dropped_files_pending_ui_refresh: bool,
    pub(crate) shutdown: Arc<AtomicBool>,
    pub(crate) window_handle: Option<WindowHandle>,
    pub(crate) platform_services: Arc<dyn GuiPlatformServices>,
    pub(crate) display_file_explorer: bool,
    pub(crate) sidebar_collapsed: bool,

    // File Explorer Variables (per-tab/per-view state lives on TabState/TabView)
    pub(crate) tabs: Vec<TabState>,
    pub(crate) active_tab: usize,
    pub(crate) tab_infos_cache: Vec<TabInfo>,
    pub(crate) tab_infos_dirty: bool,
    pub(crate) tab_scroll_offset: f32,
    pub(crate) pending_tab_scroll_id: Option<u64>,
    pub(crate) window_title: String,
    pub(crate) focused_split: SplitSide,
    pub(crate) next_tab_id: u64,
    pub(crate) folder_sizes: HashMap<PathBuf, ItemViewerFolderSizeState>,
    pub(crate) rename_state: Option<RenameState>,
    pub(crate) dragdrop: Option<Box<dyn DragDropBackend>>,
    pub(crate) file_type_cache: HashMap<String, String>,
    pub(crate) tags_state: TagsState,
    pub(crate) file_op: Option<FileOpState>,
    pub(crate) clipboard_paths: Vec<PathBuf>,
    pub(crate) clipboard_set: HashSet<PathBuf>,
    pub(crate) clipboard_is_cut: bool,
    pub(crate) clipboard_has_files: bool,
    pub(crate) file_size_text_cache: HashMap<PathBuf, (u64, String)>,
    pub(crate) folder_size_text_cache: HashMap<PathBuf, (u64, bool, String)>,
    pub(crate) drive_size_text_cache: HashMap<PathBuf, (u64, u64, String)>,
    pub(crate) column_settings_save_due: Option<Instant>,

    // Sidebar Variables
    pub(crate) sidebar_state: SidebarState,

    // Misc. Variables
    pub(crate) icon_cache: Option<IconCache>,
    pub(crate) icon_cache_needs_invalidation: bool,

    // i18n
    pub(crate) i18n: I18n,
    pub(crate) plugins: PluginManager,
}

// Maps a system locale tag (e.g. `zh-HK`) to a bundled locale.
// Traditional-Chinese regions must be matched before the generic `zh` arm.
fn default_locale_for_system(system_locale: &str) -> &'static str {
    match system_locale {
        l if l.starts_with("ja") => "ja-JP",
        l if l.starts_with("id") => "id-ID",
        l if l.starts_with("zh-HK") => "zh-HK",
        l if l.starts_with("zh-TW") => "zh-TW",
        l if l.starts_with("zh") => "zh-CN",
        _ => "en-US",
    }
}

impl Default for MainWindow {
    fn default() -> Self {
        // Load saved settings
        let (
            folder_scanning_enabled,
            show_hidden_files_folders,
            show_item_viewer_icons,
            show_file_extensions,
            windows_context_menu_enabled,
            extra_actions_bar,
            window_size_mode,
            start_path,
            saved_theme,
            pinned_tabs,
            remember_open_tabs,
            unremembered_tabs,
            remembered_active_tab,
            time_format_24h,
            sort_column,
            sort_ascending,
            language,
            date_style,
            item_viewer_file_column_order,
            item_viewer_drive_column_order,
            recycle_bin_column_order,
            item_viewer_file_column_sizes,
            item_viewer_drive_column_sizes,
            recycle_bin_column_sizes,
            directory_settings,
            hotkey_values,
        ) = load_app_settings();
        let loaded_settings = AppSettings {
            folder_scanning_enabled,
            show_hidden_files_folders,
            show_item_viewer_icons,
            show_file_extensions,
            windows_context_menu_enabled,
            extra_actions_bar,
            window_size_mode: window_size_mode.clone(),
            start_path: Some(start_path.clone()), // important
            pinned_tabs: pinned_tabs.clone(),
            remember_open_tabs,
            unremembered_tabs,
            remembered_active_tab,
            time_format_24h,
            date_style,
            sort_column,
            sort_ascending,
            language,
            item_viewer_file_column_order,
            item_viewer_drive_column_order,
            recycle_bin_column_order,
            item_viewer_file_column_sizes,
            item_viewer_drive_column_sizes,
            recycle_bin_column_sizes,
            directory_settings,
            hotkey_values: if hotkey_values.len() == crate::gui::windows::settings::HOTKEYS.len() {
                hotkey_values
            } else {
                crate::gui::windows::settings::default_hotkey_values()
            },
        };

        let system_locale = sys_locale::get_locale().unwrap_or_else(|| "en-US".to_string());

        let default_locale = default_locale_for_system(&system_locale);

        let pinned_tabs = pinned_tabs;
        let mut tabs = Vec::new();
        let mut next_tab_id = 1;

        if pinned_tabs.is_empty() {
            tabs.push(TabState::new(
                next_tab_id,
                Navigation::new(start_path),
                loaded_settings.sort_column,
                loaded_settings.sort_ascending,
            ));
            tabs.last_mut().unwrap().primary_view.column_state = ItemViewerColumnState::from_orders(
                loaded_settings.item_viewer_file_column_order.clone(),
                loaded_settings.item_viewer_drive_column_order.clone(),
                loaded_settings.recycle_bin_column_order.clone(),
                loaded_settings.item_viewer_file_column_sizes.clone(),
                loaded_settings.item_viewer_drive_column_sizes.clone(),
                loaded_settings.recycle_bin_column_sizes.clone(),
            );
            next_tab_id += 1;
        } else {
            for path in &pinned_tabs {
                tabs.push(TabState::new(
                    next_tab_id,
                    Navigation::new(path.clone()),
                    loaded_settings.sort_column,
                    loaded_settings.sort_ascending,
                ));
                tabs.last_mut().unwrap().primary_view.column_state =
                    ItemViewerColumnState::from_orders(
                        loaded_settings.item_viewer_file_column_order.clone(),
                        loaded_settings.item_viewer_drive_column_order.clone(),
                        loaded_settings.recycle_bin_column_order.clone(),
                        loaded_settings.item_viewer_file_column_sizes.clone(),
                        loaded_settings.item_viewer_drive_column_sizes.clone(),
                        loaded_settings.recycle_bin_column_sizes.clone(),
                    );
                next_tab_id += 1;
            }
        }

        let active_tab = if loaded_settings.remember_open_tabs {
            loaded_settings
                .remembered_active_tab
                .as_ref()
                .and_then(|path| {
                    tabs.iter()
                        .position(|tab| tab.primary_view.nav.current == *path)
                })
                .unwrap_or(0)
        } else {
            0
        };

        let mut app = Self {
            tabs,
            active_tab,
            tab_infos_cache: Vec::new(),
            tab_infos_dirty: true,

            tab_scroll_offset: 0.0,
            pending_tab_scroll_id: None,
            window_title: String::new(),
            focused_split: SplitSide::Primary,
            next_tab_id,
            folder_sizes: HashMap::new(),

            sidebar_state: SidebarState::default(),

            rename_state: None,
            theme: match saved_theme.as_deref() {
                Some("light") => ThemeMode::Light,
                Some("dark") | _ => ThemeMode::Dark,
            },
            display_file_explorer: true,
            sidebar_collapsed: false,
            theme_dirty: true,
            applied_font_name: None,
            theme_save_pending: false,
            window_override_set: false,
            dragdrop: None,
            icon_cache: None,
            icon_cache_needs_invalidation: false,

            file_type_cache: HashMap::new(),
            tags_state: load_tags()
                .map(TagsState::from_snapshot)
                .unwrap_or_default(),
            file_op: None,
            theme_customizer: Default::default(),
            settings_window: Default::default(),
            about_window: Default::default(),
            update_window: Default::default(),
            dropped_files: Vec::new(), // Files dropped from external drag and drop
            external_drag_to_internal_hover: false, // Whether external drag is hovering over the item viewer
            dropped_files_pending_ui_refresh: false,
            shutdown: Arc::new(AtomicBool::new(false)),

            window_handle: None,
            platform_services: crate::platform::gui_platform_services(),
            clipboard_paths: Vec::new(),
            clipboard_set: HashSet::new(),
            clipboard_is_cut: false,
            clipboard_has_files: false,
            file_size_text_cache: HashMap::new(),
            folder_size_text_cache: HashMap::new(),
            drive_size_text_cache: HashMap::new(),
            column_settings_save_due: None,

            i18n: I18n::new(default_locale),
            plugins: PluginManager::start(),
        };

        let lang = if loaded_settings.language.is_empty() {
            default_locale
        } else {
            loaded_settings.language.as_str()
        };

        app.i18n.set_locale(lang);
        app.settings_window.current_settings = loaded_settings;

        let current_settings = app.settings_window.current_settings.clone();
        for tab in &mut app.tabs {
            apply_directory_settings_to_view(&mut tab.primary_view, &current_settings);
            if let Some(split) = tab.split_view.as_mut() {
                apply_directory_settings_to_view(split, &current_settings);
            }
        }

        match load_theme_settings() {
            Some((light, dark, light_preset_name, dark_preset_name)) => {
                set_palette(ThemeMode::Light, light);
                set_palette(ThemeMode::Dark, dark);
                app.theme_customizer.light_preset_name = light_preset_name;
                app.theme_customizer.dark_preset_name = dark_preset_name;
            }
            None => {
                let light = get_default_palette(ThemeMode::Light);
                let dark = get_default_palette(ThemeMode::Dark);

                set_palette(ThemeMode::Light, light);
                set_palette(ThemeMode::Dark, dark);
            }
        }

        app.theme_customizer.light_palette = get_palette(ThemeMode::Light);
        app.theme_customizer.dark_palette = get_palette(ThemeMode::Dark);
        let stored = load_favorites('C');
        if stored.is_empty() {
            app.sidebar_state.favorites = app.default_favorites();
            app.persist_favorites();
        } else {
            app.sidebar_state.favorites = stored
                .into_iter()
                .map(|path| {
                    let path = PathBuf::from(path);
                    let label = path
                        .file_name()
                        .map(|n| n.to_string_lossy().to_string())
                        .unwrap_or_else(|| path.display().to_string());
                    FavoriteItem { path, label }
                })
                .collect();
        }
        app.load_path();
        app
    }
}

impl MainWindow {
    pub fn new_with_paths(paths: Vec<PathBuf>) -> Self {
        let mut app = Self::default();
        if !paths.is_empty() {
            app.open_startup_paths(&paths);
        }
        app
    }

    pub fn mark_tab_infos_dirty(&mut self) {
        self.tab_infos_dirty = true;
    }

    pub fn active_tab(&self) -> &TabState {
        &self.tabs[self.active_tab]
    }

    pub fn active_tab_mut(&mut self) -> &mut TabState {
        &mut self.tabs[self.active_tab]
    }
}

impl eframe::App for MainWindow {
    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        get_palette(self.theme)
            .application_bg_color
            .to_normalized_gamma_f32()
    }

    fn ui(&mut self, ui: &mut egui::Ui, frame: &mut eframe::Frame) {
        self.plugins.poll();
        while let Some((request_id, results)) = self.plugins.take_search_result() {
            self.apply_virtual_search_results(request_id, results);
        }
        while let Some(action) = self.plugins.take_command_result() {
            match action {
                crate::plugin_protocol::PluginAction::Notify { message } => {
                    self.settings_window.plugin_notification = Some(message);
                }
                crate::plugin_protocol::PluginAction::PromptSearch {
                    title,
                    provider_id,
                    initial_query,
                } => {
                    self.open_virtual_search_tab(title, provider_id, initial_query);
                }
                crate::plugin_protocol::PluginAction::OpenResults {
                    title,
                    provider_id,
                    results,
                } => {
                    self.open_virtual_results_tab(title, provider_id, results);
                }
            }
        }
        if self.plugins.has_pending_requests() {
            ui.ctx()
                .request_repaint_after(std::time::Duration::from_millis(50));
        }
        // The watcher thread wakes the UI on each event; no idle heartbeat.
        self.refresh_changed_directories(ui.ctx());

        {
            let forwarded_paths = take_forwarded_paths();
            for path in &forwarded_paths {
                self.open_new_tab(path.clone());
            }
            if !forwarded_paths.is_empty() {
                self.load_path();
            }
        }

        let nav = &self.active_tab().view(self.focused_split).nav;
        let title = crate::core::utils::tabs::tab_title_for(nav, &self.i18n) + WINDOW_TITLE_SUFFIX;
        if self.window_title != title {
            ui.ctx()
                .send_viewport_cmd(egui::ViewportCommand::Title(title.clone()));
            self.window_title = title;
        }

        let palette = get_palette(self.theme);

        if self.window_handle.is_none() {
            if let Some(window_handle) =
                crate::platform::windows::windowsoverrides::get_hwnd_from_frame(frame)
            {
                self.window_handle = Some(window_handle);

                unsafe {
                    if let Err(e) = install_wndproc(window_handle) {
                        eprintln!("Failed to install wndproc: {}", e);
                    }
                }

                self.dragdrop = Some(Box::new(
                    crate::platform::windows::dragdrop::WindowsDragDropBackend::new(Some(
                        window_handle,
                    )),
                ));
            } else {
                eprintln!("Failed to get HWND on first frame");
            }
        }

        if !self.window_override_set {
            if let Some(window_handle) = self.window_handle {
                apply_window_override(window_handle, &palette);

                let was_maximized = load_window_was_maximized_on_start();
                let configured_mode = &self.settings_window.current_settings.window_size_mode;
                let should_maximize = was_maximized
                    || matches!(
                        configured_mode,
                        crate::core::indexer::WindowSizeMode::FullScreen
                    );

                // The native viewport already applied the maximized state.
                // Avoid calling ShowWindow again here, which causes a visible
                // normal-to-maximized flash during startup.
                if !should_maximize {
                    self.platform_services
                        .set_window_mode(window_handle, configured_mode);

                    if let Some((x, y)) = load_window_position_on_start() {
                        set_window_position(window_handle, x, y);
                    }

                    self.platform_services
                        .clamp_window_to_monitor_work_area(window_handle);
                }

                self.window_override_set = true;
            }
        }

        // Main layout: sidebar + tabs column
        let mut pending_action: Option<ItemViewerAction> = None;
        let mut drop_targets = DropTargets::default();
        let dragdrop = self.dragdrop.as_deref();
        let native_drag_active = dragdrop
            .map(|backend| backend.is_drag_active())
            .unwrap_or(false);
        let native_inbound_drag_active = dragdrop
            .map(|backend| backend.is_inbound_drag_active())
            .unwrap_or(false);
        let drag_hover_target = dragdrop.and_then(|backend| backend.hovered_drop_target());
        let drag_active = {
            let tab = self.active_tab();
            tab.primary_view.drag_state.active
                || tab
                    .split_view
                    .as_ref()
                    .map(|v| v.drag_state.active)
                    .unwrap_or(false)
        } || native_drag_active;
        if let Some(backend) = dragdrop {
            backend.set_scale_factor(ui.ctx().pixels_per_point());
        }

        if self.theme_dirty {
            apply_theme(ui.ctx(), self.theme);
            if font_needs_reload(&mut self.applied_font_name, &palette.font_name) {
                apply_font_to_context(ui.ctx(), &palette);
            }
            if let Some(window_handle) = self.window_handle {
                apply_window_theme(window_handle, &palette);
            }
            self.theme_dirty = false;
        }

        if self.platform_services.consume_clipboard_dirty() {
            match self.platform_services.read_clipboard_files() {
                ClipboardFileRead::Files(paths) => {
                    self.clipboard_is_cut = self.platform_services.is_clipboard_cut();
                    self.clipboard_has_files = !paths.is_empty();
                    self.clipboard_set = paths.iter().cloned().collect();
                    self.clipboard_paths = paths;
                }
                ClipboardFileRead::Empty => {
                    self.clipboard_paths.clear();
                    self.clipboard_set.clear();
                    self.clipboard_is_cut = false;
                    self.clipboard_has_files = false;
                }
                // Preserve the last known clipboard state when another process is temporarily
                // using the clipboard. The next clipboard update will refresh it.
                ClipboardFileRead::Unavailable => {}
            }
        }

        // Increase scroll speed for the explorer view.
        // Only over the main (background) layer: windows, popups and the theme
        // editor keep egui's native scroll speed.
        let pointer_over_background = ui.ctx().input(|i| i.pointer.hover_pos()).is_none_or(|pos| {
            ui.ctx()
                .layer_id_at(pos)
                .is_none_or(|l| l.order == egui::Order::Background)
        });
        if pointer_over_background {
            ui.ctx().input_mut(|i| {
                i.smooth_scroll_delta *= 6.0;
            });
        }

        if self.icon_cache.is_none() {
            self.icon_cache = Some(IconCache::new(ui.ctx().clone()));
        }

        let icon_cache = self.icon_cache.take().unwrap();
        if self.icon_cache_needs_invalidation {
            icon_cache.invalidate_all();
            self.icon_cache_needs_invalidation = false;
        }

        // Main layout: sidebar + tabs column
        let mut topbar_action = None;
        let mut sidebar_action: Option<SidebarAction> = None;
        let mut tabs_action: Option<TabsAction> = None;
        let mut tabbar_action = None;
        let mut secondary_tabbar_action: Option<ItemViewerNavBarAction> = None;
        let mut secondary_pending_action: Option<ItemViewerAction> = None;
        let mut tags_changed = false;
        let has_split = self.tabs[self.active_tab].split_view.is_some();

        let offset = egui::vec2(8.0, 8.0);

        egui::CentralPanel::default().show(ui, |ui| {
            // CentralPanel available rect
            let rect = ui.min_rect();

            // Shift it to compensate for Windows inset
            let rect = rect.translate(-offset);

            ui.scope_builder(
                egui::UiBuilder::new().max_rect(rect),
                |ui| {
                let avail = ui.available_size();

                ui.allocate_ui_with_layout(
                    avail,
                    egui::Layout::left_to_right(egui::Align::Min),
                    |ui| {
                        // --- Sidebar column ---
                        let collapsed_width = 38.0;
                        let sidebar_width_min = 140.0;
                        let explorer_min_width = 200.0;
                        let sidebar_width_max =
                            (avail.x - explorer_min_width).max(sidebar_width_min);
                        let sidebar_width = if self.sidebar_collapsed {
                            collapsed_width
                        } else {
                            self.sidebar_state
                                .sidebar_default_width
                                .max(sidebar_width_min)
                                .min(sidebar_width_max)
                        };

                        let sidebar_frame = egui::Frame::NONE
                            .stroke(egui::Stroke::new(1.0, palette.borders_default));

                        ui.allocate_ui_with_layout(
                            egui::vec2(sidebar_width, ui.available_height() + 15.5),
                            egui::Layout::top_down(egui::Align::Min),
                            |ui| {
                                egui::Frame::NONE.show(ui, |ui| {
                                    ui.add_space(8.0);
                                    topbar_action = Some(draw_topbar(
                                        ui,
                                        &self.i18n,
                                        self.theme == ThemeMode::Dark,
                                        self.display_file_explorer,
                                        self.sidebar_collapsed,
                                        self.window_handle,
                                        &palette,
                                        has_split,
                                    ));
                                });
                                if !self.sidebar_collapsed {
                                    sidebar_frame.show(ui, |ui| {
                                        sidebar_action = Some(draw_sidebar(
                                            ui,
                                            &self.i18n,
                                            &icon_cache,
                                            &mut self.sidebar_state,
                                            &palette,
                                            drag_active,
                                            drag_hover_target.clone(),
                                        ));
                                    });
                                }
                            },
                        );

                        // --- Separator handle (drawn on top, no extra allocation), only when expanded ---
                        if !self.sidebar_collapsed {
                            let separator_width = 6.0;
                            let separator_rect = egui::Rect::from_min_size(
                                egui::pos2(sidebar_width - separator_width / 2.0, 0.0),
                                egui::vec2(separator_width, ui.available_height()),
                            );

                            let separator_response =
                                ui.allocate_rect(separator_rect, egui::Sense::click_and_drag());

                            if separator_response.hovered() || separator_response.dragged() {
                                ui.ctx().set_cursor_icon(egui::CursorIcon::ResizeHorizontal);

                                let handle_height = 25.0;
                                let handle_width = 6.0;
                                let center_y = ui.available_height() / 2.0;

                                let handle_rect = egui::Rect::from_center_size(
                                    egui::pos2(sidebar_width, center_y), // exactly on sidebar right edge
                                    egui::vec2(handle_width, handle_height),
                                );

                                ui.painter().rect_filled(
                                    handle_rect,
                                    handle_width / 2.0,
                                    palette.button_seperator_handle_fill,
                                );
                            }

                            if separator_response.dragged() {
                                self.sidebar_state.sidebar_default_width =
                                    (self.sidebar_state.sidebar_default_width
                                        + separator_response.drag_delta().x)
                                        .max(sidebar_width_min)
                                        .min(sidebar_width_max);
                            }
                        }

                        // --- Explorer column ---
                        if self.display_file_explorer {
                            update_tab_infos_cache(
                                &self.tabs,
                                &mut self.tab_infos_cache,
                                &mut self.tab_infos_dirty,
                                &self.settings_window,
                                &self.i18n,
                            );

                            ui.allocate_ui_with_layout(
                                egui::vec2(ui.available_width(), ui.available_height()),
                                egui::Layout::top_down(egui::Align::Min),
                                |ui| {
                                    let active_id = self.tabs[self.active_tab].id;

                                    egui::Frame::NONE.show(ui, |ui| {
                                        let topbar_rect = ui.allocate_exact_size(
                                            egui::vec2(ui.available_width(), 32.0),
                                            egui::Sense::hover(),
                                        ).0;

                                        // -------------------------
                                        // Tabs
                                        // -------------------------

                                        let tabs_rect = egui::Rect::from_min_size(
                                            topbar_rect.min + egui::vec2(0.0, 4.0),
                                            egui::vec2(topbar_rect.width(), 24.0),
                                        );

                                        let scroll_to_id = self.pending_tab_scroll_id;

                                        ui.scope_builder(
                                            egui::UiBuilder::new().max_rect(tabs_rect),
                                            |ui| {
                                                tabs_action = Some(draw_tabs(
                                                    ui,
                                                    &self.i18n,
                                                    &self.tab_infos_cache,
                                                    self.tab_scroll_offset,
                                                    active_id,
                                                    &palette,
                                                    self.window_handle,
                                                    scroll_to_id,
                                                    drag_active,
                                                    drag_hover_target.clone(),
                                                ));
                                            },
                                        );

                                        if scroll_to_id.is_some() {
                                            self.pending_tab_scroll_id = None;
                                        }

                                        // -------------------------
                                        // Window controls
                                        // -------------------------

                                        let controls_width = self.platform_services.caption_controls_width();

                                        let viewport_rect = ui.ctx().viewport_rect();

                                        let controls_rect = egui::Rect::from_min_size(
                                            egui::pos2(
                                                viewport_rect.right() - controls_width,
                                                topbar_rect.top(),
                                            ),
                                            egui::vec2(controls_width, self.platform_services.title_bar_height()),
                                        );

                                        ui.scope_builder(
                                            egui::UiBuilder::new().max_rect(controls_rect),
                                            |ui| {
                                                ui.with_layout(
                                                    egui::Layout::right_to_left(egui::Align::Min),
                                                    |ui| {
                                                        handle_draw_windows_buttons(&self.i18n, ui, self.window_handle, &palette);
                                                    },
                                                );
                                            },
                                        );
                                    });
                                    let container = egui::Frame::NONE
                                        .stroke(egui::Stroke::NONE)
                                        .fill(egui::Color32::TRANSPARENT)
                                        .inner_margin(egui::Margin {
                                            left: 3,
                                            right: 0,
                                            top: 0,
                                            bottom: 0,
                                        });

                                    container.show(ui, |ui| {
                                        if has_split {
                                            let split_rect = ui.available_rect_before_wrap();
                                            let (split_rect, _) = ui.allocate_exact_size(
                                                split_rect.size(),
                                                egui::Sense::hover(),
                                            );
                                            let split_width = split_rect.width();
                                            let split_height = split_rect.height();
                                            const SPLIT_GAP: f32 = 8.0;
                                            let primary_width = ((split_width - SPLIT_GAP) * 0.5).floor();
                                            let secondary_width =
                                                (split_width - primary_width - SPLIT_GAP).max(0.0);
                                            let primary_rect = egui::Rect::from_min_size(
                                                split_rect.min,
                                                egui::vec2(primary_width, split_height),
                                            );

                                            let secondary_rect = egui::Rect::from_min_size(
                                                egui::pos2(
                                                    primary_rect.right() + SPLIT_GAP,
                                                    split_rect.top(),
                                                ),
                                                egui::vec2(secondary_width, split_height),
                                            );

                                            let (pointer_pos, primary_clicked) = ui.ctx().input(|i| {
                                                (
                                                    i.pointer.interact_pos(),
                                                    i.pointer.primary_clicked(),
                                                )
                                            });

                                            if primary_clicked {
                                                if let Some(pos) = pointer_pos {
                                                    let in_primary = primary_rect.contains(pos);
                                                    let in_secondary = secondary_rect.contains(pos);

                                                    if in_primary {
                                                        self.focused_split = SplitSide::Primary;
                                                    } else if in_secondary {
                                                        self.focused_split = SplitSide::Secondary;
                                                    }
                                                }
                                            }

                                            let primary_focused = self.focused_split == SplitSide::Primary;
                                            let secondary_focused = !primary_focused;

                                            ui.scope_builder(
                                                egui::UiBuilder::new().max_rect(primary_rect),
                                                |ui| {
                                                ui.set_clip_rect(primary_rect);
                                                ui.push_id("pane_0", |ui| {
                                                    ui.allocate_ui_with_layout(
                                                        ui.available_size(),
                                                        egui::Layout::top_down(egui::Align::Min),
                                                        |ui| {
                                                            if primary_focused {
                                                                let accent_rect =
                                                                    ui.available_rect_before_wrap();
                                                                ui.painter().hline(
                                                                    accent_rect.x_range(),
                                                                    accent_rect.top(),
                                                                    egui::Stroke::new(
                                                                        2.0,
                                                                        palette.borders_active,
                                                                    ),
                                                                );
                                                            }
                                                            ui.add_space(2.0);

                                                            let tab_id = self.tabs[self.active_tab].id;
                                                            let is_favorited = self
                                                                .sidebar_state
                                                                .favorites
                                                                .iter()
                                                                .any(|fav| {
                                                                    fav.path
                                                                        == self.tabs
                                                                            [self.active_tab]
                                                                            .primary_view
                                                                            .nav
                                                                            .current
                                                                });
                                                            let (a, b) = draw_tab_content(
                                                                ui,
                                                                &self.i18n,
                                                                &icon_cache,
                                                                &palette,
                                                                self.window_handle,
                                                                &mut self.tabs[self.active_tab]
                                                                    .primary_view,
                                                                tab_id,
                                                                is_favorited,
                                                                &self.folder_sizes,
                                                                self.clipboard_has_files,
                                                                &self.clipboard_set,
                                                                self.clipboard_is_cut,
                                                                self.settings_window
                                                                    .current_settings
                                                                    .show_hidden_files_folders,
                                                                self.settings_window
                                                                    .current_settings
                                                                    .show_item_viewer_icons,
                                                                self.settings_window.current_settings.show_file_extensions,
                                                                self.settings_window.current_settings.extra_actions_bar,
                                                                &mut self.rename_state,
                                                                &mut self.file_type_cache,
                                                                &mut self.file_size_text_cache,
                                                                &mut self.folder_size_text_cache,
                                                                &mut self.drive_size_text_cache,
                                                                &mut self.external_drag_to_internal_hover,
                                                                drag_active,
                                                                native_inbound_drag_active,
                                                                drag_hover_target.clone(),
                                                                &mut self.tags_state,
                                                                &mut self.theme_customizer,
                                                                &mut self.settings_window,
                                                                &mut self.plugins,
                                                                self.platform_services.as_ref(),
                                                                &mut drop_targets,
                                                                primary_focused,
                                                            );
                                                            tabbar_action = a;
                                                            pending_action = b;
                                                            let snapshot =
                                                                directory_settings_snapshot_for_view(
                                                                    &self.tabs[self.active_tab]
                                                                        .primary_view,
                                                                );
                                                            let _ =
                                                                persist_directory_settings_snapshot(
                                                                    &mut self
                                                                        .settings_window
                                                                        .current_settings
                                                                        .directory_settings,
                                                                    snapshot,
                                                                );
                                                        },
                                                    );
                                                });
                                            });

                                            ui.scope_builder(
                                                egui::UiBuilder::new().max_rect(secondary_rect),
                                                |ui| {
                                                ui.set_clip_rect(secondary_rect);
                                                ui.push_id("pane_1", |ui| {
                                                    ui.allocate_ui_with_layout(
                                                        ui.available_size(),
                                                        egui::Layout::top_down(egui::Align::Min),
                                                        |ui| {
                                                            if secondary_focused {
                                                                let accent_rect =
                                                                    ui.available_rect_before_wrap();
                                                                ui.painter().hline(
                                                                    accent_rect.x_range(),
                                                                    accent_rect.top(),
                                                                    egui::Stroke::new(
                                                                        2.0,
                                                                        palette.borders_active,
                                                                    ),
                                                                );
                                                            }
                                                            ui.add_space(2.0);

                                                            let tab_id = self.tabs[self.active_tab].id;
                                                            let is_favorited = self.tabs
                                                                [self.active_tab]
                                                                .split_view
                                                                .as_ref()
                                                                .map(|v| {
                                                                    self.sidebar_state
                                                                        .favorites
                                                                        .iter()
                                                                        .any(|fav| {
                                                                            fav.path
                                                                                == v.nav.current
                                                                        })
                                                                })
                                                                .unwrap_or(false);
                                                            let (a, b) = draw_tab_content(
                                                                ui,
                                                                &self.i18n,
                                                                &icon_cache,
                                                                &palette,
                                                                self.window_handle,
                                                                self.tabs[self.active_tab]
                                                                    .split_view
                                                                    .as_mut()
                                                                    .unwrap(),
                                                                tab_id,
                                                                is_favorited,
                                                                &self.folder_sizes,
                                                                self.clipboard_has_files,
                                                                &self.clipboard_set,
                                                                self.clipboard_is_cut,
                                                                self.settings_window
                                                                    .current_settings
                                                                    .show_hidden_files_folders,
                                                                self.settings_window
                                                                    .current_settings
                                                                    .show_item_viewer_icons,
                                                                self.settings_window.current_settings.show_file_extensions,
                                                                self.settings_window.current_settings.extra_actions_bar,
                                                                &mut self.rename_state,
                                                                &mut self.file_type_cache,
                                                                &mut self.file_size_text_cache,
                                                                &mut self.folder_size_text_cache,
                                                                &mut self.drive_size_text_cache,
                                                                &mut self.external_drag_to_internal_hover,
                                                                drag_active,
                                                                native_inbound_drag_active,
                                                                drag_hover_target.clone(),
                                                                &mut self.tags_state,
                                                                &mut self.theme_customizer,
                                                                &mut self.settings_window,
                                                                &mut self.plugins,
                                                                self.platform_services.as_ref(),
                                                                &mut drop_targets,
                                                                secondary_focused,
                                                            );
                                                            secondary_tabbar_action = a;
                                                            secondary_pending_action = b;
                                                            let snapshot =
                                                                directory_settings_snapshot_for_view(
                                                                    self.tabs[self.active_tab]
                                                                        .split_view
                                                                        .as_ref()
                                                                        .unwrap(),
                                                                );
                                                            let _ =
                                                                persist_directory_settings_snapshot(
                                                                    &mut self
                                                                        .settings_window
                                                                        .current_settings
                                                                        .directory_settings,
                                                                    snapshot,
                                                                );
                                                        },
                                                    );
                                                });
                                            });
                                        } else {
                                            let tab_id = self.tabs[self.active_tab].id;
                                            let is_favorited =
                                                self.sidebar_state.favorites.iter().any(|fav| {
                                                    fav.path
                                                        == self.tabs[self.active_tab]
                                                            .primary_view
                                                            .nav
                                                            .current
                                                });
                                            let (a, b) = draw_tab_content(
                                                ui,
                                                &self.i18n,
                                                &icon_cache,
                                                &palette,
                                                self.window_handle,
                                                &mut self.tabs[self.active_tab].primary_view,
                                                tab_id,
                                                is_favorited,
                                                &self.folder_sizes,
                                                self.clipboard_has_files,
                                                &self.clipboard_set,
                                                self.clipboard_is_cut,
                                                self.settings_window
                                                    .current_settings
                                                    .show_hidden_files_folders,
                                                self.settings_window
                                                    .current_settings
                                                    .show_item_viewer_icons,
                                                                self.settings_window.current_settings.show_file_extensions,
                                                self.settings_window.current_settings.extra_actions_bar,
                                                &mut self.rename_state,
                                                &mut self.file_type_cache,
                                                &mut self.file_size_text_cache,
                                                &mut self.folder_size_text_cache,
                                                &mut self.drive_size_text_cache,
                                                &mut self.external_drag_to_internal_hover,
                                                drag_active,
                                                native_inbound_drag_active,
                                                drag_hover_target.clone(),
                                                &mut self.tags_state,
                                                &mut self.theme_customizer,
                                                &mut self.settings_window,
                                                            &mut self.plugins,
                                                self.platform_services.as_ref(),
                                                &mut drop_targets,
                                                true,
                                            );
                                            tabbar_action = a;
                                            pending_action = b;
                                            let snapshot =
                                                directory_settings_snapshot_for_view(
                                                    &self.tabs[self.active_tab].primary_view,
                                                );
                                            let _ = persist_directory_settings_snapshot(
                                                &mut self
                                                    .settings_window
                                                    .current_settings
                                                    .directory_settings,
                                                snapshot,
                                            );
                                        }
                                    });
                                },
                            );
                        } else if draw_tags(
                            ui,
                            &self.i18n,
                            &icon_cache,
                            &palette,
                            self.window_handle,
                            &mut self.tags_state,
                        ) {
                            tags_changed = true;
                        }

                        if let Some(tags_action) = self.tags_state.pending_action.take() {
                            pending_action = Some(tags_action);
                        }

                        if draw_delete_confirmation_popup(
                            ui.ctx(),
                            &self.i18n,
                            &palette,
                            &mut self.tags_state,
                        ) {
                            tags_changed = true;
                        }
                    },
                );
            });
        });

        if let Some(backend) = self.dragdrop.as_ref() {
            backend.update_drop_targets(drop_targets.clone());
        }

        // ItemViewer emits the drop action itself when the source and target
        // are the same view. For split views, the target pane has a different
        // DragState, so handle the cross-pane release here using the shared
        // drop target collected from both panes.
        let has_navigation_drop_target = tabbar_action
            .as_ref()
            .and_then(|action| action.move_files_to_breadcrumb_dir.as_ref())
            .is_some()
            || secondary_tabbar_action
                .as_ref()
                .and_then(|action| action.move_files_to_breadcrumb_dir.as_ref())
                .is_some()
            || tabs_action
                .as_ref()
                .and_then(|action| action.move_files_to_tab_dir.as_ref())
                .is_some()
            || sidebar_action
                .as_ref()
                .and_then(|action| action.move_files_to_sidebar_dir.as_ref())
                .is_some();

        if !native_drag_active
            && !has_navigation_drop_target
            && ui.ctx().input(|input| input.pointer.primary_released())
        {
            let source_items = if self.tabs[self.active_tab].primary_view.drag_state.active {
                self.tabs[self.active_tab]
                    .primary_view
                    .drag_state
                    .source_items
                    .clone()
            } else if self.tabs[self.active_tab]
                .split_view
                .as_ref()
                .is_some_and(|view| view.drag_state.active)
            {
                self.tabs[self.active_tab]
                    .split_view
                    .as_ref()
                    .map(|view| view.drag_state.source_items.clone())
                    .unwrap_or_default()
            } else {
                Vec::new()
            };

            let open_in_new_tabs = tabs_action
                .as_ref()
                .is_some_and(|a| a.open_dragged_in_new_tabs);
            if open_in_new_tabs && !source_items.is_empty() {
                // Released on the empty part of the tab row: open each dragged folder
                // in its own tab instead of moving anything.
                // Clear the drag state on the source tab first: open_new_tab switches
                // the active tab, so clearing afterwards would hit the new tab instead.
                let source_tab = &mut self.tabs[self.active_tab];
                source_tab.primary_view.drag_state.active = false;
                source_tab.primary_view.drag_state.start_pos = None;
                source_tab.primary_view.drag_state.source_items.clear();
                if let Some(split) = source_tab.split_view.as_mut() {
                    split.drag_state.active = false;
                    split.drag_state.start_pos = None;
                    split.drag_state.source_items.clear();
                }
                for path in source_items.iter().filter(|p| p.is_dir()) {
                    self.open_new_tab(path.clone());
                }
                self.load_path();
                self.save_remembered_tabs_if_enabled();
            } else if !source_items.is_empty() {
                let pointer_pos = ui.ctx().input(|input| input.pointer.interact_pos());
                let target_dir = drop_targets.item_target.target.clone().or_else(|| {
                    drop_targets
                        .item_background_targets
                        .iter()
                        .find(|region| {
                            pointer_pos
                                .zip(region.rect)
                                .is_some_and(|(pos, rect)| rect.contains(pos))
                        })
                        .and_then(|region| region.target.clone())
                });

                if let Some(target_dir) = target_dir {
                    pending_action = Some(ItemViewerAction::MoveItems {
                        sources: source_items,
                        target_dir,
                    });
                }

                // The release belongs to the internal drag even when target
                // hit-testing missed the second pane. Always clear both states
                // so a failed drop cannot leave the drag ghost stuck forever.
                self.tabs[self.active_tab].primary_view.drag_state.active = false;
                self.tabs[self.active_tab].primary_view.drag_state.start_pos = None;
                self.tabs[self.active_tab]
                    .primary_view
                    .drag_state
                    .source_items
                    .clear();
                if let Some(split) = self.tabs[self.active_tab].split_view.as_mut() {
                    split.drag_state.active = false;
                    split.drag_state.start_pos = None;
                    split.drag_state.source_items.clear();
                }
            }
        }

        if pending_action.is_none() {
            let dropped_paths: Vec<PathBuf> = ui.ctx().input(|i| {
                i.raw
                    .dropped_files
                    .iter()
                    .filter_map(|file| file.path.clone())
                    .collect()
            });
            if !dropped_paths.is_empty() {
                pending_action = Some(ItemViewerAction::FilesDropped(dropped_paths));
            }
        }

        let primary_drag_active = self.tabs[self.active_tab].primary_view.drag_state.active;
        if pending_action.is_none() && primary_drag_active && !native_drag_active {
            let pointer_inside = self.window_handle.is_none_or(|window_handle| {
                self.platform_services.pointer_inside_window(window_handle)
            });

            if !pointer_inside {
                if let Some(backend) = self.dragdrop.as_ref() {
                    if backend.begin_file_drag(
                        &self.tabs[self.active_tab]
                            .primary_view
                            .drag_state
                            .source_items,
                    ) {
                        let view = &mut self.tabs[self.active_tab].primary_view;
                        view.drag_state.active = false;
                        view.drag_state.start_pos = None;
                        view.drag_state.source_items.clear();
                        self.load_path();
                    }
                }
            }
        }

        let primary_drag_sources = if self.tabs[self.active_tab]
            .primary_view
            .drag_state
            .source_items
            .is_empty()
        {
            None
        } else {
            Some(
                self.tabs[self.active_tab]
                    .primary_view
                    .drag_state
                    .source_items
                    .clone(),
            )
        };
        let secondary_drag_sources = self.tabs[self.active_tab]
            .split_view
            .as_ref()
            .and_then(|v| {
                if v.drag_state.source_items.is_empty() {
                    None
                } else {
                    Some(v.drag_state.source_items.clone())
                }
            });
        let tabs_drag_sources = primary_drag_sources
            .clone()
            .or_else(|| secondary_drag_sources.clone());
        let sidebar_drag_sources = primary_drag_sources
            .clone()
            .or_else(|| secondary_drag_sources.clone());
        let primary_move_target = tabbar_action
            .as_ref()
            .and_then(|a| a.move_files_to_breadcrumb_dir.as_ref())
            .is_some()
            || tabs_action
                .as_ref()
                .and_then(|a| a.move_files_to_tab_dir.as_ref())
                .is_some()
            || sidebar_action
                .as_ref()
                .and_then(|a| a.move_files_to_sidebar_dir.as_ref())
                .is_some();
        let secondary_move_target = secondary_tabbar_action
            .as_ref()
            .and_then(|a| a.move_files_to_breadcrumb_dir.as_ref())
            .is_some();

        self.handle_directory_batch_recieve(ui.ctx());
        self.handle_file_op_progress(ui.ctx());
        self.handle_directory_size_updates(ui.ctx());
        self.handle_throttle_size_requests(ui.ctx());
        self.handle_topbar_action(topbar_action);
        self.handle_sidebar_action(sidebar_action, sidebar_drag_sources.as_deref());
        self.handle_tabs_action(tabs_action, tabs_drag_sources.as_deref());

        // Route each view's breadcrumb actions with focus pinned to that view for the
        // duration of the call, since the shared handlers resolve via self.focused_split.
        let restore_focus = self.focused_split;
        if tabbar_action.is_some() {
            self.focused_split = SplitSide::Primary;
            self.handle_tabbar_action(tabbar_action, primary_drag_sources.as_deref());
        }
        if secondary_tabbar_action.is_some() {
            self.focused_split = SplitSide::Secondary;
            self.handle_tabbar_action(secondary_tabbar_action, secondary_drag_sources.as_deref());
        }
        self.focused_split = restore_focus;

        if primary_move_target {
            let view = &mut self.tabs[self.active_tab].primary_view;
            view.drag_state.active = false;
            view.drag_state.start_pos = None;
            view.drag_state.source_items.clear();
        }
        if secondary_move_target {
            if let Some(split) = self.tabs[self.active_tab].split_view.as_mut() {
                split.drag_state.active = false;
                split.drag_state.start_pos = None;
                split.drag_state.source_items.clear();
            }
        }

        if pending_action.is_none() {
            if let Some(command) = self
                .dragdrop
                .as_ref()
                .and_then(|backend| backend.poll_command())
            {
                pending_action = Some(match command {
                    crate::gui::dragdrop::NativeDropCommand::ImportFiles(paths) => {
                        ItemViewerAction::FilesDropped(paths)
                    }
                    crate::gui::dragdrop::NativeDropCommand::MoveFiles {
                        sources,
                        target_dir,
                    } => ItemViewerAction::MoveItems {
                        sources,
                        target_dir,
                    },
                });
            }
        }

        let restore_focus = self.focused_split;
        if pending_action.is_some() {
            self.focused_split = SplitSide::Primary;
            handle_pending_actions(pending_action, self);
        }
        if secondary_pending_action.is_some() {
            self.focused_split = SplitSide::Secondary;
            handle_pending_actions(secondary_pending_action, self);
        }
        self.focused_split = restore_focus;
        if draw_tag_picker_popup(ui.ctx(), &self.i18n, &palette, &mut self.tags_state) {
            tags_changed = true;
        }
        if let Some(state) = &self.file_op {
            if state.started {
                draw_file_op_window(ui.ctx(), &self.i18n, &palette, state);
            }
        }
        handle_draw_customizetheme_window(
            &mut self.i18n,
            ui.ctx(),
            &mut self.theme_customizer,
            &palette,
            self.theme,
            &mut self.theme_dirty,
            &mut self.theme_save_pending,
        );
        self.handle_draw_settings_window(ui.ctx(), &palette);
        self.handle_draw_about_window(ui.ctx(), &palette);
        self.handle_draw_update_window(ui.ctx(), &palette);
        self.handle_global_shortcuts(ui.ctx());

        if tags_changed {
            self.persist_tags();

            // Re-sort views if they're sorted by Tags
            for side in [SplitSide::Primary, SplitSide::Secondary] {
                if side == SplitSide::Secondary && self.active_tab().split_view.is_none() {
                    continue;
                }

                let sort_keys = self.active_tab().view(side).sort_keys.clone();
                if sort_keys.iter().any(|key| key.column == SortColumn::Tags) {
                    let tag_counts = self.tag_counts_for_sort_keys(&sort_keys);
                    sort_files_by_keys(
                        &mut self.active_tab_mut().view_mut(side).files,
                        &sort_keys,
                        &tag_counts,
                    );
                }
            }
        }

        // ✅ Step 5: Apply Deferred Refresh (IMPORTANT)
        if self.dropped_files_pending_ui_refresh {
            self.load_path();
            self.dropped_files_pending_ui_refresh = false;
        }

        self.flush_pending_column_settings_save(ui.ctx());

        self.icon_cache = Some(icon_cache);
    }
}

#[cfg(test)]
mod tests {
    use super::default_locale_for_system;

    #[test]
    fn traditional_chinese_regions_map_to_their_own_locales() {
        assert_eq!(default_locale_for_system("zh-HK"), "zh-HK");
        assert_eq!(default_locale_for_system("zh-TW"), "zh-TW");
    }

    #[test]
    fn other_chinese_locales_map_to_simplified() {
        assert_eq!(default_locale_for_system("zh-CN"), "zh-CN");
        assert_eq!(default_locale_for_system("zh-SG"), "zh-CN");
        assert_eq!(default_locale_for_system("zh"), "zh-CN");
    }

    #[test]
    fn other_locales_map_to_their_bundles() {
        assert_eq!(default_locale_for_system("ja-JP"), "ja-JP");
        assert_eq!(default_locale_for_system("id-ID"), "id-ID");
        assert_eq!(default_locale_for_system("fr-FR"), "en-US");
    }
}
