use crate::core::drives::is_raw_physical_drive_path;
use crate::core::fs::FileItem;
use crate::core::i18n::I18n;
use crate::core::icons::IconCache;
use crate::core::utils::files::filename_has_valid_characters_realtime;
use crate::core::utils::text::{apply_eden_text_overrides, paint_truncated_text};
use crate::core::utils::widgets::{
    apply_eden_visual_overrides, clickable_icon, draw_checkbox, loading_spinner,
};
use crate::gui::icon_system::{AppIcon, paint_icon};
use crate::gui::theme::{ThemePalette, apply_checkbox_colors, error_color};
use crate::gui::utils::{
    SortColumn, SortKey, clear_clipboard_files, drive_usage_bar, format_size, get_file_type_name,
    truncate_item_text,
};
use crate::gui::windows::containers::enums::{
    ItemViewerAction, ItemViewerContextAction, ItemViewerHeaderColumn, ItemViewerNavAction,
};
use crate::gui::windows::containers::structs::{
    DragState, ExplorerState, FilterState, ItemViewerColumnFitRequest, ItemViewerColumnLayout,
    ItemViewerColumnState, ItemViewerColumnWidths, ItemViewerFolderSizeState, ItemViewerLayout,
    ItemViewerNavBarAction, RenameState,
};
use crate::gui::windows::shell_context_menu::ShellContextMenu;
use crate::gui::windows::structs::{SettingsWindow, ThemeCustomizer};
use eframe::egui;
use egui::containers::{Popup, PopupCloseBehavior};
use egui::text::{CCursor, CCursorRange};
use egui::{FontFamily, FontId};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use windows::Win32::Foundation::HWND;

const ITEM_VIEWER_COLUMN_RESIZE_ACTIVE_ID: &str = "item_viewer_column_resize_active";

pub fn set_item_viewer_column_resize_active(ui: &mut egui::Ui, active: bool) {
    ui.memory_mut(|mem| {
        mem.data
            .insert_temp(egui::Id::new(ITEM_VIEWER_COLUMN_RESIZE_ACTIVE_ID), active);
    });
}

fn item_viewer_column_resize_active(ui: &egui::Ui) -> bool {
    ui.memory(|mem| {
        mem.data
            .get_temp::<bool>(egui::Id::new(ITEM_VIEWER_COLUMN_RESIZE_ACTIVE_ID))
            .unwrap_or(false)
    })
}

pub fn draw_external_to_internal_drag_overlay(
    ui: &mut egui::Ui,
    i18n: &I18n,
    external_drag_to_internal_hover: bool,
    palette: &ThemePalette,
) {
    if external_drag_to_internal_hover {
        let rect = ui.max_rect();

        ui.painter().rect_filled(
            rect,
            egui::CornerRadius::same(palette.large_radius),
            ui.visuals().selection.bg_fill.linear_multiply(0.15),
        );

        ui.painter().text(
            rect.center(),
            egui::Align2::CENTER_CENTER,
            i18n.tr("move_to_this_folder"),
            egui::TextStyle::Heading.resolve(ui.style()),
            ui.visuals().text_color(),
        );
    }
}

pub fn compute_layout(
    _ui: &egui::Ui,
    is_drive_view: bool,
    is_recycle_bin_view: bool,
    palette: &ThemePalette,
) -> ItemViewerLayout {
    let row_padding = 2.0;
    // Height of the actual content (icon/text).
    let content_height = palette.row_height;
    // Total height allocated to each table row.
    let row_height = content_height + row_padding * 2.0;

    ItemViewerLayout {
        row_height,
        icon_size: content_height,
        header_height: row_height,
        is_drive_view,
        is_recycle_bin_view,
    }
}

pub fn handle_context_menu_actions(
    ui: &mut egui::Ui,
    i18n: &I18n,
    file: &FileItem,
    is_selected: bool,
    paste_enabled: bool,
    is_drive_view: bool,
    is_recycle_bin_view: bool,
    is_cut: bool,
    action: &mut Option<ItemViewerAction>,
    _palette: &ThemePalette,
    explorer_state: &mut ExplorerState,
    settings_window: &SettingsWindow,
    hwnd: Option<HWND>,
) {
    // Apply context-menu-specific typography
    apply_eden_visual_overrides(ui, _palette);
    apply_eden_text_overrides(ui, _palette);

    // Match Explorer behavior: right-click selects if not already selected
    if !is_selected {
        *action = Some(ItemViewerAction::ReplaceSelection(file.path.clone()));
    }

    let mut context_paths: Vec<PathBuf> = if is_selected {
        explorer_state.selected_paths.iter().cloned().collect()
    } else {
        vec![file.path.clone()]
    };
    context_paths.sort();
    context_paths.dedup();

    if is_drive_view {
        if ui.button(i18n.tr("properties")).clicked() {
            *action = Some(ItemViewerAction::Context(
                ItemViewerContextAction::Properties(context_paths.clone()),
            ));
            ui.close();
        }

        return;
    }

    if is_recycle_bin_view {
        if ui
            .add_enabled(!is_cut, egui::Button::new(i18n.tr("inputs_cut")))
            .clicked()
        {
            *action = Some(ItemViewerAction::Context(ItemViewerContextAction::Cut(
                context_paths.clone(),
            )));
            ui.close();
        }

        if ui.button(i18n.tr("recycle_bin_restore")).clicked() {
            *action = Some(ItemViewerAction::Context(ItemViewerContextAction::Restore(
                context_paths.clone(),
            )));
            ui.close();
        }

        if ui
            .button(i18n.tr("recycle_bin_delete_permanently"))
            .clicked()
        {
            *action = Some(ItemViewerAction::Context(ItemViewerContextAction::Delete {
                paths: context_paths.clone(),
                permanent: false,
            }));
            ui.close();
        }

        if ui.button(i18n.tr("properties")).clicked() {
            *action = Some(ItemViewerAction::Context(
                ItemViewerContextAction::Properties(context_paths.clone()),
            ));
            ui.close();
        }

        return;
    }

    // --- NORMAL FILE VIEW ---

    // Determine if "Open in new tab" should be enabled
    // Enable only if a single path is selected
    let enable_open_in_tab = context_paths.len() == 1;

    if ui
        .add_enabled(
            enable_open_in_tab,
            egui::Button::new(i18n.tr("inputs_newtab")),
        )
        .clicked()
    {
        if let Some(path) = context_paths.first() {
            *action = Some(ItemViewerAction::OpenInNewTab(path.clone()));
            ui.close();
        }
    }

    if ui
        .add_enabled(
            enable_open_in_tab && context_paths.first().is_some_and(|p| p.is_dir()),
            egui::Button::new(i18n.tr("inputs_opensplit")),
        )
        .clicked()
    {
        if let Some(path) = context_paths.first() {
            *action = Some(ItemViewerAction::OpenInSplitView(path.clone()));
            ui.close();
        }
    }

    let label = if context_paths.len() == 1 {
        i18n.tr("open_default_program")
    } else {
        i18n.tr("open_files_default_program")
    };

    if ui.button(i18n.tr("tag_manage")).clicked() {
        *action = Some(ItemViewerAction::Context(
            ItemViewerContextAction::ManageTags(context_paths.clone()),
        ));
        ui.close();
    }

    let all_files = context_paths.iter().all(|path| !path.is_dir());

    if ui
        .add_enabled(all_files, egui::Button::new(label))
        .clicked()
    {
        *action = Some(ItemViewerAction::OpenWithDefault(context_paths.clone()));
        ui.close();
    }

    let all_shortcuts = context_paths.iter().all(|path| {
        path.extension()
            .is_some_and(|extension| extension.eq_ignore_ascii_case("lnk"))
    });

    if ui
        .add_enabled(
            all_shortcuts,
            egui::Button::new(i18n.tr("open_file_location")),
        )
        .clicked()
    {
        *action = Some(ItemViewerAction::OpenFileLocation(context_paths.clone()));
        ui.close();
    }

    ui.separator();

    if ui
        .add_enabled(!is_cut, egui::Button::new(i18n.tr("inputs_cut")))
        .clicked()
    {
        *action = Some(ItemViewerAction::Context(ItemViewerContextAction::Cut(
            context_paths.clone(),
        )));
        ui.close();
    }
    if ui.button(i18n.tr("inputs_copy")).clicked() {
        *action = Some(ItemViewerAction::Context(ItemViewerContextAction::Copy(
            context_paths.clone(),
        )));
        ui.close();
    }
    if ui.button(i18n.tr("inputs_copy_path")).clicked() {
        *action = Some(ItemViewerAction::Context(
            ItemViewerContextAction::CopyPath(context_paths.clone()),
        ));
        ui.close();
    }
    if ui
        .add_enabled(paste_enabled, egui::Button::new(i18n.tr("inputs_paste")))
        .clicked()
    {
        *action = Some(ItemViewerAction::Context(ItemViewerContextAction::Paste));
        ui.close();
    }

    if ui.button(i18n.tr("inputs_rename")).clicked() {
        *action = Some(ItemViewerAction::StartEdit(file.path.clone()));
        ui.close();
    }

    if ui.button(i18n.tr("inputs_delete")).clicked() {
        *action = Some(ItemViewerAction::Context(ItemViewerContextAction::Delete {
            paths: context_paths.clone(),
            permanent: false,
        }));
        ui.close();
    }

    // Properties (multi-select aware)
    if ui.button(i18n.tr("properties")).clicked() {
        *action = Some(ItemViewerAction::Context(
            ItemViewerContextAction::Properties(context_paths.clone()),
        ));
        ui.close();
    }

    let selected_paths = context_paths.clone();
    let cache_miss = explorer_state
        .windows_context_menu_cache
        .as_ref()
        .map(|cache| cache.selection != selected_paths)
        .unwrap_or(true);

    if cache_miss {
        if let Some(hwnd) = hwnd {
            explorer_state.windows_context_menu_cache =
                ShellContextMenu::for_paths(&selected_paths, hwnd)
                    .map(
                        |menu| crate::gui::windows::containers::structs::WindowsContextMenuCache {
                            selection: selected_paths.clone(),
                            menu,
                        },
                    )
                    .map(Some)
                    .unwrap_or_else(|err| {
                        eprintln!("Windows menu load failed: {}", err);
                        None
                    });
        } else {
            explorer_state.windows_context_menu_cache = None;
        }
    }

    if settings_window
        .current_settings
        .windows_context_menu_enabled
        && !all_shortcuts
    {
        // The native mode owns the complete context menu. Close the egui
        // popup after the shell menu returns so only one menu is visible.
        if let (Some(hwnd), Some(cache)) =
            (hwnd, explorer_state.windows_context_menu_cache.as_ref())
        {
            if let Err(err) = cache.menu.show_native(hwnd) {
                eprintln!("Windows native menu failed: {}", err);
            }
        }
        ui.close();
        return;
    }

    // Compatibility mode keeps Eden's menu and appends the Windows shell menu
    // while preserving the shell-provided submenu hierarchy.
    ui.separator();
    if let Some(cache) = explorer_state.windows_context_menu_cache.as_ref() {
        draw_shell_menu_items(ui, cache.menu.items(), &cache.menu, hwnd, all_shortcuts);
    } else if hwnd.is_none() {
        ui.label(i18n.tr("contextmenu_windows_menu_available_missing"));
    } else {
        ui.label(i18n.tr("contextmenu_windows_menu_unavailable"));
    }
}

