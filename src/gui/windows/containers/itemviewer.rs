use crate::core::contributions::ContributionHost;
use crate::core::fs::FileItem;
use crate::core::i18n::I18n;
use crate::core::utils::text::apply_eden_text_overrides;
use crate::core::utils::widgets::{apply_eden_visual_overrides, draw_checkbox, eden_button};
use crate::gui::services::GuiPlatformServices;
use crate::gui::theme::ThemePalette;
use crate::gui::utils::{draw_object_drag_ghost, fuzzy_match, truncate_item_text};
use crate::gui::windows::containers::enums::{ItemViewerAction, ItemViewerHeaderColumn};
use crate::gui::windows::containers::itemviewer_gallery::draw_gallery_view;
use crate::gui::windows::containers::itemviewer_helper::*;
use crate::gui::windows::containers::structs::{
    ItemViewerDisplayMode, ItemViewerFolderSizeState, ItemViewerLayout, ItemViewerNavBarAction,
    RenameState, TabView, TagInfo, TagsState,
};
use crate::gui::windows::structs::{SettingsWindow, ThemeCustomizer};
use crate::platform::WindowHandle;
use crate::platform::windows::icons::IconCache;
use eframe::egui;
use egui::containers::{Popup, PopupCloseBehavior};
use egui::{FontFamily, FontId};
use egui_extras::{Column, TableBuilder};
use std::collections::{HashMap, HashSet};
use std::path::PathBuf;

