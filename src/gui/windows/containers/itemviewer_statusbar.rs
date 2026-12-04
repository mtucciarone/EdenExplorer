use crate::core::i18n::I18n;
use crate::core::utils::files::format_size;
use crate::gui::icon_system::{AppIcon, StyledIcon, paint_icon};
use crate::gui::theme::ThemePalette;
use crate::gui::windows::containers::structs::{FilterState, ItemViewerFolderSizeState, TabView};
use crate::gui::windows::structs::SettingsWindow;
use eframe::egui;
use std::collections::HashMap;
use std::path::PathBuf;

const RIGHT_MARGIN: f32 = 20.0;
const LEFT_MARGIN: f32 = 20.0;
const COLUMN_SPACING: f32 = 20.0;
const FILES_COLUMN_WIDTH: f32 = 56.0;
const FOLDERS_COLUMN_WIDTH: f32 = 56.0;
const SIZE_COLUMN_WIDTH: f32 = 76.0;
const STATUS_ICON_GAP: f32 = 4.0;

fn filter_status_key(query: &str) -> &'static str {
    if query.is_empty() {
        "itemviewer_filter_hint"
    } else {
        "itemviewer_filter_cancel_hint"
    }
}

fn activate_filter(filter_state: &mut FilterState) {
    filter_state.active = true;
    filter_state.focus_requested = false;
    filter_state.dirty = true;
}

pub fn draw_itemviewer_statusbar(
    ui: &mut egui::Ui,
    i18n: &I18n,
    palette: &ThemePalette,
    view: &mut TabView,
    is_drive_view: bool,
    folder_sizes: &HashMap<PathBuf, ItemViewerFolderSizeState>,
    settings_window: &SettingsWindow,
) {
    let rect = ui.max_rect();

    if is_drive_view {
        return;
    }

    let filter_label = i18n.tr(filter_status_key(&view.item_viewer_filter_state.query));
    ui.allocate_space(egui::vec2(LEFT_MARGIN, 0.0));
    let filter_button = ui.add(
        egui::Button::new(
            egui::RichText::new(filter_label)
                .size(palette.text_size)
                .color(ui.visuals().weak_text_color()),
        )
        .frame(false),
    );
    if filter_button.clicked() {
        activate_filter(&mut view.item_viewer_filter_state);
    }

    let mut dir_count = 0usize;
    let mut file_count = 0usize;

    for &idx in &view.item_viewer_filter_state.cached_indices {
        if view.files[idx].is_dir {
            dir_count += 1;
        } else {
            file_count += 1;
        }
    }

    let total_size = view
        .item_viewer_filter_state
        .cached_indices
        .iter()
        .map(|&idx| {
            let item = &view.files[idx];
            if item.is_dir {
                folder_sizes
                    .get(&item.path)
                    .filter(|state| state.done)
                    .map(|state| state.bytes)
                    .unwrap_or(0)
            } else {
                item.file_size.unwrap_or(0)
            }
        })
        .fold(0u64, u64::saturating_add);

    let text_color = ui.visuals().text_color();
    let font_id = egui::FontId::proportional(palette.text_size);
    let selected_count = view.explorer_state.selected_paths.len();
    let selected_label = if selected_count == 1 {
        i18n.tr("item_capital")
    } else {
        i18n.tr("items_capital")
    };
    let center_y = rect.center().y;
    let mut right = rect.right() - RIGHT_MARGIN;

    draw_status_counter(
        ui,
        right,
        center_y,
        AppIcon::File.regular(),
        file_count,
        &font_id,
        text_color,
    );
    right -= FILES_COLUMN_WIDTH + COLUMN_SPACING;

    draw_status_counter(
        ui,
        right,
        center_y,
        AppIcon::FolderSimple.regular(),
        dir_count,
        &font_id,
        text_color,
    );
    right -= FOLDERS_COLUMN_WIDTH + COLUMN_SPACING;

    draw_status_size(
        ui.painter(),
        right,
        center_y,
        if settings_window.current_settings.folder_scanning_enabled {
            format_size(total_size)
        } else {
            "-".to_string()
        },
        &font_id,
        text_color,
    );
    right -= SIZE_COLUMN_WIDTH + COLUMN_SPACING;

    if selected_count > 0 {
        let selected_text = format!("{selected_count} {selected_label} {}", i18n.tr("selected"));
        draw_status_selected(
            ui.painter(),
            right,
            center_y,
            &selected_text,
            &font_id,
            text_color,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_query_shows_type_to_filter_hint() {
        assert_eq!(filter_status_key(""), "itemviewer_filter_hint");
    }

    #[test]
    fn non_empty_query_shows_escape_cancel_hint() {
        assert_eq!(filter_status_key("report"), "itemviewer_filter_cancel_hint");
    }

    #[test]
    fn activating_filter_requests_focus_and_marks_state_dirty() {
        let mut state = FilterState {
            active: false,
            focus_requested: true,
            dirty: false,
            ..Default::default()
        };

        activate_filter(&mut state);

        assert!(state.active);
        assert!(!state.focus_requested);
        assert!(state.dirty);
    }

    #[test]
    fn status_bar_margins_are_symmetric() {
        assert_eq!(LEFT_MARGIN, RIGHT_MARGIN);
    }
}

fn draw_status_counter(
    ui: &mut egui::Ui,
    right: f32,
    center_y: f32,
    icon: StyledIcon,
    count: usize,
    font_id: &egui::FontId,
    color: egui::Color32,
) {
    let number_right = right;
    let icon_left = number_right + STATUS_ICON_GAP;

    ui.painter().text(
        egui::pos2(number_right, center_y),
        egui::Align2::RIGHT_CENTER,
        count.to_string(),
        font_id.clone(),
        color,
    );

    let icon_size = font_id.size + 2.0;
    let icon_rect = egui::Rect::from_center_size(
        egui::pos2(icon_left + icon_size * 0.5, center_y),
        egui::vec2(icon_size, icon_size),
    );
    paint_icon(ui, icon_rect, icon, icon_size, color);
}

fn draw_status_size(
    painter: &egui::Painter,
    right: f32,
    center_y: f32,
    size: String,
    font_id: &egui::FontId,
    color: egui::Color32,
) {
    painter.text(
        egui::pos2(right, center_y),
        egui::Align2::RIGHT_CENTER,
        size,
        font_id.clone(),
        color,
    );
}

fn draw_status_selected(
    painter: &egui::Painter,
    right: f32,
    center_y: f32,
    text: &str,
    font_id: &egui::FontId,
    color: egui::Color32,
) {
    painter.text(
        egui::pos2(right, center_y),
        egui::Align2::RIGHT_CENTER,
        text,
        font_id.clone(),
        color,
    );
}