fn draw_shell_menu_items(
    ui: &mut egui::Ui,
    items: &[crate::gui::windows::shell_context_menu::ShellContextMenuItem],
    menu: &ShellContextMenu,
    hwnd: Option<HWND>,
    suppress_open_file_location: bool,
) {
    for item in items {
        if suppress_open_file_location
            && item
                .label
                .replace('&', "")
                .trim()
                .eq_ignore_ascii_case("Open file location")
        {
            continue;
        }

        if item.children.is_empty() {
            if ui
                .add_enabled(!item.disabled, egui::Button::new(&item.label))
                .clicked()
            {
                invoke_shell_menu_item(menu, hwnd, item);
                ui.close();
            }
        } else {
            ui.add_enabled_ui(!item.disabled, |ui| {
                ui.menu_button(&item.label, |ui| {
                    draw_shell_menu_items(
                        ui,
                        &item.children,
                        menu,
                        hwnd,
                        suppress_open_file_location,
                    );
                });
            });
        }
    }
}

fn invoke_shell_menu_item(
    menu: &ShellContextMenu,
    hwnd: Option<HWND>,
    item: &crate::gui::windows::shell_context_menu::ShellContextMenuItem,
) {
    if let Some(hwnd) = hwnd {
        if let Err(err) = menu.invoke_item(hwnd, item) {
            eprintln!("Windows menu invoke failed: {}", err);
        }
    }
}

pub fn handle_draw_col_name(
    ui: &mut egui::Ui,
    i18n: &I18n,
    file: &FileItem,
    layout: &ItemViewerLayout,
    icon_cache: &IconCache,
    is_selected: bool,
    is_cut: bool,
    palette: &ThemePalette,
    font_id: &egui::FontId,
    rename_state: &mut Option<RenameState>,
    show_item_viewer_icons: bool,
) -> Option<ItemViewerAction> {
    const TEXT_LEFT_PADDING: f32 = 2.0;
    const ICON_HORIZONTAL_PADDING: f32 = 2.0;

    let available_width = ui.available_width();

    let (rect, _) = ui.allocate_exact_size(
        egui::vec2(available_width, layout.row_height),
        egui::Sense::hover(),
    );

    // Reserve a fixed area for the icon.
    let icon_size = egui::vec2(layout.icon_size, layout.icon_size);
    let icon_area_width = icon_size.x + ICON_HORIZONTAL_PADDING * 2.0;

    let text_offset_x = if show_item_viewer_icons {
        let icon_area =
            egui::Rect::from_min_size(rect.min, egui::vec2(icon_area_width, layout.row_height));

        let icon_color = if is_cut {
            palette.icon_colored_hover.linear_multiply(0.5)
        } else {
            palette.icon_colored_hover
        };

        // Use a custom application icon for recognized folder names.
        if let Some(glyph) = icon_cache.get_custom_folder_icon(&file.path, file.is_dir) {
            paint_icon(ui, icon_area, glyph.regular(), icon_size.x, icon_color);
        } else if let Some(icon) = icon_cache.get(&file.path, file.is_dir) {
            let icon_pos = egui::pos2(
                icon_area.center().x - icon_size.x * 0.5,
                icon_area.center().y - icon_size.y * 0.5,
            );

            ui.painter().image(
                (&icon).into(),
                egui::Rect::from_min_size(icon_pos, icon_size),
                egui::Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(1.0, 1.0)),
                icon_color,
            );
        }

        icon_area_width
    } else {
        TEXT_LEFT_PADDING
    };

    let text_rect =
        egui::Rect::from_min_max(egui::pos2(rect.min.x + text_offset_x, rect.min.y), rect.max);

    let editing_path = rename_state.as_ref().map(|rs| rs.path.clone());

    if let Some(path) = editing_path {
        if path == file.path {
            return handle_editing_file_name(
                ui,
                i18n,
                file,
                is_selected,
                palette,
                text_rect,
                rename_state,
            );
        }
    }

    let text_width = available_width - text_offset_x;
    let color = get_text_color(is_selected, is_cut, palette);
    let resizing_column = item_viewer_column_resize_active(ui);
    let text_rect = egui::Rect::from_min_max(
        egui::pos2(rect.min.x + text_offset_x, rect.min.y),
        egui::pos2(rect.min.x + text_offset_x + text_width.max(0.0), rect.max.y),
    );

    if resizing_column {
        paint_truncated_text(ui, text_rect, &file.name, font_id, color, false);
    } else {
        let (display_name, _) = truncate_item_text(ui, &file.name, text_width, font_id, color);
        ui.painter().text(
            egui::pos2(text_rect.left(), text_rect.center().y),
            egui::Align2::LEFT_CENTER,
            display_name,
            font_id.clone(),
            color,
        );
    }

    None
}

pub fn handle_draw_col_type(
    ui: &mut egui::Ui,
    file: &FileItem,
    layout: &ItemViewerLayout,
    is_selected: bool,
    is_cut: bool,
    palette: &ThemePalette,
    font_id: &egui::FontId,
    file_type_cache: &mut HashMap<String, String>,
) {
    let color = get_text_color(is_selected, is_cut, palette);

    let type_text = if file.is_dir {
        "Folder"
    } else if let Some(ext) = file.path.extension().and_then(|ext| ext.to_str()) {
        get_file_type_name(ext, file_type_cache)
    } else {
        get_file_type_name("", file_type_cache)
    };

    draw_table_text(ui, layout, type_text, font_id, color);
}

pub fn handle_draw_col_size(
    ui: &mut egui::Ui,
    file: &FileItem,
    layout: &ItemViewerLayout,
    folder_sizes: &HashMap<PathBuf, ItemViewerFolderSizeState>,
    is_selected: bool,
    is_cut: bool,
    palette: &ThemePalette,
    font_id: &egui::FontId,
    file_size_text_cache: &mut HashMap<PathBuf, (u64, String)>,
    folder_size_text_cache: &mut HashMap<PathBuf, (u64, bool, String)>,
    drive_size_text_cache: &mut HashMap<PathBuf, (u64, u64, String)>,
) {
    let text_color = get_text_color(is_selected, is_cut, palette);

    if let (Some(total), Some(free)) = (file.total_space, file.free_space) {
        let key = &file.path;
        let text = if let Some((cached_total, cached_free, cached_text)) =
            drive_size_text_cache.get(key)
        {
            if *cached_total == total && *cached_free == free {
                cached_text.as_str()
            } else {
                ""
            }
        } else {
            ""
        };

        let display_text = if text.is_empty() {
            let formatted = format!("{} / {}", format_size(free), format_size(total));
            drive_size_text_cache.insert(file.path.clone(), (total, free, formatted));
            drive_size_text_cache
                .get(key)
                .map(|(_, _, t)| t.as_str())
                .unwrap_or("")
        } else {
            text
        };

        draw_table_text(ui, layout, display_text, font_id, text_color);

        return;
    }

    if file.is_dir {
        if let Some(state) = folder_sizes.get(&file.path) {
            let cached = folder_size_text_cache.get(&file.path);
            let text = match cached {
                Some((bytes, done, value)) if *bytes == state.bytes && *done == state.done => {
                    value.as_str()
                }
                _ => {
                    let label = format_size(state.bytes);
                    let value = if state.done {
                        label
                    } else {
                        format!("⏳ {}", label)
                    };
                    folder_size_text_cache
                        .insert(file.path.clone(), (state.bytes, state.done, value));
                    folder_size_text_cache
                        .get(&file.path)
                        .map(|(_, _, v)| v.as_str())
                        .unwrap_or("")
                }
            };

            draw_table_text(ui, layout, text, font_id, text_color);
        } else {
            draw_table_text(ui, layout, "—", font_id, text_color);
        }

        return;
    }

    if let Some(size) = file.file_size {
        let cached = file_size_text_cache.get(&file.path);
        let text = match cached {
            Some((cached_size, value)) if *cached_size == size => value.as_str(),
            _ => {
                let value = format_size(size);
                file_size_text_cache.insert(file.path.clone(), (size, value));
                file_size_text_cache
                    .get(&file.path)
                    .map(|(_, v)| v.as_str())
                    .unwrap_or("")
            }
        };
        draw_table_text(ui, layout, text, font_id, text_color);
    } else {
        draw_table_text(ui, layout, "—", font_id, text_color);
    }
}

pub fn handle_draw_col_modified(
    ui: &mut egui::Ui,
    file: &FileItem,
    layout: &ItemViewerLayout,
    is_selected: bool,
    is_cut: bool,
    palette: &ThemePalette,
    font_id: &egui::FontId,
) {
    if layout.is_drive_view {
        if let (Some(total), Some(free)) = (file.total_space, file.free_space) {
            let bar_height = layout.row_height * 0.85;
            let vertical_padding = (layout.row_height - bar_height) * 0.5;
            ui.add_space(vertical_padding);
            drive_usage_bar(ui, total, free, bar_height, palette);
        } else {
            draw_table_text(
                ui,
                layout,
                "—",
                font_id,
                get_text_color(is_selected, is_cut, palette),
            );
        }
    } else {
        let color = get_text_color(is_selected, is_cut, palette);

        if let Some(m) = &file.modified_time {
            draw_table_text(ui, layout, m, font_id, color);
        } else {
            draw_table_text(ui, layout, "—", font_id, color);
        }
    }
}

pub fn handle_draw_col_created(
    ui: &mut egui::Ui,
    file: &FileItem,
    layout: &ItemViewerLayout,
    is_selected: bool,
    is_cut: bool,
    palette: &ThemePalette,
    font_id: &egui::FontId,
) {
    let color = get_text_color(is_selected, is_cut, palette);

    draw_table_text(
        ui,
        layout,
        file.created_time.as_deref().unwrap_or("—"),
        font_id,
        color,
    );
}