pub fn draw_item_viewer(
    ui: &mut egui::Ui,
    i18n: &I18n,
    view: &mut TabView,
    folder_sizes: &HashMap<PathBuf, ItemViewerFolderSizeState>,
    paste_enabled: bool,
    clipboard_set: &HashSet<PathBuf>,
    is_cut_mode: bool,
    is_drive_view: bool,
    is_recycle_bin_view: bool,
    show_hidden_files_folders: bool,
    show_item_viewer_icons: bool,
    show_file_extensions: bool,
    icon_cache: &IconCache,
    rename_state: &mut Option<RenameState>,
    palette: &ThemePalette,
    file_type_cache: &mut HashMap<String, String>,
    file_size_text_cache: &mut HashMap<PathBuf, (u64, String)>,
    folder_size_text_cache: &mut HashMap<PathBuf, (u64, bool, String)>,
    drive_size_text_cache: &mut HashMap<PathBuf, (u64, u64, String)>,
    external_drag_to_internal_hover: &mut bool,
    tabbar_action: &mut Option<ItemViewerNavBarAction>,
    drag_active: bool,
    native_drag_active: bool,
    drag_hover_target: Option<PathBuf>,
    hovered_drop_target_out: &mut Option<PathBuf>,
    hovered_drop_target_rect_out: &mut Option<egui::Rect>,
    tags_state: &mut TagsState,
    theme_customizer_window: &mut ThemeCustomizer,
    settings_window: &mut SettingsWindow,
    contributions: &mut dyn ContributionHost,
    platform_services: &dyn GuiPlatformServices,
    window_handle: Option<WindowHandle>,
    is_focused: bool,
    active_tab_id: u64,
    viewport_width: f32,
) -> Option<ItemViewerAction> {
    draw_virtual_search_bar(ui, view, contributions, palette);
    let display_mode = view.display_mode;
    let files = &view.files;
    let sort_column = view.sort_column;
    let sort_ascending = view.sort_ascending;
    let sort_keys = view.sort_keys.clone();
    let column_state = &mut view.column_state;
    let filter_state = &mut view.item_viewer_filter_state;
    let drag_state = &mut view.drag_state;
    let explorer_state = &mut view.explorer_state;
    let current_dir = view.nav.current.clone();
    let is_loading = view.is_loading;
    let font_id = FontId::new(palette.text_size, FontFamily::Proportional);
    let mut hovered_drop_target: Option<PathBuf> = None;
    let mut hovered_drop_target_rect: Option<egui::Rect> = None;
    draw_external_to_internal_drag_overlay(ui, i18n, *external_drag_to_internal_hover, palette);

    let layout = compute_layout(ui, is_drive_view, is_recycle_bin_view, palette);
    let modal_input_blocked =
        tags_state.picker.is_some() || theme_customizer_window.open || settings_window.open;

    let mut action: Option<ItemViewerAction> = None;

    let filter_changed = filter_state.dirty
        || filter_state.query != filter_state.last_query
        || filter_state.last_files_len != files.len()
        || filter_state.last_show_hidden_files_folders != show_hidden_files_folders;

    if filter_changed {
        filter_state.cached_indices = files
            .iter()
            .enumerate()
            .filter(|(_, f)| {
                (show_hidden_files_folders || !f.is_hidden)
                    && fuzzy_match(&f.name, &filter_state.query)
            })
            .map(|(i, _)| i)
            .collect();

        filter_state.last_query = filter_state.query.clone();
        filter_state.last_files_len = files.len();
        filter_state.last_show_hidden_files_folders = show_hidden_files_folders;
        filter_state.dirty = false;
    }

    let visible_items_empty = filter_state.cached_indices.is_empty();
    if filter_changed
        && explorer_state.selected_paths.iter().any(|selected| {
            !filter_state
                .cached_indices
                .iter()
                .any(|&i| &files[i].path == selected)
        })
    {
        explorer_state.selected_paths.clear();
        explorer_state.selection_anchor = None;
        explorer_state.selection_focus = None;
    }

    if !modal_input_blocked && is_focused {
        if let Some(global_action) = handle_global_actions(
            ui,
            files,
            tabbar_action,
            rename_state,
            filter_state,
            drag_state,
            explorer_state,
            is_cut_mode,
            is_drive_view,
            is_recycle_bin_view,
            theme_customizer_window,
            settings_window,
            platform_services,
            window_handle,
        ) {
            action = Some(global_action);
        }
    }

    if drag_active {
        let unknown_label = &i18n.tr("unknown");
        let label = if drag_state.source_items.len() == 1 {
            drag_state
                .source_items
                .first()
                .and_then(|p| p.file_name())
                .and_then(|n| n.to_str())
                .unwrap_or(unknown_label)
        } else {
            &i18n.tr("drag_items")
        };

        draw_object_drag_ghost(ui, palette, label, false, drag_state.ghost_offset);
    }

    if display_mode == ItemViewerDisplayMode::Gallery && !is_drive_view && !is_recycle_bin_view {
        let gallery_action = draw_gallery_view(
            ui,
            i18n,
            files,
            &filter_state.cached_indices,
            sort_column,
            sort_ascending,
            explorer_state,
            rename_state,
            drag_state,
            &mut view.thumbnail_service,
            &mut view.gallery_state,
            paste_enabled,
            clipboard_set,
            is_cut_mode,
            icon_cache,
            show_file_extensions,
            palette,
            external_drag_to_internal_hover,
            drag_active,
            native_drag_active,
            drag_hover_target,
            hovered_drop_target_out,
            hovered_drop_target_rect_out,
            theme_customizer_window,
            settings_window,
            contributions,
            platform_services,
            window_handle,
            modal_input_blocked,
            is_focused,
            active_tab_id,
            current_dir,
        )
        .or(action);
        if filter_state.active {
            draw_filter_popup(ui, i18n, palette, filter_state);
        }
        return gallery_action;
    }

    if visible_items_empty {
        let empty_action = draw_empty_item_viewer_area(
            ui,
            i18n,
            palette,
            paste_enabled,
            is_drive_view,
            is_recycle_bin_view,
            &current_dir,
            drag_state,
            contributions,
            modal_input_blocked,
            is_loading && files.is_empty(),
        )
        .or(action);
        if filter_state.active {
            draw_filter_popup(ui, i18n, palette, filter_state);
        }
        return empty_action;
    }

    let mut current_hovered_drop_target: Option<PathBuf> = None;
    let mut current_hovered_drop_target_rect: Option<egui::Rect> = None;
    let mut best_hovered_row: Option<(f32, bool, PathBuf, egui::Rect)> = None;
    let drag_hover_active = ui.ctx().input(|i| {
        drag_active
            || native_drag_active
            || i.raw.hovered_files.iter().any(|file| file.path.is_some())
    });
    let external_file_hover = ui
        .ctx()
        .input(|i| i.raw.hovered_files.iter().any(|file| file.path.is_some()));
    let pointer_pos = ui
        .ctx()
        .input(|i| i.pointer.interact_pos().or_else(|| i.pointer.hover_pos()));
    let pointer_released = ui.ctx().input(|i| i.pointer.primary_released());
    let hovered_target_ref = drag_hover_target.as_ref();

    if !visible_items_empty {
        let modifiers = ui.ctx().input(|i| i.modifiers);
        let arrow_nav = ui.ctx().input(|i| {
            i.key_pressed(egui::Key::ArrowDown)
                || i.key_pressed(egui::Key::ArrowUp)
                || i.key_pressed(egui::Key::Home)
                || i.key_pressed(egui::Key::End)
                || i.key_pressed(egui::Key::PageUp)
                || i.key_pressed(egui::Key::PageDown)
        });

        let column_layout = compute_item_viewer_column_layout(
            ui,
            i18n,
            column_state,
            filter_state,
            files,
            folder_sizes,
            is_drive_view,
            is_recycle_bin_view,
            show_item_viewer_icons,
            show_file_extensions,
            palette,
            &font_id,
            file_type_cache,
            platform_services,
            file_size_text_cache,
            folder_size_text_cache,
            drive_size_text_cache,
            viewport_width,
        );

        if column_layout.column_sizes_changed {
            action = Some(ItemViewerAction::ColumnSizesChanged { finished: true });
        }

        let available_height = ui.available_height();
        let page_size = (available_height / layout.row_height).floor().max(1.0) as usize;

        if !modal_input_blocked && is_focused {
            if let Some(a) = handle_keyboard_navigation(
                ui.ctx(),
                &filter_state.cached_indices,
                files,
                layout.is_drive_view,
                page_size,
                explorer_state,
            ) {
                action = Some(a);
            }
        }
        // IMPORTANT: register background interaction before TableBuilder.
        let bg_response = table_background_response(ui);
        let table_rect = ui.available_rect_before_wrap();
        let left_margin = if layout.is_drive_view { 4.0 } else { 0.0 };
        let table_rect = egui::Rect::from_min_max(
            egui::pos2(table_rect.left() + left_margin, table_rect.top()),
            table_rect.right_bottom(),
        );

        ui.scope_builder(egui::UiBuilder::new().max_rect(table_rect), |ui| {
            ui.visuals_mut().widgets.noninteractive.bg_stroke =
                egui::Stroke::new(1.0, palette.borders_default);
            let table_id_salt = egui::Id::unique((
                "item_viewer_table",
                active_tab_id,
                &current_dir,
                is_drive_view,
                is_recycle_bin_view,
                column_state.layout_generation,
            ));
            let table_state_id = ui.scope_id().with(table_id_salt);
            let checkbox_column_count = if layout.is_drive_view { 0 } else { 1 };
            let resize_handle_count = column_layout.ordered_columns.len() + checkbox_column_count;
            let column_resize_active = (0..resize_handle_count).any(|index| {
                ui.ctx()
                    .is_being_dragged(table_state_id.with("resize_column").with(index))
            });
            set_item_viewer_column_resize_active(ui, column_resize_active);

            // ui.spacing_mut().item_spacing.x = 0.0;

            let mut table = TableBuilder::new(ui)
                .vscroll(true)
                .max_scroll_height(available_height)
                .min_scrolled_height(0.0)
                .auto_shrink([false, false])
                .striped(false)
                // .cell_margin(egui::Margin::ZERO)
                .sense(if layout.is_drive_view {
                    egui::Sense::click()
                } else {
                    egui::Sense::click_and_drag()
                })
                .animate_scrolling(true)
                .resizable(true)
                .id_salt(table_id_salt);

            // If we have a pending selection from a refresh, scroll to it and select it
            if let Some(pending_paths) = explorer_state.pending_selection_paths.clone() {
                let mut selected_indices = Vec::with_capacity(pending_paths.len());
                let mut all_found = true;

                for path in &pending_paths {
                    if let Some(idx) = filter_state
                        .cached_indices
                        .iter()
                        .position(|&i| &files[i].path == path)
                    {
                        selected_indices.push(idx);
                    } else {
                        all_found = false;
                        break;
                    }
                }

                if all_found && !selected_indices.is_empty() {
                    selected_indices.sort_unstable();
                    table = table.scroll_to_row(selected_indices[0], Some(egui::Align::Center));

                    explorer_state.selected_paths.clear();
                    for path in pending_paths {
                        explorer_state.selected_paths.insert(path);
                    }
                    explorer_state.selection_anchor = Some(selected_indices[0]);
                    explorer_state.selection_focus = Some(*selected_indices.last().unwrap());
                    explorer_state.pending_selection_paths = None;
                }
            }

            // If we have a navigation selection, scroll to it and select it
            if let Some(nav_path) = &explorer_state.navigation_selection {
                if let Some(idx) = filter_state
                    .cached_indices
                    .iter()
                    .position(|&i| &files[i].path == nav_path)
                {
                    table = table.scroll_to_row(idx, Some(egui::Align::Center));

                    // Auto-select the navigation item
                    explorer_state.selected_paths.clear();
                    explorer_state.selected_paths.insert(nav_path.clone());
                    explorer_state.selection_anchor = Some(idx);
                    explorer_state.selection_focus = Some(idx);

                    explorer_state.navigation_selection = None;
                }
            }

            // If selection changed via keyboard, keep it in view
            if arrow_nav {
                if let Some(focus_idx) = explorer_state.selection_focus {
                    if focus_idx < filter_state.cached_indices.len() {
                        table = table.scroll_to_row(focus_idx, Some(egui::Align::Center));
                    }
                }
            }

            if !layout.is_drive_view {
                table = table.column(Column::exact(16.0).clip(true));
            }

            for &column in &column_layout.ordered_columns {
                let column = match column {
                    ItemViewerHeaderColumn::Name => Column::initial(column_layout.name_width)
                        .at_least(180.0)
                        .resizable(true),

                    ItemViewerHeaderColumn::OriginalDirectory => {
                        Column::initial(column_layout.original_directory_width)
                            .at_least(200.0)
                            .resizable(true)
                    }

                    ItemViewerHeaderColumn::Type => Column::initial(column_layout.type_width)
                        .at_least(60.0)
                        .resizable(true),

                    ItemViewerHeaderColumn::Size => Column::initial(column_layout.size_width)
                        .at_least(if is_drive_view { 120.0 } else { 75.0 })
                        .resizable(true),

                    ItemViewerHeaderColumn::Tags => Column::initial(column_layout.tags_width)
                        .at_least(140.0)
                        .resizable(true),

                    ItemViewerHeaderColumn::Modified => {
                        Column::initial(column_layout.modified_width)
                            .at_least(100.0)
                            .resizable(true)
                    }

                    ItemViewerHeaderColumn::Created => Column::initial(column_layout.created_width)
                        .at_least(100.0)
                        .resizable(true),

                    ItemViewerHeaderColumn::Deleted => Column::initial(column_layout.deleted_width)
                        .at_least(100.0)
                        .resizable(true),

                    ItemViewerHeaderColumn::Usage => Column::initial(column_layout.usage_width)
                        .at_least(150.0)
                        .resizable(true),
                };

                table = table.column(column);
            }

            let mut actual_column_widths = Vec::new();

            table
                .header(layout.header_height, |mut header| {
                    if let Some(a) = draw_item_viewer_header(
                        i18n,
                        &mut header,
                        layout.is_drive_view,
                        layout.is_recycle_bin_view,
                        &column_layout.ordered_columns,
                        &filter_state.cached_indices,
                        files,
                        &sort_keys,
                        &palette,
                        explorer_state,
                        &*column_state,
                    ) {
                        action = Some(a);
                    }
                })
                .body(|mut body| {
                    // Capture the actual widths after TableBuilder has applied any
                    // user-driven column resizing.
                    actual_column_widths.extend_from_slice(body.widths());
                    let hovered_drop_target = &mut hovered_drop_target;
                    let filtered_indices = &filter_state.cached_indices;

                    // egui_extras highlights the row that was hovered on the previous
                    // frame, so the highlight trails the cursor. Paint it ourselves from
                    // this frame's hover instead, into a slot reserved under the cells.
                    let row_hover_painter = body.ui_mut().painter().clone();
                    let row_hover_fill = body.ui_mut().visuals().widgets.hovered.bg_fill;
                    // let row_hover_expand = body.ui_mut().spacing().item_spacing;
                    let row_hover_expand = 0.5 * body.ui_mut().spacing().item_spacing;

                    body.rows(layout.row_height, filtered_indices.len(), |mut row| {
                        let idx = row.index();
                        let file = &files[filtered_indices[idx]];
                        let is_non_ntfs_drive = layout.is_drive_view
                            && crate::platform::gui_platform_services()
                                .is_raw_physical_drive_path(&file.path);
                        let is_selected = explorer_state.selected_paths.contains(&file.path);
                        row.set_selected(is_selected);
                        row.set_hovered(false);
                        let row_hover_slot = row_hover_painter.add(egui::Shape::Noop);
                        let is_cut = is_cut_mode && clipboard_set.contains(&file.path);

                        if !layout.is_drive_view {
                            row.col(|ui| {
                                let mut checked = is_selected;

                                if draw_checkbox(ui, palette, &mut checked, &file.path).clicked() {
                                    if checked {
                                        action = Some(ItemViewerAction::Select(file.path.clone()));
                                    } else {
                                        action =
                                            Some(ItemViewerAction::Deselect(file.path.clone()));
                                    }
                                }
                            });
                        }

                        for &column in &column_layout.ordered_columns {
                            row.col(|ui| {
                                draw_item_viewer_row_column(
                                    ui,
                                    column,
                                    file,
                                    &layout,
                                    i18n,
                                    icon_cache,
                                    is_selected,
                                    is_cut,
                                    palette,
                                    &font_id,
                                    platform_services,
                                    rename_state,
                                    show_item_viewer_icons,
                                    show_file_extensions,
                                    folder_sizes,
                                    file_type_cache,
                                    file_size_text_cache,
                                    folder_size_text_cache,
                                    drive_size_text_cache,
                                    tags_state,
                                    &mut action,
                                );
                            });
                        }

                        let row_resp = row.response();

                        if row_resp.hovered() && !is_selected {
                            let row_rect = row_resp.rect;

                            row_hover_painter.set(
                                row_hover_slot,
                                egui::epaint::RectShape::filled(
                                    egui::emath::GuiRounding::round_ui(
                                        row_rect.expand2(row_hover_expand),
                                    ),
                                    egui::CornerRadius::ZERO,
                                    row_hover_fill,
                                ),
                            );
                            row_hover_painter.set(
                                row_hover_slot,
                                egui::epaint::RectShape::filled(
                                    egui::emath::GuiRounding::round_ui(
                                        row_rect.expand2(row_hover_expand),
                                    ),
                                    egui::CornerRadius::ZERO,
                                    row_hover_fill,
                                ),
                            );
                        }

                        if drag_hover_active {
                            if let Some(target) = hovered_target_ref {
                                if &file.path == target && file.is_dir {
                                    current_hovered_drop_target = Some(file.path.clone());
                                    current_hovered_drop_target_rect = Some(row_resp.rect);
                                }
                            } else if let Some(pointer) = pointer_pos {
                                if row_resp.rect.contains(pointer) {
                                    let is_dir = file.is_dir;
                                    let row_top = row_resp.rect.top();
                                    let row_rect = {
                                        let row_min = row_resp.rect.min;
                                        let row_max = egui::pos2(
                                            row_resp.rect.max.x,
                                            row_resp.rect.min.y + layout.row_height,
                                        );
                                        egui::Rect::from_min_max(row_min, row_max)
                                    };
                                    match &best_hovered_row {
                                        Some((best_top, _, _, _)) if *best_top >= row_top => {}
                                        _ => {
                                            best_hovered_row = Some((
                                                row_top,
                                                is_dir,
                                                file.path.clone(),
                                                row_rect,
                                            ));
                                        }
                                    }
                                }
                            }
                        }

                        if row_resp.drag_started() && !is_non_ntfs_drive {
                            let pointer_pos = row_resp.interact_pointer_pos();

                            drag_state.start_pos = pointer_pos;
                            drag_state.ghost_offset = pointer_pos
                                .map(|pos| pos - row_resp.rect.min)
                                .unwrap_or_default();

                            drag_state.active = false;
                            drag_state.source_items.clear();

                            if explorer_state.selected_paths.contains(&file.path) {
                                drag_state.source_items =
                                    explorer_state.selected_paths.iter().cloned().collect();
                            } else {
                                explorer_state.selected_paths.clear();
                                explorer_state.selected_paths.insert(file.path.clone());
                                explorer_state.selection_anchor = Some(idx);
                                explorer_state.selection_focus = Some(idx);
                                drag_state.source_items = vec![file.path.clone()];
                            }
                        }

                        // A drag only exists while the primary button is held. Without this,
                        // a press that never crossed the threshold leaves a stale start_pos and
                        // the next pointer move would start a button-less drag.
                        if !drag_state.active && !row_resp.ctx.input(|i| i.pointer.primary_down()) {
                            drag_state.start_pos = None;
                            drag_state.source_items.clear();
                        }

                        if let (Some(start), Some(current)) = (
                            drag_state.start_pos,
                            row_resp.ctx.input(|i| i.pointer.hover_pos()),
                        ) {
                            if !drag_state.active
                                && !drag_state.source_items.is_empty()
                                && start.distance(current) > 4.0
                            {
                                drag_state.active = true;
                            }
                        }

                        if row_resp.clicked() && !drag_state.active {
                            if is_non_ntfs_drive {
                                explorer_state.non_ntfs_popup_path = Some(file.path.clone());
                            } else if let Some(a) = handle_row_click(
                                idx,
                                file,
                                modifiers,
                                &filter_state.cached_indices,
                                files,
                                drag_state,
                                explorer_state,
                            ) {
                                action = Some(a);
                            }
                        }

                        if row_resp.double_clicked() && !drag_state.active && !is_non_ntfs_drive {
                            if let Some(a) =
                                double_click_action(file, modifiers, is_recycle_bin_view)
                            {
                                action = Some(a);
                            }
                        }

                        if row_resp.middle_clicked()
                            && file.is_dir
                            && !is_non_ntfs_drive
                            && !is_recycle_bin_view
                        {
                            action = Some(ItemViewerAction::OpenInBackgroundTab(file.path.clone()));
                        }

                        let context_menu_open =
                            Popup::is_id_open(&row_resp.ctx, Popup::default_response_id(&row_resp));
                        if !is_non_ntfs_drive
                            && (row_resp.secondary_clicked()
                                || row_resp.clicked()
                                || context_menu_open)
                        {
                            Popup::context_menu(&row_resp)
                                .close_behavior(PopupCloseBehavior::CloseOnClickOutside)
                                .show(|ui| {
                                    egui::ScrollArea::vertical()
                                        .max_height(ui.ctx().viewport_rect().height() * 0.75)
                                        .show(ui, |ui| {
                                            handle_context_menu_actions(
                                                ui,
                                                i18n,
                                                file,
                                                is_selected,
                                                paste_enabled,
                                                layout.is_drive_view,
                                                is_recycle_bin_view,
                                                is_cut,
                                                &mut action,
                                                palette,
                                                explorer_state,
                                                settings_window,
                                                contributions,
                                                platform_services,
                                                window_handle,
                                            );
                                        });
                                });
                        }
                    });

                    // ------------------- END OF ROW HANDLING -------------------

                    if let Some((_, is_dir, path, rect)) = best_hovered_row.take() {
                        if is_dir {
                            current_hovered_drop_target = Some(path);
                            current_hovered_drop_target_rect = Some(rect);
                        }
                    }

                    *hovered_drop_target = current_hovered_drop_target.clone();
                    hovered_drop_target_rect = current_hovered_drop_target_rect;
                });

            // ------------------- END OF TABLE VIEW -------------------
            let column_resize_finished = (0..actual_column_widths.len()).any(|index| {
                let resize_id = table_state_id.with("resize_column").with(index);
                ui.ctx()
                    .read_response(resize_id)
                    .is_some_and(|response| response.drag_stopped())
            });

            for (column_index, &column) in column_layout.ordered_columns.iter().enumerate() {
                let table_index = column_index + checkbox_column_count;

                let Some(&actual_width) = actual_column_widths.get(table_index) else {
                    continue;
                };

                let stored_width =
                    column_state.column_width(is_drive_view, is_recycle_bin_view, column);

                if stored_width.map_or(true, |stored| (stored - actual_width).abs() > 0.5) {
                    column_state.set_column_width(
                        is_drive_view,
                        is_recycle_bin_view,
                        column,
                        actual_width,
                    );

                    action = Some(ItemViewerAction::ColumnSizesChanged {
                        finished: column_resize_finished,
                    });
                }
            }

            if column_resize_finished {
                action = Some(ItemViewerAction::ColumnSizesChanged { finished: true });
            }

            let divider_tolerance = ui.style().interaction.resize_grab_radius_side + 3.0;
            let divider_double_clicked_column = ui.ctx().input(|input| {
                let Some(pointer_pos) = input.pointer.interact_pos() else {
                    return None;
                };
                if !input
                    .pointer
                    .button_double_clicked(egui::PointerButton::Primary)
                    || !table_rect.contains(pointer_pos)
                {
                    return None;
                }

                let spacing_x = ui.spacing().item_spacing.x;
                let mut divider_x = table_rect.left() - spacing_x * 0.5;
                for (table_index, width) in actual_column_widths.iter().enumerate() {
                    divider_x += *width + spacing_x;
                    if (pointer_pos.x - divider_x).abs() <= divider_tolerance {
                        return table_index.checked_sub(checkbox_column_count).and_then(
                            |column_index| column_layout.ordered_columns.get(column_index).copied(),
                        );
                    }
                }
                None
            });

            if let Some(column) = divider_double_clicked_column {
                action = Some(ItemViewerAction::FitColumn(column));
            }

            let divider_double_clicked_column = (0..actual_column_widths.len()).find_map(|index| {
                let resize_id = table_state_id.with("resize_column").with(index);
                ui.ctx()
                    .read_response(resize_id)
                    .filter(|response| response.double_clicked())
                    .and_then(|_| {
                        index
                            .checked_sub(checkbox_column_count)
                            .and_then(|column_index| {
                                column_layout.ordered_columns.get(column_index).copied()
                            })
                    })
            });

            if let Some(column) = divider_double_clicked_column {
                action = Some(ItemViewerAction::FitColumn(column));
            }

            if let Some(rect) = hovered_drop_target_rect {
                let painter = ui.ctx().layer_painter(egui::LayerId::new(
                    egui::Order::Foreground,
                    egui::Id::unique("drop_highlight"),
                ));
                painter.rect_filled(
                    rect,
                    egui::CornerRadius::same(palette.medium_radius),
                    palette.primary.linear_multiply(0.1),
                );
                painter.rect_stroke(
                    rect,
                    egui::CornerRadius::same(palette.medium_radius),
                    egui::Stroke::new(1.5, palette.primary_active),
                    egui::StrokeKind::Outside,
                );
            }

            *hovered_drop_target_out = hovered_drop_target.clone();
            *hovered_drop_target_rect_out = hovered_drop_target_rect;

            if !modal_input_blocked
                && is_focused
                && rename_state.is_none()
                && !ui.ctx().egui_wants_keyboard_input()
            {
                if let Some(a) = handle_keyboard_navigation(
                    ui.ctx(),
                    &filter_state.cached_indices,
                    files,
                    layout.is_drive_view,
                    page_size,
                    explorer_state,
                ) {
                    if action.is_none() {
                        action = Some(a);
                    }
                }
            }

            // --- Drag and Drop Detection ---
            *external_drag_to_internal_hover = native_drag_active || external_file_hover;
            // Fill remaining space so empty area is interactable
            if drag_state.active && pointer_released {
                let target_dir = current_hovered_drop_target
                    .clone()
                    .or_else(|| bg_response.hovered().then(|| current_dir.clone()));

                if let Some(target_dir) = target_dir {
                    action = Some(ItemViewerAction::MoveItems {
                        sources: drag_state.source_items.clone(),
                        target_dir,
                    });
                }
            }

            if !modal_input_blocked {
                if bg_response.clicked() {
                    action = Some(ItemViewerAction::DeselectAll);
                }

                if !layout.is_drive_view && !is_recycle_bin_view {
                    Popup::context_menu(&bg_response)
                        .close_behavior(PopupCloseBehavior::CloseOnClickOutside)
                        .show(|ui| {
                            draw_background_context_menu(
                                ui,
                                i18n,
                                palette,
                                paste_enabled,
                                &current_dir,
                                &mut action,
                                contributions,
                            );
                        });
                } else if is_recycle_bin_view {
                    Popup::context_menu(&bg_response)
                        .close_behavior(PopupCloseBehavior::CloseOnClickOutside)
                        .show(|ui| {
                            apply_eden_text_overrides(ui, palette);
                            if ui.button(i18n.tr("tooltip_refresh")).clicked() {
                                action = Some(ItemViewerAction::RefreshCurrentDirectory);
                                ui.close();
                            }
                        });
                }
            }

            if let Some(_path) = explorer_state.non_ntfs_popup_path.clone() {
                let mut open = true;
                egui::Window::new(i18n.tr("non_nftsdrive"))
                    .collapsible(false)
                    .resizable(false)
                    .anchor(egui::Align2::CENTER_CENTER, egui::vec2(0.0, 0.0))
                    .open(&mut open)
                    .show(ui.ctx(), |ui| {
                        ui.label(
                            egui::RichText::new(i18n.tr("non_nftsdrive_fulllabel"))
                                .size(palette.text_size)
                                .color(palette.tooltip_text_color)
                                .font(font_id.clone()),
                        );
                        ui.add_space(8.0);
                        ui.horizontal(|ui| {
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    if ui.button(i18n.tr("ok")).clicked() {
                                        explorer_state.non_ntfs_popup_path = None;
                                    }
                                },
                            );
                        });
                    });
                if !open {
                    explorer_state.non_ntfs_popup_path = None;
                }
            }
        });

        if filter_state.active {
            draw_filter_popup(ui, i18n, palette, filter_state);
        }

        action
    } else {
        if filter_state.active {
            draw_filter_popup(ui, i18n, palette, filter_state);
        }
        return action;
    }
}

