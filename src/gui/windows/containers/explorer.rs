use crate::core::contributions::ContributionHost;
use crate::core::i18n::I18n;
use crate::gui::dragdrop::DropTargets;
use crate::gui::services::GuiPlatformServices;
use crate::gui::theme::ThemePalette;
use crate::gui::windows::containers::enums::ItemViewerAction;
use crate::gui::windows::containers::itemviewer::draw_item_viewer;
use crate::gui::windows::containers::itemviewer_navbar::draw_itemviewer_navigation_bar;
use crate::gui::windows::containers::itemviewer_statusbar::draw_itemviewer_statusbar;
use crate::gui::windows::containers::structs::{
    ItemViewerDisplayMode, ItemViewerNavBarAction, RenameState, TabView, TagsState,
};
use crate::gui::windows::structs::{SettingsWindow, ThemeCustomizer};
use crate::platform::WindowHandle;
use crate::platform::windows::icons::IconCache;
use eframe::egui;
use egui::ScrollArea;
use egui_extras::{Size, StripBuilder};
use std::collections::HashMap;
use std::collections::HashSet;
use std::path::PathBuf;

// Draws one view's breadcrumb + item viewer + status bar (the content of
// either half of a split tab, or the whole content area for an unsplit tab).
#[allow(clippy::too_many_arguments)]
pub fn draw_tab_content(
    ui: &mut egui::Ui,
    i18n: &I18n,
    icon_cache: &IconCache,
    palette: &ThemePalette,
    window_handle: Option<WindowHandle>,
    view: &mut TabView,
    tab_id: u64,
    is_favorited: bool,
    folder_sizes: &HashMap<
        PathBuf,
        crate::gui::windows::containers::structs::ItemViewerFolderSizeState,
    >,
    clipboard_has_files: bool,
    clipboard_set: &HashSet<PathBuf>,
    clipboard_is_cut: bool,
    show_hidden_files_folders: bool,
    show_item_viewer_icons: bool,
    show_file_extensions: bool,
    extra_actions_bar: bool,
    rename_state: &mut Option<RenameState>,
    file_type_cache: &mut HashMap<String, String>,
    file_size_text_cache: &mut HashMap<PathBuf, (u64, String)>,
    folder_size_text_cache: &mut HashMap<PathBuf, (u64, bool, String)>,
    drive_size_text_cache: &mut HashMap<PathBuf, (u64, u64, String)>,
    external_drag_to_internal_hover: &mut bool,
    drag_active: bool,
    native_drag_active: bool,
    drag_hover_target: Option<PathBuf>,
    tags_state: &mut TagsState,
    theme_customizer: &mut ThemeCustomizer,
    settings_window: &mut SettingsWindow,
    contributions: &mut dyn ContributionHost,
    platform_services: &dyn GuiPlatformServices,
    drop_targets: &mut DropTargets,
    is_focused: bool,
) -> (Option<ItemViewerNavBarAction>, Option<ItemViewerAction>) {
    let viewport_width = ui.available_width();
    let is_drive_view = view.nav.is_root();
    let is_recycle_bin_view = view.nav.is_recycle_bin();
    let mut hovered_drop_target: Option<PathBuf> = None;
    let mut hovered_drop_target_rect: Option<egui::Rect> = None;
    let mut pending_action: Option<ItemViewerAction> = None;
    let mut tabbar_action = None;

    let font_id = egui::FontId::proportional(palette.text_size);
    let status_height = ui.fonts_mut(|f| f.row_height(&font_id)) + 2.0;
    // approximate height of your breadcrumb/tabbar
    let tabbar_height = 30.0;

    let old_spacing = ui.spacing().item_spacing.y;
    ui.spacing_mut().item_spacing.y = 0.0;
    let content_rect = ui.available_rect_before_wrap();

    StripBuilder::new(ui)
        .size(Size::exact(tabbar_height)) // Tabbar
        .size(Size::remainder()) // Item viewer
        .size(Size::exact(status_height)) // Footer
        .vertical(|mut strip| {
            strip.cell(|ui| {
                tabbar_action = Some(draw_itemviewer_navigation_bar(
                    ui,
                    i18n,
                    icon_cache,
                    view,
                    tab_id,
                    palette,
                    is_favorited,
                    drag_active,
                    drag_hover_target.clone(),
                    extra_actions_bar,
                    clipboard_has_files,
                ));
            });

            strip.cell(|ui| {
                if view.display_mode == ItemViewerDisplayMode::Gallery {
                    pending_action = draw_item_viewer(
                        ui,
                        i18n,
                        view,
                        folder_sizes,
                        clipboard_has_files,
                        clipboard_set,
                        clipboard_is_cut,
                        is_drive_view,
                        is_recycle_bin_view,
                        show_hidden_files_folders,
                        show_item_viewer_icons,
                        show_file_extensions,
                        icon_cache,
                        rename_state,
                        palette,
                        file_type_cache,
                        file_size_text_cache,
                        folder_size_text_cache,
                        drive_size_text_cache,
                        external_drag_to_internal_hover,
                        &mut tabbar_action,
                        drag_active,
                        native_drag_active,
                        drag_hover_target.clone(),
                        &mut hovered_drop_target,
                        &mut hovered_drop_target_rect,
                        tags_state,
                        theme_customizer,
                        settings_window,
                        contributions,
                        platform_services,
                        window_handle,
                        is_focused,
                        tab_id,
                        viewport_width,
                    );
                } else {
                    ScrollArea::horizontal()
                        .id_salt(("item_viewer_horizontal_scroll", tab_id))
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            ui.set_min_width(viewport_width);
                            pending_action = draw_item_viewer(
                                ui,
                                i18n,
                                view,
                                folder_sizes,
                                clipboard_has_files,
                                clipboard_set,
                                clipboard_is_cut,
                                is_drive_view,
                                is_recycle_bin_view,
                                show_hidden_files_folders,
                                show_item_viewer_icons,
                                show_file_extensions,
                                icon_cache,
                                rename_state,
                                palette,
                                file_type_cache,
                                file_size_text_cache,
                                folder_size_text_cache,
                                drive_size_text_cache,
                                external_drag_to_internal_hover,
                                &mut tabbar_action,
                                drag_active,
                                native_drag_active,
                                drag_hover_target.clone(),
                                &mut hovered_drop_target,
                                &mut hovered_drop_target_rect,
                                tags_state,
                                theme_customizer,
                                settings_window,
                                contributions,
                                platform_services,
                                window_handle,
                                is_focused,
                                tab_id,
                                viewport_width,
                            );
                        });
                }
            });

            // A split view renders both panes into the same DropTargets value.
            // Keep an already detected target so rendering the other pane does
            // not erase the first pane's drop region.
            if hovered_drop_target.is_some() {
                drop_targets.item_target.target = hovered_drop_target.clone();
                drop_targets.item_target.rect = hovered_drop_target_rect;
            }
            drop_targets
                .item_background_targets
                .push(crate::gui::dragdrop::DropTargetRegion {
                    target: Some(view.nav.current.clone()),
                    rect: Some(egui::Rect::from_min_max(
                        egui::pos2(content_rect.left(), content_rect.top() + tabbar_height),
                        content_rect.right_bottom(),
                    )),
                });
            if let Some(target) = tabbar_action
                .as_ref()
                .and_then(|a| a.move_files_to_breadcrumb_dir.clone())
            {
                drop_targets.breadcrumb_target.target = Some(target);
                drop_targets.breadcrumb_target.rect = tabbar_action
                    .as_ref()
                    .and_then(|a| a.move_files_to_breadcrumb_dir_rect);
            }

            strip.cell(|ui| {
                draw_itemviewer_statusbar(
                    ui,
                    i18n,
                    palette,
                    view,
                    is_drive_view,
                    folder_sizes,
                    settings_window,
                );
            });
        });

    ui.spacing_mut().item_spacing.y = old_spacing;

    (tabbar_action, pending_action)
}