pub fn handle_draw_col_deleted(
    ui: &mut egui::Ui,
    file: &FileItem,
    layout: &ItemViewerLayout,
    is_selected: bool,
    is_cut: bool,
    palette: &ThemePalette,
    font_id: &egui::FontId,
) {
    let color = get_text_color(is_selected, is_cut, palette);

    draw_table_text(
        ui,
        layout,
        file.deleted_time.as_deref().unwrap_or("—"),
        font_id,
        color,
    );
}

pub fn handle_draw_col_original_directory(
    ui: &mut egui::Ui,
    file: &FileItem,
    layout: &ItemViewerLayout,
    is_selected: bool,
    is_cut: bool,
    palette: &ThemePalette,
    font_id: &egui::FontId,
) {
    let color = get_text_color(is_selected, is_cut, palette);

    draw_table_text(
        ui,
        layout,
        file.original_directory.as_deref().unwrap_or("—"),
        font_id,
        color,
    );
}

pub fn get_text_color(is_selected: bool, is_cut: bool, palette: &ThemePalette) -> egui::Color32 {
    let base_color = get_row_color(is_selected, palette);
    if is_cut {
        base_color.linear_multiply(0.5)
    } else {
        base_color
    }
}

fn get_row_color(
    is_multi_selected: bool,
    palette: &crate::gui::theme::ThemePalette,
) -> egui::Color32 {
    if is_multi_selected {
        palette.item_viewer_row_text_selected
    } else {
        palette.text_normal
    }
}

pub fn handle_editing_file_name(
    ui: &mut egui::Ui,
    i18n: &I18n,
    file: &FileItem,
    is_selected: bool,
    palette: &ThemePalette,
    text_rect: egui::Rect,
    rename_state: &mut Option<RenameState>,
) -> Option<ItemViewerAction> {
    let Some(rename_state) = rename_state else {
        return None;
    };

    if rename_state.path != file.path {
        return None;
    }

    let mut action: Option<ItemViewerAction> = None;
    let mut child_ui = ui.new_child(egui::UiBuilder::new().max_rect(text_rect));

    child_ui.scope(|ui| {
        let visuals = ui.visuals_mut();

        let bg = if is_selected {
            palette.row_selected_bg
        } else {
            palette.row_bg
        };

        visuals.widgets.inactive.bg_fill = bg;
        visuals.widgets.hovered.bg_fill = bg;
        visuals.widgets.active.bg_fill = bg;
        visuals.widgets.inactive.bg_stroke.width = 0.0;
        visuals.widgets.hovered.bg_stroke.width = 0.0;
        visuals.widgets.active.bg_stroke.width = 0.0;

        visuals.override_text_color = Some(get_row_color(is_selected, palette));

        let edit_id = ui.id().with("rename_input").with(&file.path);

        // Store original length to detect changes
        let original_len = rename_state.new_name.len();

        let edit_response = ui.add(
            egui::TextEdit::singleline(&mut rename_state.new_name)
                .id(edit_id)
                .desired_width(f32::INFINITY)
                .font(FontId::new(palette.text_size, FontFamily::Proportional)),
        );

        // ✅ Focus once
        if rename_state.should_focus {
            ui.memory_mut(|mem| mem.request_focus(edit_id));
            edit_response.request_focus();
            if edit_response.has_focus() {
                rename_state.should_focus = false;
            }
        }

        // Real-time character validation
        if rename_state.new_name.len() != original_len {
            // Use the real-time validation function for each character typed
            if !filename_has_valid_characters_realtime(&rename_state.new_name) {
                // Remove invalid characters by keeping only valid ones
                let invalid_chars = ['<', '>', ':', '"', '/', '\\', '|', '?', '*'];
                let mut cleaned_name = String::new();

                for ch in rename_state.new_name.chars() {
                    if !invalid_chars.contains(&ch) {
                        cleaned_name.push(ch);
                    }
                }

                // Check for reserved names
                let reserved_names = [
                    "CON", "PRN", "AUX", "NUL", "COM1", "COM2", "COM3", "COM4", "COM5", "COM6",
                    "COM7", "COM8", "COM9", "LPT1", "LPT2", "LPT3", "LPT4", "LPT5", "LPT6", "LPT7",
                    "LPT8", "LPT9",
                ];

                let name_upper = cleaned_name.to_uppercase();
                for reserved in &reserved_names {
                    if name_upper == *reserved {
                        cleaned_name.clear(); // Clear the invalid reserved name
                    }
                }

                rename_state.new_name = cleaned_name;
                rename_state.validation_error_show = true; // Show error popup
            } else {
                // If valid, clear any existing error
                if rename_state.validation_error_show {
                    rename_state.validation_error_show = false;
                }
            }
        }

        // Show validation tooltip if error flag is set
        if rename_state.validation_error_show {
            let tooltip_text = format!(
                "{}{}{}{}{}{}{}",
                &i18n.tr("tooltip_rename_invalid_text1"),
                "\n",
                &i18n.tr("tooltip_rename_invalid_text2"),
                "\n",
                &i18n.tr("tooltip_rename_invalid_text3"),
                "\n",
                &i18n.tr("tooltip_rename_invalid_text4")
            );

            // Calculate position above the input field
            let popup_pos = egui::pos2(edit_response.rect.left(), edit_response.rect.top() - 60.0);

            // Show error message positioned above the input field
            egui::Area::new(ui.id().with("error_popup"))
                .pivot(egui::Align2::LEFT_BOTTOM)
                .current_pos(popup_pos)
                .show(ui.ctx(), |ui| {
                    ui.set_min_width(350.0);
                    let error = error_color(ui.visuals().dark_mode);
                    egui::Frame::popup(ui.style())
                        .stroke(egui::Stroke::new(1.0, error))
                        .show(ui, |ui| {
                            ui.add_space(8.0);
                            ui.vertical_centered(|ui| {
                                ui.colored_label(error, tooltip_text);
                            });
                            ui.add_space(8.0);
                        });
                });

            // TODO: Add Windows alert sound when API compatibility is resolved
        }

        // ✅ Input handling (same pattern as tabs)
        let enter = ui.input(|i| i.key_pressed(egui::Key::Enter));
        let escape = ui.input(|i| i.key_pressed(egui::Key::Escape));

        if enter {
            let new_name = rename_state.new_name.trim().to_string();

            // Clear validation error on successful action
            rename_state.validation_error_show = false;

            action = Some(ItemViewerAction::Context(
                ItemViewerContextAction::RenameRequest(file.path.clone(), new_name),
            ));
        } else if escape {
            // Clear validation error on cancel
            rename_state.validation_error_show = false;

            action = Some(ItemViewerAction::Context(
                ItemViewerContextAction::RenameCancel,
            ));
        } else if edit_response.lost_focus() {
            // Clear validation error on focus loss
            rename_state.validation_error_show = false;

            // Matches Windows Explorer: clicking away commits the rename
            let new_name = rename_state.new_name.trim().to_string();
            action = Some(ItemViewerAction::Context(
                ItemViewerContextAction::RenameRequest(file.path.clone(), new_name),
            ));
        }
    });

    action
}

pub fn draw_filter_popup(
    ui: &mut egui::Ui,
    i18n: &I18n,
    palette: &ThemePalette,
    filter_state: &mut FilterState,
) {
    let text_edit_id = ui.id().with("filter_input");
    let popup_pos = egui::pos2(ui.clip_rect().left() + 8.0, ui.clip_rect().bottom() - 44.0);

    egui::Area::new(ui.id().with("filter_popup"))
        .order(egui::Order::Foreground)
        .fixed_pos(popup_pos)
        .show(ui.ctx(), |ui| {
            egui::Frame::popup(ui.style()).show(ui, |ui| {
                let (close_button, response) = ui
                    .with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                        let close_button = clickable_icon(ui, AppIcon::X.regular(), palette)
                            .on_hover_text(
                                egui::RichText::new(i18n.tr("close"))
                                    .size(palette.tooltip_text_size)
                                    .color(palette.tooltip_text_color),
                            )
                            .on_hover_cursor(egui::CursorIcon::PointingHand)
                            .clicked();
                        let response = ui.add(
                            egui::TextEdit::singleline(&mut filter_state.query)
                                .id(text_edit_id)
                                .desired_width(200.0)
                                .font(FontId::new(
                                    palette.text_size,
                                    egui::FontFamily::Proportional,
                                )),
                        );
                        (close_button, response)
                    })
                    .inner;

                if close_button {
                    ui.memory_mut(|mem| {
                        mem.data
                            .remove::<egui::text_edit::TextEditState>(text_edit_id)
                    });
                    *filter_state = FilterState::default();
                    return;
                }

                if !filter_state.focus_requested {
                    response.request_focus();

                    // The first typed character can seed the filter before this
                    // TextEdit exists. Initialize the cursor after that seed so the
                    // next characters continue at the end instead of being inserted
                    // before it (e.g. "windows" becoming "indowsw").
                    let mut state =
                        egui::widgets::text_edit::TextEditState::load(ui.ctx(), text_edit_id)
                            .unwrap_or_default();
                    let cursor_end = CCursor::new(filter_state.query.chars().count());
                    state
                        .cursor
                        .set_char_range(Some(CCursorRange::two(cursor_end, cursor_end)));
                    state.store(ui.ctx(), text_edit_id);

                    filter_state.focus_requested = true;
                }
            });
        });
}