fn draw_virtual_search_bar(
    ui: &mut egui::Ui,
    view: &mut TabView,
    contributions: &mut dyn ContributionHost,
    palette: &ThemePalette,
) {
    let Some(result_view) = view.virtual_results.as_mut() else {
        return;
    };
    apply_eden_visual_overrides(ui, palette);
    apply_eden_text_overrides(ui, palette);
    ui.add_space(4.0);
    let mut submit = false;
    egui::Frame::group(ui.style()).show(ui, |ui| {
        ui.horizontal(|ui| {
            ui.label(egui::RichText::new("Search").strong());
            let input_width = (ui.available_width() - 78.0).max(180.0);
            ui.add_sized(
                [input_width, ui.spacing().interact_size.y],
                egui::TextEdit::singleline(&mut result_view.query),
            );
            submit = eden_button(ui, palette, "Search").clicked();
        });
    });
    if submit {
        if let Some(provider_id) = result_view.provider_id.clone() {
            let query = result_view.query.clone();
            result_view.pending_request_id = contributions.search(&provider_id, query);
            result_view.pending_request_id.is_some().then(|| {
                view.is_loading = true;
                view.files.clear();
                view.item_viewer_filter_state.dirty = true;
            });
        }
    }
    ui.separator();
}

fn draw_item_viewer_row_column(
    ui: &mut egui::Ui,
    column: ItemViewerHeaderColumn,
    file: &FileItem,
    layout: &ItemViewerLayout,
    i18n: &I18n,
    icon_cache: &IconCache,
    is_selected: bool,
    is_cut: bool,
    palette: &ThemePalette,
    font_id: &FontId,
    platform_services: &dyn GuiPlatformServices,
    rename_state: &mut Option<RenameState>,
    show_item_viewer_icons: bool,
    show_file_extensions: bool,
    folder_sizes: &HashMap<PathBuf, ItemViewerFolderSizeState>,
    file_type_cache: &mut HashMap<String, String>,
    file_size_text_cache: &mut HashMap<PathBuf, (u64, String)>,
    folder_size_text_cache: &mut HashMap<PathBuf, (u64, bool, String)>,
    drive_size_text_cache: &mut HashMap<PathBuf, (u64, u64, String)>,
    tags_state: &TagsState,
    action: &mut Option<ItemViewerAction>,
) {
    match column {
        ItemViewerHeaderColumn::Name => {
            if let Some(a) = handle_draw_col_name(
                ui,
                i18n,
                file,
                layout,
                icon_cache,
                is_selected,
                is_cut,
                palette,
                font_id,
                rename_state,
                show_item_viewer_icons,
                show_file_extensions,
            ) {
                *action = Some(a);
            }
        }

        ItemViewerHeaderColumn::OriginalDirectory => {
            handle_draw_col_original_directory(
                ui,
                file,
                layout,
                is_selected,
                is_cut,
                palette,
                font_id,
            );
        }

        ItemViewerHeaderColumn::Type => {
            handle_draw_col_type(
                ui,
                file,
                layout,
                is_selected,
                is_cut,
                palette,
                font_id,
                file_type_cache,
                platform_services,
            );
        }

        ItemViewerHeaderColumn::Size => {
            handle_draw_col_size(
                ui,
                file,
                layout,
                folder_sizes,
                is_selected,
                is_cut,
                palette,
                font_id,
                file_size_text_cache,
                folder_size_text_cache,
                drive_size_text_cache,
            );
        }

        ItemViewerHeaderColumn::Tags => {
            let tags = tags_state.tags_for_path(&file.path);
            draw_tag_chips(ui, layout, &tags, palette, font_id);
        }

        ItemViewerHeaderColumn::Modified => {
            handle_draw_col_modified(ui, file, layout, is_selected, is_cut, palette, font_id);
        }

        ItemViewerHeaderColumn::Created => {
            handle_draw_col_created(ui, file, layout, is_selected, is_cut, palette, font_id);
        }

        ItemViewerHeaderColumn::Deleted => {
            handle_draw_col_deleted(ui, file, layout, is_selected, is_cut, palette, font_id);
        }

        ItemViewerHeaderColumn::Usage => {
            handle_draw_col_modified(ui, file, layout, is_selected, is_cut, palette, font_id);
        }
    }
}