pub fn handle_global_actions(
    ui: &mut egui::Ui,
    files: &[FileItem],
    tabbar_action: &mut Option<ItemViewerNavBarAction>,
    rename_state: &mut Option<RenameState>,
    filter_state: &mut FilterState,
    drag_state: &mut DragState,
    explorer_state: &mut ExplorerState,
    is_cut_mode: bool,
    is_drive_view: bool,
    is_recycle_bin_view: bool,
    theme_customizer_window: &mut ThemeCustomizer,
    settings_windows: &mut SettingsWindow,
    hwnd: Option<HWND>,
) -> Option<ItemViewerAction> {
    let mut action: Option<ItemViewerAction> = None;

    let is_text_edit_active = tabbar_action
        .as_ref()
        .is_some_and(|t| t.is_breadcrumb_path_edit_active);

    if theme_customizer_window.open || settings_windows.open {
        return None;
    }

    if rename_state.is_some() || is_text_edit_active {
        return None;
    }

    if is_cut_mode {
        let cancel_called = ui.input(|i| i.key_pressed(egui::Key::Escape));
        if cancel_called {
            clear_clipboard_files(hwnd);
        }
    }

    if drag_state.active && ui.input(|i| i.key_pressed(egui::Key::Escape)) {
        drag_state.active = false;
        drag_state.source_items.clear();
        drag_state.start_pos = None;
    }

    let mut set_nav_action = |nav: ItemViewerNavAction| {
        if let Some(existing) = tabbar_action.as_mut() {
            existing.nav = Some(nav);
        } else {
            *tabbar_action = Some(ItemViewerNavBarAction {
                nav: Some(nav),
                ..Default::default()
            });
        }
    };

    if filter_state.active {
        let open_selected_items = || {
            if is_recycle_bin_view {
                return None;
            }

            let selected_files: Vec<PathBuf> = explorer_state
                .selected_paths
                .iter()
                .filter_map(|path| {
                    files
                        .iter()
                        .find(|file| &file.path == path && !file.is_dir)
                        .map(|_| path.clone())
                })
                .collect();

            let mut action = (!selected_files.is_empty())
                .then(|| ItemViewerAction::OpenWithDefault(selected_files));

            for directory in explorer_state
                .selected_paths
                .iter()
                .filter(|path| files.iter().any(|file| &file.path == *path && file.is_dir))
            {
                action = Some(ItemViewerAction::Open(directory.clone()));
            }

            action
        };

        let cancel = ui.input(|i| i.key_pressed(egui::Key::Escape));

        if cancel {
            let text_edit_id = ui.id().with("filter_input");
            ui.memory_mut(|mem| {
                mem.data
                    .remove::<egui::text_edit::TextEditState>(text_edit_id)
            });
            *filter_state = FilterState::default();
            return None;
        }

        let enter = ui.input(|input| !input.modifiers.alt && input.key_pressed(egui::Key::Enter));
        if enter {
            return open_selected_items();
        }

        let cut = ui.input(|input| input.modifiers.command && input.key_pressed(egui::Key::X));
        if cut && !is_drive_view && !explorer_state.selected_paths.is_empty() {
            return Some(ItemViewerAction::Context(ItemViewerContextAction::Cut(
                explorer_state.selected_paths.iter().cloned().collect(),
            )));
        }

        let (delete, permanent) = ui.input(|input| {
            let delete = input.key_pressed(egui::Key::Delete);
            (
                delete && !input.modifiers.ctrl,
                delete && input.modifiers.ctrl,
            )
        });
        if (delete || permanent) && !is_drive_view {
            let paths: Vec<PathBuf> = explorer_state.selected_paths.iter().cloned().collect();

            if !paths.is_empty() {
                return Some(ItemViewerAction::Context(ItemViewerContextAction::Delete {
                    paths,
                    permanent,
                }));
            }
        }

        return None;
    }

    ui.input(|i| {
        for event in &i.events {
            match event {
                egui::Event::Copy => {
                    if !is_recycle_bin_view
                        && !is_drive_view
                        && !explorer_state.selected_paths.is_empty()
                    {
                        action = Some(ItemViewerAction::Context(ItemViewerContextAction::Copy(
                            explorer_state.selected_paths.iter().cloned().collect(),
                        )));
                    }
                }
                egui::Event::Cut => {
                    if !is_drive_view && !explorer_state.selected_paths.is_empty() {
                        action = Some(ItemViewerAction::Context(ItemViewerContextAction::Cut(
                            explorer_state.selected_paths.iter().cloned().collect(),
                        )));
                    }
                }
                _ => {}
            }
        }
    });
    ui.input(|i| {
        let alt = i.modifiers.alt;

        if i.pointer.button_pressed(egui::PointerButton::Extra1)
            || (alt && i.key_pressed(egui::Key::ArrowLeft))
            || i.key_pressed(egui::Key::Backspace)
        {
            set_nav_action(ItemViewerNavAction::Back);
        }
        if i.pointer.button_pressed(egui::PointerButton::Extra2)
            || (alt && i.key_pressed(egui::Key::ArrowRight))
        {
            set_nav_action(ItemViewerNavAction::Forward);
        }
        if alt && i.key_pressed(egui::Key::ArrowUp) {
            set_nav_action(ItemViewerNavAction::Up);
        }

        if !alt && i.key_pressed(egui::Key::Enter) {
            if is_recycle_bin_view {
                return;
            }
            if let Some(a) = enter_action(files, &explorer_state.selected_paths) {
                action = Some(a);
            }
        }
        if i.modifiers.command && i.key_pressed(egui::Key::A) {
            action = Some(ItemViewerAction::SelectAll);
        }
        if i.modifiers.command
            && i.key_released(egui::Key::V)
            && !is_recycle_bin_view
            && !is_drive_view
        {
            // Any other key functions won't work with egui v0.33.x
            action = Some(ItemViewerAction::Context(ItemViewerContextAction::Paste));
        }
        if i.modifiers.command && i.modifiers.shift && i.key_pressed(egui::Key::C) {
            if is_recycle_bin_view || is_drive_view {
                return;
            }
            // Copy path shortcut - only enabled when exactly one item is selected
            if explorer_state.selected_paths.len() == 1 {
                let path = explorer_state.selected_paths.iter().next().unwrap().clone();
                action = Some(ItemViewerAction::Context(
                    ItemViewerContextAction::CopyPath(vec![path]),
                ));
            }
        }
        if i.key_pressed(egui::Key::Delete) {
            if is_drive_view {
                return;
            }
            let paths: Vec<PathBuf> = explorer_state.selected_paths.iter().cloned().collect();

            if paths.is_empty() {
                return;
            }

            action = Some(ItemViewerAction::Context(ItemViewerContextAction::Delete {
                paths,
                permanent: i.modifiers.ctrl,
            }));
        }
    });

    let mut start_filter = String::new();

    ui.input(|i| {
        if i.modifiers.command || i.modifiers.ctrl || i.modifiers.alt {
            return;
        }

        // IME integrations may emit both a regular Text event and an IME Commit
        // event for the same input. Prefer the commit event so the first filter
        // frame cannot append the same text twice or in a different order.
        let mut has_ime_commit = false;
        for event in &i.events {
            if let egui::Event::Ime(egui::ImeEvent::Commit(text)) = event {
                if text.chars().all(|c| !c.is_control()) {
                    start_filter.push_str(text);
                }
                has_ime_commit = true;
            }
        }

        if !has_ime_commit {
            for event in &i.events {
                if let egui::Event::Text(text) = event {
                    if text.chars().all(|c| !c.is_control()) {
                        start_filter.push_str(text);
                    }
                }
            }
        }
    });

    if !start_filter.is_empty() {
        filter_state.active = true;
        filter_state.query.push_str(&start_filter);
        filter_state.last_input_time = ui.input(|i| i.time);
        return None;
    }

    action
}

pub fn draw_item_viewer_header(
    i18n: &I18n,
    header: &mut egui_extras::TableRow<'_, '_>,
    is_drive_view: bool,
    is_recycle_bin_view: bool,
    ordered_columns: &[ItemViewerHeaderColumn],
    filtered_indices: &[usize],
    files: &[FileItem],
    sort_keys: &[SortKey],
    palette: &crate::gui::theme::ThemePalette,
    explorer_state: &mut ExplorerState,
    column_state: &ItemViewerColumnState,
) -> Option<ItemViewerAction> {
    let font_id = FontId::new(palette.text_size, FontFamily::Proportional);
    let mut action: Option<ItemViewerAction> = None;

    if !is_drive_view {
        header.col(|ui| {
            let mut all_selected = !filtered_indices.is_empty()
                && filtered_indices
                    .iter()
                    .all(|&i| explorer_state.selected_paths.contains(&files[i].path));

            ui.scope(|ui| {
                apply_checkbox_colors(ui, palette, all_selected);
                if draw_checkbox(ui, palette, &mut all_selected, "select_all").clicked() {
                    action = Some(if all_selected {
                        ItemViewerAction::SelectAll
                    } else {
                        ItemViewerAction::DeselectAll
                    });
                }
            });
        });
    }

    for &column in ordered_columns {
        let label = match column {
            ItemViewerHeaderColumn::Name => i18n.tr("explorer_cols_name"),
            ItemViewerHeaderColumn::OriginalDirectory => {
                i18n.tr("explorer_cols_original_directory")
            }
            ItemViewerHeaderColumn::Type => i18n.tr("explorer_cols_type"),
            ItemViewerHeaderColumn::Size => i18n.tr("explorer_cols_size"),
            ItemViewerHeaderColumn::Modified => i18n.tr("explorer_cols_modified"),
            ItemViewerHeaderColumn::Created => i18n.tr("explorer_cols_created"),
            ItemViewerHeaderColumn::Usage => i18n.tr("explorer_cols_usage"),
            ItemViewerHeaderColumn::Deleted => i18n.tr("explorer_cols_deleted"),
            ItemViewerHeaderColumn::Tags => i18n.tr("explorer_cols_tags"),
        };
        draw_header_cell(
            header,
            i18n,
            palette,
            &font_id,
            sort_keys,
            column,
            label,
            &mut action,
            column_state,
            is_drive_view,
            is_recycle_bin_view,
        );
    }

    action
}

fn draw_header_cell(
    header: &mut egui_extras::TableRow<'_, '_>,
    i18n: &I18n,
    palette: &crate::gui::theme::ThemePalette,
    font_id: &FontId,
    sort_keys: &[SortKey],
    column: ItemViewerHeaderColumn,
    label: String,
    action: &mut Option<ItemViewerAction>,
    column_state: &ItemViewerColumnState,
    is_drive_view: bool,
    is_recycle_bin_view: bool,
) {
    let column_action = match column {
        ItemViewerHeaderColumn::Name => Some(SortColumn::Name),
        ItemViewerHeaderColumn::OriginalDirectory if is_recycle_bin_view => {
            Some(SortColumn::OriginalDirectory)
        }
        ItemViewerHeaderColumn::Type => Some(SortColumn::Type),
        ItemViewerHeaderColumn::Size => Some(SortColumn::Size),
        ItemViewerHeaderColumn::Modified if !is_drive_view => Some(SortColumn::Modified),
        ItemViewerHeaderColumn::Created if !is_drive_view => Some(SortColumn::Created),
        ItemViewerHeaderColumn::Deleted if is_recycle_bin_view => Some(SortColumn::Deleted),
        ItemViewerHeaderColumn::Tags if !is_drive_view && !is_recycle_bin_view => {
            Some(SortColumn::Tags)
        }
        _ => None,
    };

    header.col(|ui| {
        let cell_id = ui.id().with(("itemviewer_header_cell", column));
        let cell_resp = ui.interact(ui.max_rect(), cell_id, egui::Sense::click());
        let arrow = column_action
            .and_then(|column| sort_keys.iter().find(|key| key.column == column))
            .map(|key| if key.ascending { "↑" } else { "↓" })
            .unwrap_or("");
        let sort_label = label;

        ui.add(
            egui::Label::new(
                egui::RichText::new(format!("{sort_label} {arrow}").trim_end())
                    .font(font_id.clone())
                    .size(palette.text_size)
                    .color(palette.text_header_section),
            )
            .selectable(false),
        );

        if cell_resp.hovered() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::Default);
        }
        if cell_resp.clicked()
            && let Some(col) = column_action
        {
            let modifiers = ui.input(|input| input.modifiers);
            *action = Some(ItemViewerAction::Sort {
                column: col,
                additive: modifiers.shift,
                remove: modifiers.ctrl,
            });
        }
        let order = column_state.order(is_drive_view, is_recycle_bin_view);
        let order_index = order.iter().position(|c| *c == column);

        Popup::context_menu(&cell_resp)
            .close_behavior(PopupCloseBehavior::CloseOnClickOutside)
            .show(|ui| {
                apply_eden_text_overrides(ui, palette);
                draw_header_context_menu(
                    ui,
                    i18n,
                    column,
                    column_state,
                    action,
                    is_drive_view,
                    is_recycle_bin_view,
                    order_index,
                    order.len(),
                );
            });
    });
}