fn draw_tag_chips(
    ui: &mut egui::Ui,
    layout: &ItemViewerLayout,
    tags: &[TagInfo],
    palette: &ThemePalette,
    font_id: &FontId,
) {
    let (rect, response) = ui.allocate_exact_size(
        egui::vec2(ui.available_width(), layout.row_height),
        egui::Sense::hover(),
    );
    response.on_hover_cursor(egui::CursorIcon::Default);

    if tags.is_empty() {
        return;
    }

    let chip_height = (layout.row_height - 6.0).max(14.0);
    let chip_radius = ((chip_height * 0.5).min(palette.medium_radius as f32)) as u8;
    let chip_gap = 4.0;
    let hpad = 8.0;
    let available = rect.width();
    let y = rect.center().y - chip_height * 0.5;
    let left = rect.left();
    let n = tags.len();

    // Natural width of each chip (label + horizontal padding on both sides).
    let mut chip_galleys = Vec::with_capacity(n);
    let mut chip_widths = Vec::with_capacity(n);
    for tag in tags {
        let text_color = chip_text_color(tag.color);
        let galley = layout_tag_text(ui, &tag.name, font_id, text_color);
        chip_widths.push(galley.size().x + hpad * 2.0);
        chip_galleys.push(galley);
    }

    // A lone tag is always shown; its label is ellipsized if it overflows.
    if n == 1 {
        draw_truncated_tag_chip(
            ui,
            &tags[0],
            chip_widths[0],
            available,
            left,
            y,
            chip_height,
            chip_radius,
            hpad,
            font_id,
        );
        return;
    }

    // prefix[k] = width of the first k chips laid out side by side (gaps included).
    let mut prefix = vec![0.0f32; n + 1];
    for i in 0..n {
        prefix[i + 1] = prefix[i] + chip_widths[i] + if i > 0 { chip_gap } else { 0.0 };
    }

    // Decide how many whole chips fit, reserving room for a "+N" badge whenever
    // some tags would otherwise be hidden.
    let mut visible = 0usize;
    if prefix[n] <= available {
        visible = n;
    } else {
        for k in (1..n).rev() {
            let badge_label = format!("+{}", n - k);
            let badge_w = layout_tag_text(ui, &badge_label, font_id, egui::Color32::WHITE)
                .size()
                .x
                + hpad * 2.0;
            if prefix[k] + chip_gap + badge_w <= available {
                visible = k;
                break;
            }
        }
    }

    // Column too narrow for even one chip plus a badge: ellipsize the first tag.
    if visible == 0 {
        draw_truncated_tag_chip(
            ui,
            &tags[0],
            chip_widths[0],
            available,
            left,
            y,
            chip_height,
            chip_radius,
            hpad,
            font_id,
        );
        return;
    }

    let mut x = left;
    for (i, tag) in tags.iter().enumerate().take(visible) {
        let chip_rect =
            egui::Rect::from_min_size(egui::pos2(x, y), egui::vec2(chip_widths[i], chip_height));
        paint_tag_chip(
            ui,
            chip_rect,
            chip_radius,
            tag.color,
            chip_galleys[i].clone(),
            hpad,
        );
        x = chip_rect.right() + chip_gap;
    }

    if visible < n {
        let label = format!("+{}", n - visible);
        let galley = layout_tag_text(ui, &label, font_id, egui::Color32::WHITE);
        let badge_w = galley.size().x + hpad * 2.0;
        let badge_rect =
            egui::Rect::from_min_size(egui::pos2(x, y), egui::vec2(badge_w, chip_height));
        paint_tag_chip(
            ui,
            badge_rect,
            chip_radius,
            egui::Color32::from_gray(120),
            galley,
            hpad,
        );
    }
}