fn draw_header_context_menu(
    ui: &mut egui::Ui,
    i18n: &I18n,
    clicked_column: ItemViewerHeaderColumn,
    column_state: &ItemViewerColumnState,
    action: &mut Option<ItemViewerAction>,
    is_drive_view: bool,
    is_recycle_bin_view: bool,
    order_index: Option<usize>,
    order_len: usize,
) {
    if ui
        .button(i18n.tr("itemviewer_size_column_to_fit"))
        .clicked()
    {
        *action = Some(ItemViewerAction::FitColumn(clicked_column));
        ui.close();
    }

    if ui
        .button(i18n.tr("itemviewer_size_all_columns_to_fit"))
        .clicked()
    {
        *action = Some(ItemViewerAction::FitAllColumns);
        ui.close();
    }

    ui.separator();

    if clicked_column != ItemViewerHeaderColumn::Name {
        let can_move_left = order_index.is_some_and(|idx| idx > 0);
        let can_move_right = order_index.is_some_and(|idx| idx + 1 < order_len);

        if ui
            .add_enabled(
                can_move_left,
                egui::Button::new(i18n.tr("itemviewer_column_move_left")),
            )
            .clicked()
        {
            *action = Some(ItemViewerAction::MoveColumnLeft(clicked_column));
            ui.close();
        }

        if ui
            .add_enabled(
                can_move_right,
                egui::Button::new(i18n.tr("itemviewer_column_move_right")),
            )
            .clicked()
        {
            *action = Some(ItemViewerAction::MoveColumnRight(clicked_column));
            ui.close();
        }

        if ui
            .add_enabled(
                can_move_left,
                egui::Button::new(i18n.tr("itemviewer_column_move_to_start")),
            )
            .clicked()
        {
            *action = Some(ItemViewerAction::MoveColumnToStart(clicked_column));
            ui.close();
        }

        if ui
            .add_enabled(
                can_move_right,
                egui::Button::new(i18n.tr("itemviewer_column_move_to_end")),
            )
            .clicked()
        {
            *action = Some(ItemViewerAction::MoveColumnToEnd(clicked_column));
            ui.close();
        }

        ui.separator();
    }

    // Name is always visible.
    let mut name_checked = true;
    ui.add_enabled(
        false,
        egui::Checkbox::new(&mut name_checked, i18n.tr("explorer_cols_name")),
    );

    if is_recycle_bin_view {
        ui.add_enabled(
            false,
            egui::Checkbox::new(&mut true, i18n.tr("explorer_cols_original_directory")),
        );
    }

    let type_visible = column_state.is_column_visible(
        is_drive_view,
        is_recycle_bin_view,
        ItemViewerHeaderColumn::Type,
    );

    if draw_visibility_checkbox(ui, i18n.tr("explorer_cols_type"), type_visible) {
        *action = Some(ItemViewerAction::ToggleColumnVisibility(
            ItemViewerHeaderColumn::Type,
        ));
        ui.close();
    }

    let size_visible = column_state.is_column_visible(
        is_drive_view,
        is_recycle_bin_view,
        ItemViewerHeaderColumn::Size,
    );

    if draw_visibility_checkbox(ui, i18n.tr("explorer_cols_size"), size_visible) {
        *action = Some(ItemViewerAction::ToggleColumnVisibility(
            ItemViewerHeaderColumn::Size,
        ));
        ui.close();
    }

    if is_drive_view {
        // Usage is always visible in drive view.
        let mut usage_checked = true;
        ui.add_enabled(
            false,
            egui::Checkbox::new(&mut usage_checked, i18n.tr("explorer_cols_usage")),
        );
    } else if is_recycle_bin_view {
        // Deleted is always visible in recycle-bin view.
        let mut deleted_checked = true;
        ui.add_enabled(
            false,
            egui::Checkbox::new(&mut deleted_checked, i18n.tr("explorer_cols_deleted")),
        );

        let created_visible = column_state.is_column_visible(
            is_drive_view,
            is_recycle_bin_view,
            ItemViewerHeaderColumn::Created,
        );

        if draw_visibility_checkbox(ui, i18n.tr("explorer_cols_created"), created_visible) {
            *action = Some(ItemViewerAction::ToggleColumnVisibility(
                ItemViewerHeaderColumn::Created,
            ));
            ui.close();
        }
    } else {
        let modified_visible = column_state.is_column_visible(
            is_drive_view,
            is_recycle_bin_view,
            ItemViewerHeaderColumn::Modified,
        );

        if draw_visibility_checkbox(ui, i18n.tr("explorer_cols_modified"), modified_visible) {
            *action = Some(ItemViewerAction::ToggleColumnVisibility(
                ItemViewerHeaderColumn::Modified,
            ));
            ui.close();
        }

        let created_visible = column_state.is_column_visible(
            is_drive_view,
            is_recycle_bin_view,
            ItemViewerHeaderColumn::Created,
        );

        if draw_visibility_checkbox(ui, i18n.tr("explorer_cols_created"), created_visible) {
            *action = Some(ItemViewerAction::ToggleColumnVisibility(
                ItemViewerHeaderColumn::Created,
            ));
            ui.close();
        }

        let tags_visible = column_state.is_column_visible(
            is_drive_view,
            is_recycle_bin_view,
            ItemViewerHeaderColumn::Tags,
        );

        if draw_visibility_checkbox(ui, i18n.tr("explorer_cols_tags"), tags_visible) {
            *action = Some(ItemViewerAction::ToggleColumnVisibility(
                ItemViewerHeaderColumn::Tags,
            ));
            ui.close();
        }
    }
}

fn draw_visibility_checkbox(ui: &mut egui::Ui, label: String, checked: bool) -> bool {
    let mut value = checked;
    ui.checkbox(&mut value, label).clicked() && value != checked
}

/// Row index of `path` within the displayed (filtered) list. Falls back to the
/// position in `files` only when the filtered index list has not been built yet.
pub fn filtered_row_index(
    files: &[FileItem],
    cached_indices: &[usize],
    path: &std::path::Path,
) -> Option<usize> {
    if cached_indices.is_empty() {
        return files.iter().position(|f| f.path == path);
    }
    cached_indices.iter().position(|&i| files[i].path == path)
}

pub fn handle_keyboard_navigation(
    ctx: &egui::Context,
    filtered_indices: &[usize],
    files: &Vec<FileItem>,
    is_drive_view: bool,
    page_size: usize,
    explorer_state: &mut ExplorerState,
) -> Option<ItemViewerAction> {
    if filtered_indices.is_empty() {
        return None;
    }

    let is_selectable = |row_idx: usize| -> bool {
        if !is_drive_view {
            return true;
        }
        let file_idx = filtered_indices[row_idx];
        !is_raw_physical_drive_path(&files[file_idx].path)
    };

    let next_selectable = |start: usize, dir: i32| -> Option<usize> {
        let mut i = start as i32;
        loop {
            i += dir;
            if i < 0 || i >= filtered_indices.len() as i32 {
                return None;
            }
            let idx = i as usize;
            if is_selectable(idx) {
                return Some(idx);
            }
        }
    };

    let first_selectable = || (0..filtered_indices.len()).find(|&i| is_selectable(i));
    let last_selectable = || {
        (0..filtered_indices.len())
            .rev()
            .find(|&i| is_selectable(i))
    };

    let mut action: Option<ItemViewerAction> = None;
    let home_pressed = ctx.input(|i| i.key_pressed(egui::Key::Home));
    let end_pressed = ctx.input(|i| i.key_pressed(egui::Key::End));
    let page_up_pressed = ctx.input(|i| i.key_pressed(egui::Key::PageUp));
    let page_down_pressed = ctx.input(|i| i.key_pressed(egui::Key::PageDown));

    let page_target = |current: usize, direction: i32| {
        let amount = page_size.max(1);
        let target = if direction < 0 {
            current.saturating_sub(amount)
        } else {
            current
                .saturating_add(amount)
                .min(filtered_indices.len() - 1)
        };

        if is_selectable(target) {
            Some(target)
        } else {
            next_selectable(target, direction).or_else(|| next_selectable(target, -direction))
        }
    };

    let current_index = explorer_state
        .selected_paths
        .iter()
        .next()
        .and_then(|selected| {
            filtered_indices
                .iter()
                .position(|&i| &files[i].path == selected)
        });

    let current_idx = match current_index {
        Some(idx) => idx,
        None => {
            if home_pressed {
                let first_idx = first_selectable()?;
                let first = files[filtered_indices[first_idx]].path.clone();

                explorer_state.selection_anchor = Some(first_idx);
                explorer_state.selection_focus = Some(first_idx);

                return Some(ItemViewerAction::ReplaceSelection(first));
            }

            if end_pressed {
                let last_idx = last_selectable()?;
                let last = files[filtered_indices[last_idx]].path.clone();

                explorer_state.selection_anchor = Some(last_idx);
                explorer_state.selection_focus = Some(last_idx);

                return Some(ItemViewerAction::ReplaceSelection(last));
            }

            if ctx.input(|i| i.key_pressed(egui::Key::ArrowDown)) {
                let first_idx = first_selectable()?;
                let first = files[filtered_indices[first_idx]].path.clone();

                explorer_state.selection_anchor = Some(first_idx);
                explorer_state.selection_focus = Some(first_idx);

                return Some(ItemViewerAction::ReplaceSelection(first));
            }

            if ctx.input(|i| i.key_pressed(egui::Key::ArrowUp)) {
                let last_idx = last_selectable()?;
                let last = files[filtered_indices[last_idx]].path.clone();

                explorer_state.selection_anchor = Some(last_idx);
                explorer_state.selection_focus = Some(last_idx);

                return Some(ItemViewerAction::ReplaceSelection(last));
            }

            return None;
        }
    };

    // SHIFT RANGE
    if ctx.input(|i| i.modifiers.shift) {
        // Only act when a navigation key was pressed this frame; otherwise merely
        // holding Shift would emit a RangeSelect every frame and clobber other actions.
        let nav_pressed = home_pressed
            || end_pressed
            || ctx.input(|i| {
                i.key_pressed(egui::Key::ArrowDown) || i.key_pressed(egui::Key::ArrowUp)
            });
        if !nav_pressed {
            return None;
        }

        let anchor = explorer_state.selection_anchor.unwrap_or(current_idx);
        let focus = explorer_state.selection_focus.unwrap_or(current_idx);

        // Validate that anchor and focus are within bounds
        let anchor_valid = anchor < filtered_indices.len();
        let focus_valid = focus < filtered_indices.len();

        if !anchor_valid || !focus_valid {
            // Reset to current position if indices are invalid
            explorer_state.selection_anchor = Some(current_idx);
            explorer_state.selection_focus = Some(current_idx);
            return None;
        }

        let mut new_focus = focus;

        if ctx.input(|i| i.key_pressed(egui::Key::ArrowDown)) {
            if let Some(next) = next_selectable(focus, 1) {
                new_focus = next;
            }
        }

        if ctx.input(|i| i.key_pressed(egui::Key::ArrowUp)) {
            if let Some(prev) = next_selectable(focus, -1) {
                new_focus = prev;
            }
        }

        if page_down_pressed {
            if let Some(next) = page_target(focus, 1) {
                new_focus = next;
            }
        }

        if page_up_pressed {
            if let Some(prev) = page_target(focus, -1) {
                new_focus = prev;
            }
        }

        if home_pressed {
            if let Some(first) = first_selectable() {
                new_focus = first;
            }
        }

        if end_pressed {
            if let Some(last) = last_selectable() {
                new_focus = last;
            }
        }

        explorer_state.selection_anchor = Some(anchor);
        explorer_state.selection_focus = Some(new_focus);

        let range_start = anchor.min(new_focus);
        let range_end = anchor.max(new_focus);

        let range_paths: Vec<PathBuf> = filtered_indices[range_start..=range_end]
            .iter()
            .filter(|&&i| {
                if !is_drive_view {
                    true
                } else {
                    !is_raw_physical_drive_path(&files[i].path)
                }
            })
            .map(|&i| files[i].path.clone())
            .collect();

        action = Some(ItemViewerAction::RangeSelect(range_paths));
    }
    // 🔹 NORMAL NAV
    else {
        let mut new_idx = current_idx;

        if ctx.input(|i| i.key_pressed(egui::Key::ArrowDown)) {
            if let Some(next) = next_selectable(current_idx, 1) {
                new_idx = next;
            }
        }

        if ctx.input(|i| i.key_pressed(egui::Key::ArrowUp)) {
            if let Some(prev) = next_selectable(current_idx, -1) {
                new_idx = prev;
            }
        }

        if page_down_pressed {
            if let Some(next) = page_target(current_idx, 1) {
                new_idx = next;
            }
        }

        if page_up_pressed {
            if let Some(prev) = page_target(current_idx, -1) {
                new_idx = prev;
            }
        }

        if home_pressed && let Some(first) = first_selectable() {
            new_idx = first;
        }

        if end_pressed && let Some(last) = last_selectable() {
            new_idx = last;
        }

        if new_idx != current_idx {
            let new_path = files[filtered_indices[new_idx]].path.clone();

            explorer_state.selection_anchor = Some(new_idx);
            explorer_state.selection_focus = Some(new_idx);

            action = Some(ItemViewerAction::ReplaceSelection(new_path));
        }
    }

    action
}

pub fn handle_row_click(
    row_idx: usize,
    file: &FileItem,
    modifiers: egui::Modifiers,
    filtered_indices: &[usize],
    files: &[FileItem],
    drag_state: &DragState,
    explorer_state: &mut ExplorerState,
) -> Option<ItemViewerAction> {
    if drag_state.active {
        return None;
    }

    if modifiers.shift {
        if let Some(anchor_idx) = explorer_state.selection_anchor {
            let current_idx = row_idx;

            // Validate that anchor_idx is still within bounds of filtered_indices
            if anchor_idx < filtered_indices.len() {
                let range_start = anchor_idx.min(current_idx);
                let range_end = anchor_idx.max(current_idx);

                let range_paths: Vec<PathBuf> = filtered_indices[range_start..=range_end]
                    .iter()
                    .map(|&i| files[i].path.clone())
                    .collect();

                explorer_state.selection_focus = Some(current_idx);
                Some(ItemViewerAction::RangeSelect(range_paths))
            } else {
                // Anchor is out of bounds, treat as simple selection
                explorer_state.selection_anchor = Some(row_idx);
                explorer_state.selection_focus = Some(row_idx);
                Some(ItemViewerAction::Select(file.path.clone()))
            }
        } else {
            explorer_state.selection_anchor = Some(row_idx);
            explorer_state.selection_focus = Some(row_idx);

            Some(ItemViewerAction::Select(file.path.clone()))
        }
    } else if modifiers.ctrl {
        explorer_state.selection_anchor = Some(row_idx);
        explorer_state.selection_focus = Some(row_idx);

        // Ctrl+click toggles, like Windows Explorer
        Some(if explorer_state.selected_paths.contains(&file.path) {
            ItemViewerAction::Deselect(file.path.clone())
        } else {
            ItemViewerAction::Select(file.path.clone())
        })
    } else {
        explorer_state.selection_anchor = Some(row_idx);
        explorer_state.selection_focus = Some(row_idx);

        Some(ItemViewerAction::ReplaceSelection(file.path.clone()))
    }
}

/// Action for a plain (unmodified) double-click on a row. Opening requires a
/// real double-click; a single click only selects.
pub fn double_click_action(
    file: &FileItem,
    modifiers: egui::Modifiers,
    is_recycle_bin_view: bool,
) -> Option<ItemViewerAction> {
    if is_recycle_bin_view || modifiers.shift || modifiers.ctrl || modifiers.command {
        return None;
    }
    Some(if file.is_dir {
        ItemViewerAction::Open(file.path.clone())
    } else {
        ItemViewerAction::OpenWithDefault(vec![file.path.clone()])
    })
}

/// Action for Enter with the current selection. Deterministic rule: if any
/// selected file exists, open all selected files with their default program;
/// otherwise open the first selected folder in view order.
pub fn enter_action(
    files: &[FileItem],
    selected_paths: &std::collections::HashSet<PathBuf>,
) -> Option<ItemViewerAction> {
    let selected: Vec<&FileItem> = files
        .iter()
        .filter(|f| selected_paths.contains(&f.path))
        .collect();
    let file_paths: Vec<PathBuf> = selected
        .iter()
        .filter(|f| !f.is_dir)
        .map(|f| f.path.clone())
        .collect();
    if !file_paths.is_empty() {
        return Some(ItemViewerAction::OpenWithDefault(file_paths));
    }
    selected
        .iter()
        .find(|f| f.is_dir)
        .map(|f| ItemViewerAction::Open(f.path.clone()))
}

pub fn draw_table_text(
    ui: &mut egui::Ui,
    layout: &ItemViewerLayout,
    text: &str,
    font_id: &egui::FontId,
    color: egui::Color32,
) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(
        egui::vec2(ui.available_width(), layout.row_height),
        egui::Sense::hover(),
    );

    if item_viewer_column_resize_active(ui) {
        paint_truncated_text(ui, rect, text, font_id, color, false);
    } else {
        let (display_text, _) = truncate_item_text(ui, text, rect.width(), font_id, color);
        ui.painter().text(
            egui::pos2(rect.left(), rect.center().y),
            egui::Align2::LEFT_CENTER,
            display_text,
            font_id.clone(),
            color,
        );
    }

    response.on_hover_cursor(egui::CursorIcon::Default)
}