fn chip_text_color(fill: egui::Color32) -> egui::Color32 {
    let luminance =
        (fill.r() as f32 * 0.299) + (fill.g() as f32 * 0.587) + (fill.b() as f32 * 0.114);
    if luminance > 155.0 {
        egui::Color32::from_rgb(24, 24, 24)
    } else {
        egui::Color32::WHITE
    }
}

fn layout_tag_text(
    ui: &mut egui::Ui,
    text: &str,
    font_id: &FontId,
    color: egui::Color32,
) -> std::sync::Arc<egui::Galley> {
    ui.fonts_mut(|fonts| fonts.layout_no_wrap(text.to_owned(), font_id.clone(), color))
}

fn paint_tag_chip(
    ui: &mut egui::Ui,
    chip_rect: egui::Rect,
    radius: u8,
    fill: egui::Color32,
    galley: std::sync::Arc<egui::Galley>,
    hpad: f32,
) {
    let text_color = chip_text_color(fill);
    let painter = ui.painter();
    painter.rect_filled(chip_rect, egui::CornerRadius::same(radius), fill);
    painter
        .with_clip_rect(chip_rect.shrink2(egui::vec2(2.0, 0.0)))
        .galley(
            egui::pos2(
                chip_rect.left() + hpad,
                chip_rect.center().y - galley.size().y * 0.5,
            ),
            galley,
            text_color,
        );
}

#[allow(clippy::too_many_arguments)]
fn draw_truncated_tag_chip(
    ui: &mut egui::Ui,
    tag: &TagInfo,
    natural_width: f32,
    available: f32,
    left: f32,
    y: f32,
    chip_height: f32,
    radius: u8,
    hpad: f32,
    font_id: &FontId,
) {
    let chip_w = natural_width.min(available).max(0.0);
    let chip_rect = egui::Rect::from_min_size(egui::pos2(left, y), egui::vec2(chip_w, chip_height));
    let max_text_w = (chip_w - hpad * 2.0).max(0.0);
    let label = truncate_item_text(
        ui,
        &tag.name,
        max_text_w,
        font_id,
        chip_text_color(tag.color),
    )
    .0;
    let galley = layout_tag_text(ui, &label, font_id, chip_text_color(tag.color));
    paint_tag_chip(ui, chip_rect, radius, tag.color, galley, hpad);
}