#[allow(clippy::too_many_arguments)]
pub fn compute_item_viewer_column_layout(
    ui: &mut egui::Ui,
    i18n: &I18n,
    column_state: &mut ItemViewerColumnState,
    filter_state: &FilterState,
    files: &[FileItem],
    folder_sizes: &HashMap<PathBuf, ItemViewerFolderSizeState>,
    is_drive_view: bool,
    is_recycle_bin_view: bool,
    show_item_viewer_icons: bool,
    palette: &ThemePalette,
    font_id: &FontId,
    file_type_cache: &mut HashMap<String, String>,
    file_size_text_cache: &mut HashMap<PathBuf, (u64, String)>,
    folder_size_text_cache: &mut HashMap<PathBuf, (u64, bool, String)>,
    drive_size_text_cache: &mut HashMap<PathBuf, (u64, u64, String)>,
    viewport_width: f32,
) -> ItemViewerColumnLayout {
    let fit_request = column_state.pending_fit_request.take();
    let ordered_columns = column_state.visible_order(is_drive_view, is_recycle_bin_view);

    let mut column_sizes_changed = false;
    let current_width = viewport_width.max(1.0);

    // Handle any pending auto-fit request. The calculated widths are stored
    // back into column_state so they persist across frames and column reordering.
    if let Some(fit_request) = fit_request {
        let widths = compute_item_viewer_column_widths(
            ui,
            i18n,
            files,
            &filter_state.cached_indices,
            folder_sizes,
            is_drive_view,
            show_item_viewer_icons,
            palette,
            font_id,
            file_type_cache,
            file_size_text_cache,
            folder_size_text_cache,
            drive_size_text_cache,
        );

        match fit_request {
            ItemViewerColumnFitRequest::All => {
                column_state.set_all_column_widths(is_drive_view, is_recycle_bin_view, &widths);

                column_sizes_changed = true;
            }

            ItemViewerColumnFitRequest::Column(column) => {
                let width = match column {
                    ItemViewerHeaderColumn::Name => widths.name,
                    ItemViewerHeaderColumn::OriginalDirectory => widths.original_directory_width,
                    ItemViewerHeaderColumn::Type => widths.type_width,
                    ItemViewerHeaderColumn::Size => widths.size_width,
                    ItemViewerHeaderColumn::Tags => widths.tags_width,
                    ItemViewerHeaderColumn::Modified => widths.modified_width,
                    ItemViewerHeaderColumn::Created => widths.created_width,
                    ItemViewerHeaderColumn::Deleted => widths.deleted_width,
                    ItemViewerHeaderColumn::Usage => widths.usage_width,
                };

                column_state.set_column_width(is_drive_view, is_recycle_bin_view, column, width);

                column_sizes_changed = true;
            }
        }

        column_state.layout_generation = column_state.layout_generation.wrapping_add(1);
    }

    // Default widths are only used when a column has never been explicitly
    // sized or fitted.
    let default_name_width = (current_width * 0.35).max(180.0);
    let default_type_width = (current_width * 0.10).max(60.0);

    let default_size_width = if is_drive_view {
        (current_width * 0.14).max(120.0)
    } else {
        (current_width * 0.10).max(75.0)
    };

    let default_modified_width = (current_width * 0.20).max(100.0);
    let default_created_width = (current_width * 0.20).max(100.0);
    let default_deleted_width = (current_width * 0.20).max(100.0);
    let default_usage_width = (current_width * 0.20).max(150.0);
    let default_original_directory_width = (current_width * 0.20).max(200.0);
    let default_tags_width = (current_width * 0.035).max(35.0);

    let name_width = column_state
        .column_width(
            is_drive_view,
            is_recycle_bin_view,
            ItemViewerHeaderColumn::Name,
        )
        .unwrap_or(default_name_width);

    let original_directory_width =
        if ordered_columns.contains(&ItemViewerHeaderColumn::OriginalDirectory) {
            column_state
                .column_width(
                    is_drive_view,
                    is_recycle_bin_view,
                    ItemViewerHeaderColumn::OriginalDirectory,
                )
                .unwrap_or(default_original_directory_width)
        } else {
            0.0
        };

    let type_width = if ordered_columns.contains(&ItemViewerHeaderColumn::Type) {
        column_state
            .column_width(
                is_drive_view,
                is_recycle_bin_view,
                ItemViewerHeaderColumn::Type,
            )
            .unwrap_or(default_type_width)
    } else {
        0.0
    };

    let size_width = if ordered_columns.contains(&ItemViewerHeaderColumn::Size) {
        column_state
            .column_width(
                is_drive_view,
                is_recycle_bin_view,
                ItemViewerHeaderColumn::Size,
            )
            .unwrap_or(default_size_width)
    } else {
        0.0
    };

    let tags_width = if ordered_columns.contains(&ItemViewerHeaderColumn::Tags) {
        column_state
            .column_width(
                is_drive_view,
                is_recycle_bin_view,
                ItemViewerHeaderColumn::Tags,
            )
            .unwrap_or(default_tags_width)
    } else {
        0.0
    };

    let usage_width = if ordered_columns.contains(&ItemViewerHeaderColumn::Usage) {
        column_state
            .column_width(
                is_drive_view,
                is_recycle_bin_view,
                ItemViewerHeaderColumn::Usage,
            )
            .unwrap_or(default_usage_width)
    } else {
        0.0
    };

    let modified_width = if ordered_columns.contains(&ItemViewerHeaderColumn::Modified) {
        column_state
            .column_width(
                is_drive_view,
                is_recycle_bin_view,
                ItemViewerHeaderColumn::Modified,
            )
            .unwrap_or(default_modified_width)
    } else {
        0.0
    };

    let created_width = if ordered_columns.contains(&ItemViewerHeaderColumn::Created) {
        column_state
            .column_width(
                is_drive_view,
                is_recycle_bin_view,
                ItemViewerHeaderColumn::Created,
            )
            .unwrap_or(default_created_width)
    } else {
        0.0
    };

    let deleted_width = if ordered_columns.contains(&ItemViewerHeaderColumn::Deleted) {
        column_state
            .column_width(
                is_drive_view,
                is_recycle_bin_view,
                ItemViewerHeaderColumn::Deleted,
            )
            .unwrap_or(default_deleted_width)
    } else {
        0.0
    };

    ItemViewerColumnLayout {
        ordered_columns,
        name_width,
        type_width,
        size_width,
        tags_width,
        usage_width,
        modified_width,
        created_width,
        deleted_width,
        original_directory_width,
        column_sizes_changed,
    }
}

fn compute_item_viewer_column_widths(
    ui: &mut egui::Ui,
    i18n: &I18n,
    files: &[FileItem],
    filtered_indices: &[usize],
    folder_sizes: &HashMap<PathBuf, ItemViewerFolderSizeState>,
    is_drive_view: bool,
    show_item_viewer_icons: bool,
    palette: &ThemePalette,
    font_id: &FontId,
    file_type_cache: &mut HashMap<String, String>,
    file_size_text_cache: &mut HashMap<PathBuf, (u64, String)>,
    folder_size_text_cache: &mut HashMap<PathBuf, (u64, bool, String)>,
    drive_size_text_cache: &mut HashMap<PathBuf, (u64, u64, String)>,
) -> ItemViewerColumnWidths {
    let mut widths = ItemViewerColumnWidths {
        name: measure_text_width(
            ui,
            &i18n.tr("explorer_cols_name"),
            font_id,
            palette.text_header_section,
        ),
        original_directory_width: measure_text_width(
            ui,
            &i18n.tr("explorer_cols_original_directory"),
            font_id,
            palette.text_header_section,
        ),
        type_width: measure_text_width(
            ui,
            &i18n.tr("explorer_cols_type"),
            font_id,
            palette.text_header_section,
        ),
        size_width: measure_text_width(
            ui,
            &i18n.tr("explorer_cols_size"),
            font_id,
            palette.text_header_section,
        ),
        tags_width: measure_text_width(
            ui,
            &i18n.tr("explorer_cols_tags"),
            font_id,
            palette.text_header_section,
        ),
        modified_width: measure_text_width(
            ui,
            &i18n.tr("explorer_cols_modified"),
            font_id,
            palette.text_header_section,
        ),
        created_width: measure_text_width(
            ui,
            &i18n.tr("explorer_cols_created"),
            font_id,
            palette.text_header_section,
        ),
        usage_width: measure_text_width(
            ui,
            &i18n.tr("explorer_cols_usage"),
            font_id,
            palette.text_header_section,
        ),
        deleted_width: measure_text_width(
            ui,
            &i18n.tr("explorer_cols_deleted"),
            font_id,
            palette.text_header_section,
        ),
    };

    let icon_padding = if show_item_viewer_icons {
        palette.row_height + 6.0
    } else {
        0.0
    };

    for &idx in filtered_indices {
        let file = &files[idx];

        widths.name = widths
            .name
            .max(measure_text_width(ui, &file.name, font_id, palette.text_normal) + icon_padding);

        let type_text = if file.is_dir {
            "Folder".to_string()
        } else if let Some(ext) = file.path.extension().and_then(|ext| ext.to_str()) {
            get_file_type_name(ext, file_type_cache).to_string()
        } else {
            get_file_type_name("", file_type_cache).to_string()
        };
        widths.type_width = widths.type_width.max(measure_text_width(
            ui,
            &type_text,
            font_id,
            palette.text_normal,
        ));

        let size_text = resolve_size_text(
            file,
            folder_sizes,
            file_size_text_cache,
            folder_size_text_cache,
            drive_size_text_cache,
        );
        widths.size_width = widths.size_width.max(measure_text_width(
            ui,
            &size_text,
            font_id,
            palette.text_normal,
        ));

        if is_drive_view {
            widths.usage_width = widths.usage_width.max(
                measure_text_width(
                    ui,
                    &i18n.tr("explorer_cols_usage"),
                    font_id,
                    palette.text_normal,
                ) + 60.0,
            );
        } else {
            widths.modified_width = widths.modified_width.max(measure_text_width(
                ui,
                file.modified_time.as_deref().unwrap_or("—"),
                font_id,
                palette.text_normal,
            ));
            widths.created_width = widths.created_width.max(measure_text_width(
                ui,
                file.created_time.as_deref().unwrap_or("—"),
                font_id,
                palette.text_normal,
            ));
        }
    }

    widths.name = widths.name.max(220.0);
    widths.type_width = widths.type_width.max(60.0);
    widths.size_width = widths.size_width.max(75.0);
    widths.tags_width = widths.tags_width.max(35.0);
    widths.modified_width = widths.modified_width.max(120.0);
    widths.created_width = widths.created_width.max(120.0);
    widths.usage_width = widths.usage_width.max(150.0);

    widths
}

fn measure_text_width(
    ui: &mut egui::Ui,
    text: &str,
    font_id: &FontId,
    color: egui::Color32,
) -> f32 {
    ui.fonts_mut(|fonts| {
        fonts
            .layout_no_wrap(text.to_owned(), font_id.clone(), color)
            .size()
            .x
    })
}

fn resolve_size_text(
    file: &FileItem,
    folder_sizes: &HashMap<PathBuf, ItemViewerFolderSizeState>,
    file_size_text_cache: &mut HashMap<PathBuf, (u64, String)>,
    folder_size_text_cache: &mut HashMap<PathBuf, (u64, bool, String)>,
    drive_size_text_cache: &mut HashMap<PathBuf, (u64, u64, String)>,
) -> String {
    if let (Some(total), Some(free)) = (file.total_space, file.free_space) {
        let key = &file.path;
        if let Some((cached_total, cached_free, cached_text)) = drive_size_text_cache.get(key) {
            if *cached_total == total && *cached_free == free {
                return cached_text.clone();
            }
        }

        let formatted = format!("{} / {}", format_size(free), format_size(total));
        drive_size_text_cache.insert(file.path.clone(), (total, free, formatted.clone()));
        return formatted;
    }

    if file.is_dir {
        if let Some(state) = folder_sizes.get(&file.path) {
            if let Some((bytes, done, value)) = folder_size_text_cache.get(&file.path) {
                if *bytes == state.bytes && *done == state.done {
                    return value.clone();
                }
            }

            let label = format_size(state.bytes);
            let value = if state.done {
                label
            } else {
                format!("⏳ {}", label)
            };
            folder_size_text_cache
                .insert(file.path.clone(), (state.bytes, state.done, value.clone()));
            return value;
        }

        return "—".to_string();
    }

    if let Some(size) = file.file_size {
        if let Some((cached_size, value)) = file_size_text_cache.get(&file.path) {
            if *cached_size == size {
                return value.clone();
            }
        }

        let value = format_size(size);
        file_size_text_cache.insert(file.path.clone(), (size, value.clone()));
        return value;
    }

    "—".to_string()
}

pub fn table_background_response(ui: &mut egui::Ui) -> egui::Response {
    let mut rect = ui.available_rect_before_wrap();

    rect.max.x -= ui.spacing().scroll.allocated_width();

    ui.interact(
        rect,
        ui.id().with("item_viewer_background"),
        egui::Sense::click(),
    )
}

/// Background menu for a directory listing (list view, gallery and empty area share it).
pub fn draw_background_context_menu(
    ui: &mut egui::Ui,
    i18n: &I18n,
    palette: &ThemePalette,
    paste_enabled: bool,
    current_dir: &Path,
    action: &mut Option<ItemViewerAction>,
) {
    apply_eden_text_overrides(ui, palette);
    if ui.button(i18n.tr("tooltip_newfolder")).clicked() {
        *action = Some(ItemViewerAction::CreateFolder);
        ui.close();
    }
    if ui.button(i18n.tr("tooltip_newfile")).clicked() {
        *action = Some(ItemViewerAction::CreateFile);
        ui.close();
    }
    if ui.button(i18n.tr("tooltip_refresh")).clicked() {
        *action = Some(ItemViewerAction::RefreshCurrentDirectory);
        ui.close();
    }
    if ui.button(i18n.tr("tooltip_open_terminal")).clicked() {
        *action = Some(ItemViewerAction::OpenTerminal);
        ui.close();
    }

    ui.separator();

    if ui
        .add_enabled(paste_enabled, egui::Button::new(i18n.tr("inputs_paste")))
        .clicked()
    {
        *action = Some(ItemViewerAction::Context(ItemViewerContextAction::Paste));
        ui.close();
    }
    if ui.button(i18n.tr("properties")).clicked() {
        *action = Some(ItemViewerAction::Context(
            ItemViewerContextAction::Properties(vec![current_dir.to_path_buf()]),
        ));
        ui.close();
    }
}

#[allow(clippy::too_many_arguments)]
pub fn draw_empty_item_viewer_area(
    ui: &mut egui::Ui,
    i18n: &I18n,
    palette: &ThemePalette,
    paste_enabled: bool,
    is_drive_view: bool,
    is_recycle_bin_view: bool,
    current_dir: &PathBuf,
    drag_state: &DragState,
    modal_input_blocked: bool,
    show_loading_spinner: bool,
) -> Option<ItemViewerAction> {
    let empty_rect = ui.available_rect_before_wrap();

    ui.scope_builder(egui::UiBuilder::new().max_rect(empty_rect), |ui| {
        ui.centered_and_justified(|ui| {
            if show_loading_spinner {
                loading_spinner(ui, 28.0);
            } else {
                ui.label(i18n.tr("folder_is_empty"));
            }
        });
    });

    // Register the interaction after rendering the empty-state container so the complete
    // container, not just its label, receives the standard ItemViewer background actions.
    let response = ui
        .interact(
            empty_rect,
            ui.id().with("item_viewer_empty_background"),
            egui::Sense::click(),
        )
        .on_hover_cursor(egui::CursorIcon::Default);

    let mut action = None;

    if drag_state.active && ui.input(|input| input.pointer.primary_released()) && response.hovered()
    {
        action = Some(ItemViewerAction::MoveItems {
            sources: drag_state.source_items.clone(),
            target_dir: current_dir.clone(),
        });
    }

    if modal_input_blocked {
        return action;
    }

    if !is_drive_view && !is_recycle_bin_view {
        Popup::context_menu(&response)
            .close_behavior(PopupCloseBehavior::CloseOnClickOutside)
            .show(|ui| {
                ui.output_mut(|o| o.cursor_icon = egui::CursorIcon::Default);
                draw_background_context_menu(
                    ui,
                    i18n,
                    palette,
                    paste_enabled,
                    current_dir,
                    &mut action,
                );
            });
    } else if is_recycle_bin_view {
        Popup::context_menu(&response)
            .close_behavior(PopupCloseBehavior::CloseOnClickOutside)
            .show(|ui| {
                ui.output_mut(|o| o.cursor_icon = egui::CursorIcon::Default);
                apply_eden_text_overrides(ui, palette);
                if ui.button(i18n.tr("tooltip_refresh")).clicked() {
                    action = Some(ItemViewerAction::RefreshCurrentDirectory);
                    ui.close();
                }
            });
    }

    action
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    fn item(path: &str, is_dir: bool) -> FileItem {
        FileItem::new(
            path.to_string(),
            PathBuf::from(path),
            is_dir,
            false,
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            None,
        )
    }

    fn files(n: usize) -> Vec<FileItem> {
        (0..n).map(|i| item(&format!("f{i}"), false)).collect()
    }

    fn run_keys(
        keys: &[egui::Key],
        shift: bool,
        indices: &[usize],
        files: &Vec<FileItem>,
        state: &mut ExplorerState,
    ) -> Option<ItemViewerAction> {
        let ctx = egui::Context::default();
        let mut raw = egui::RawInput::default();
        raw.modifiers.shift = shift;
        for &key in keys {
            raw.events.push(egui::Event::Key {
                key,
                physical_key: Some(key),
                pressed: true,
                repeat: false,
                modifiers: raw.modifiers,
            });
        }
        ctx.begin_pass(raw);
        let out = handle_keyboard_navigation(&ctx, indices, files, false, 1, state);
        let _ = ctx.end_pass();
        out
    }

    fn selected(paths: &[&str]) -> ExplorerState {
        let mut st = ExplorerState::default();
        st.selected_paths = paths.iter().map(PathBuf::from).collect::<HashSet<_>>();
        st
    }

    #[test]
    fn shift_held_without_nav_key_emits_nothing() {
        let f = files(4);
        let mut st = selected(&["f1"]);
        st.selection_anchor = Some(0);
        st.selection_focus = Some(1);
        let out = run_keys(&[], true, &[0, 1, 2, 3], &f, &mut st);
        assert!(out.is_none());
    }

    #[test]
    fn shift_arrow_down_extends_range() {
        let f = files(4);
        let mut st = selected(&["f1"]);
        st.selection_anchor = Some(1);
        st.selection_focus = Some(1);
        let out = run_keys(&[egui::Key::ArrowDown], true, &[0, 1, 2, 3], &f, &mut st);
        match out {
            Some(ItemViewerAction::RangeSelect(p)) => {
                assert_eq!(p, vec![PathBuf::from("f1"), PathBuf::from("f2")]);
            }
            _ => panic!("expected RangeSelect"),
        }
        assert_eq!(st.selection_focus, Some(2));
    }

    #[test]
    fn plain_arrow_down_replaces_selection() {
        let f = files(3);
        let mut st = selected(&["f0"]);
        let out = run_keys(&[egui::Key::ArrowDown], false, &[0, 1, 2], &f, &mut st);
        assert!(matches!(
            out,
            Some(ItemViewerAction::ReplaceSelection(ref p)) if p == &PathBuf::from("f1")
        ));
        assert_eq!(st.selection_anchor, Some(1));
    }

    #[test]
    fn no_keys_no_action() {
        let f = files(3);
        let mut st = selected(&["f0"]);
        assert!(run_keys(&[], false, &[0, 1, 2], &f, &mut st).is_none());
    }

    #[test]
    fn row_index_uses_filtered_list_when_hidden_files_are_excluded() {
        // files[0] is hidden and not displayed; displayed rows are files 1..=3.
        let f = files(4);
        let cached = [1usize, 2, 3];
        assert_eq!(
            filtered_row_index(&f, &cached, std::path::Path::new("f2")),
            Some(1)
        );
        assert_eq!(
            filtered_row_index(&f, &cached, std::path::Path::new("f0")),
            None
        );
    }

    #[test]
    fn row_index_falls_back_to_files_when_cache_empty() {
        let f = files(3);
        assert_eq!(
            filtered_row_index(&f, &[], std::path::Path::new("f2")),
            Some(2)
        );
    }
    fn click(
        file: &FileItem,
        modifiers: egui::Modifiers,
        state: &mut ExplorerState,
    ) -> Option<ItemViewerAction> {
        let files = vec![file.clone()];
        handle_row_click(
            0,
            file,
            modifiers,
            &[0],
            &files,
            &DragState::default(),
            state,
        )
    }

    fn ctrl() -> egui::Modifiers {
        egui::Modifiers {
            ctrl: true,
            command: true,
            ..Default::default()
        }
    }

    #[test]
    fn ctrl_click_toggles_selection() {
        let file = item("C:/a.txt", false);
        let mut state = ExplorerState::default();
        assert!(matches!(
            click(&file, ctrl(), &mut state),
            Some(ItemViewerAction::Select(_))
        ));
        state.selected_paths.insert(file.path.clone());
        assert!(matches!(
            click(&file, ctrl(), &mut state),
            Some(ItemViewerAction::Deselect(_))
        ));
    }

    #[test]
    fn plain_click_on_sole_selected_item_does_not_open() {
        let file = item("C:/a.txt", false);
        let mut state = ExplorerState::default();
        state.selected_paths.insert(file.path.clone());
        assert!(matches!(
            click(&file, egui::Modifiers::NONE, &mut state),
            Some(ItemViewerAction::ReplaceSelection(_))
        ));
    }

    #[test]
    fn double_click_opens_by_kind() {
        let m = egui::Modifiers::NONE;
        assert!(matches!(
            double_click_action(&item("C:/d", true), m, false),
            Some(ItemViewerAction::Open(_))
        ));
        assert!(matches!(
            double_click_action(&item("C:/a.txt", false), m, false),
            Some(ItemViewerAction::OpenWithDefault(_))
        ));
        assert!(double_click_action(&item("C:/a.txt", false), m, true).is_none());
        assert!(double_click_action(&item("C:/a.txt", false), ctrl(), false).is_none());
    }

    #[test]
    fn enter_prefers_files_in_view_order() {
        let files = vec![
            item("C:/d1", true),
            item("C:/a.txt", false),
            item("C:/d2", true),
            item("C:/b.txt", false),
        ];
        let sel: HashSet<PathBuf> = files.iter().map(|f| f.path.clone()).collect();
        match enter_action(&files, &sel) {
            Some(ItemViewerAction::OpenWithDefault(p)) => {
                assert_eq!(
                    p,
                    vec![PathBuf::from("C:/a.txt"), PathBuf::from("C:/b.txt")]
                );
            }
            _ => panic!("expected OpenWithDefault"),
        }
    }

    #[test]
    fn enter_with_only_dirs_opens_first_in_view_order() {
        let files = vec![item("C:/d1", true), item("C:/d2", true)];
        let sel: HashSet<PathBuf> = files.iter().map(|f| f.path.clone()).collect();
        for _ in 0..5 {
            match enter_action(&files, &sel) {
                Some(ItemViewerAction::Open(p)) => assert_eq!(p, PathBuf::from("C:/d1")),
                _ => panic!("expected Open"),
            }
        }
        assert!(enter_action(&files, &HashSet::new()).is_none());
    }
}
