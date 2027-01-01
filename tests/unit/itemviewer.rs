use super::draw_item_viewer;
use crate::core::contributions::{ActionContext, ContributionHost, MenuAction, MenuScope};
use crate::core::fs::FileItem;
use crate::core::i18n::I18n;
use crate::gui::theme::{ThemeMode, get_palette};
use crate::gui::utils::SortColumn;
use crate::gui::windows::containers::enums::{ItemViewerAction, ItemViewerHeaderColumn};
use crate::gui::windows::containers::structs::{
    ItemViewerColumnFitRequest, ItemViewerColumnState, TabView, TagsState,
};
use crate::gui::windows::mainwindow_imp::{
    apply_directory_settings_to_view, directory_settings_snapshot_for_view,
    persist_directory_settings_snapshot,
};
use crate::gui::windows::structs::{AppSettings, Navigation, SettingsWindow, ThemeCustomizer};
use crate::platform::windows::icons::IconCache;
use crate::platform::windows::window_services::WindowsGuiPlatformServices;
use eframe::egui;
use std::collections::{HashMap, HashSet};
use std::path::PathBuf;

struct NoopContributions;

impl ContributionHost for NoopContributions {
    fn menu_actions(&self, _scope: MenuScope) -> Vec<MenuAction> {
        Vec::new()
    }

    fn invoke_menu_action(&mut self, _action_id: &str, _context: ActionContext) {}

    fn search(&mut self, _provider_id: &str, _query: String) -> Option<u64> {
        None
    }
}

fn make_file(dir: &str, name: &str) -> FileItem {
    FileItem::new(
        name.to_string(),
        PathBuf::from(dir).join(name),
        false,
        false,
        None,
        Some(4096),
        Some("01/01/2026 12:00".to_string()),
        Some("01/01/2026 12:00".to_string()),
        None,
        None,
        None,
        None,
        None,
    )
}

fn render_item_viewer_pass(
    ctx: &egui::Context,
    icon_cache: &IconCache,
    view: &mut TabView,
    active_tab_id: u64,
) -> Option<ItemViewerAction> {
    let i18n = I18n::new("en-US");
    let palette = get_palette(ThemeMode::Dark);
    let folder_sizes = HashMap::new();
    let clipboard_set = HashSet::new();
    let mut rename_state = None;
    let mut file_type_cache = HashMap::new();
    let mut file_size_text_cache = HashMap::new();
    let mut folder_size_text_cache = HashMap::new();
    let mut drive_size_text_cache = HashMap::new();
    let mut external_drag_to_internal_hover = false;
    let mut tabbar_action = None;
    let mut hovered_drop_target_out = None;
    let mut hovered_drop_target_rect_out = None;
    let mut tags_state = TagsState::default();
    let mut theme_customizer = ThemeCustomizer::default();
    let mut settings_window = SettingsWindow::default();
    let mut contributions = NoopContributions;
    let platform_services = WindowsGuiPlatformServices;

    let raw = egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(
            egui::pos2(0.0, 0.0),
            egui::vec2(1280.0, 720.0),
        )),
        ..Default::default()
    };

    let mut action = None;
    let _ = ctx.run_ui(raw, |ui| {
        egui::CentralPanel::default().show(ui, |ui| {
            action = draw_item_viewer(
                ui,
                &i18n,
                view,
                &folder_sizes,
                false,
                &clipboard_set,
                false,
                false,
                false,
                true,
                false,
                true,
                icon_cache,
                &mut rename_state,
                &palette,
                &mut file_type_cache,
                &mut file_size_text_cache,
                &mut folder_size_text_cache,
                &mut drive_size_text_cache,
                &mut external_drag_to_internal_hover,
                &mut tabbar_action,
                false,
                false,
                None,
                &mut hovered_drop_target_out,
                &mut hovered_drop_target_rect_out,
                &mut tags_state,
                &mut theme_customizer,
                &mut settings_window,
                &mut contributions,
                &platform_services,
                None,
                true,
                active_tab_id,
                1280.0,
            );
        });
    });
    action
}

fn switch_view_directory(
    view: &mut TabView,
    settings: &AppSettings,
    path: PathBuf,
    files: Vec<FileItem>,
) {
    view.nav.go_to(path);
    apply_directory_settings_to_view(view, settings);
    view.files = files;
    view.item_viewer_filter_state.dirty = true;
    view.item_viewer_filter_state.cached_indices.clear();
}

#[test]
fn autofit_single_column_persists_across_folder_navigation() {
    let ctx = egui::Context::default();
    let icon_cache = IconCache::new(ctx.clone());
    let mut settings = AppSettings::default();
    let folder_a = PathBuf::from(r"C:\eden-test-folder-a");
    let folder_b = PathBuf::from(r"C:\eden-test-folder-b");
    let long_name =
        "very_long_filename_to_force_autofit_column_width_expansion_in_table_view_001.txt";

    let mut view = TabView::new(Navigation::new(folder_a.clone()), SortColumn::Name, true);
    apply_directory_settings_to_view(&mut view, &settings);
    view.files = vec![make_file(r"C:\eden-test-folder-a", long_name)];
    view.item_viewer_filter_state.dirty = true;

    let _ = render_item_viewer_pass(&ctx, &icon_cache, &mut view, 1);
    let _ = render_item_viewer_pass(&ctx, &icon_cache, &mut view, 1);

    let initial_name_width = view
        .column_state
        .column_width(false, false, ItemViewerHeaderColumn::Name)
        .expect("name column width must exist");

    view.column_state.pending_fit_request = Some(ItemViewerColumnFitRequest::Column(
        ItemViewerHeaderColumn::Name,
    ));
    view.column_state.bump_layout_generation();

    let fit_action = render_item_viewer_pass(&ctx, &icon_cache, &mut view, 1);
    assert!(matches!(
        fit_action,
        Some(ItemViewerAction::ColumnSizesChanged { finished: true })
    ));

    let fitted_name_width = view
        .column_state
        .column_width(false, false, ItemViewerHeaderColumn::Name)
        .expect("fitted name column width must exist");
    assert!(
        fitted_name_width > initial_name_width + 40.0,
        "expected auto-fit to widen Name column (initial={initial_name_width}, fitted={fitted_name_width})"
    );

    let _ = persist_directory_settings_snapshot(
        &mut settings.directory_settings,
        directory_settings_snapshot_for_view(&view),
    );

    switch_view_directory(
        &mut view,
        &settings,
        folder_b,
        vec![make_file(r"C:\eden-test-folder-b", "short.txt")],
    );
    let _ = render_item_viewer_pass(&ctx, &icon_cache, &mut view, 1);

    switch_view_directory(
        &mut view,
        &settings,
        folder_a,
        vec![make_file(r"C:\eden-test-folder-a", long_name)],
    );
    let _ = render_item_viewer_pass(&ctx, &icon_cache, &mut view, 1);

    let restored_name_width = view
        .column_state
        .column_width(false, false, ItemViewerHeaderColumn::Name)
        .expect("restored name column width must exist");
    assert!(
        (restored_name_width - fitted_name_width).abs() <= 0.5,
        "expected fitted Name column width to persist after returning (fitted={fitted_name_width}, restored={restored_name_width})"
    );
}

#[test]
fn autofit_all_columns_persists_across_folder_navigation_and_saves_immediately() {
    let ctx = egui::Context::default();
    let icon_cache = IconCache::new(ctx.clone());
    let mut settings = AppSettings::default();
    let folder_a = PathBuf::from(r"C:\eden-test-all-folder-a");
    let folder_b = PathBuf::from(r"C:\eden-test-all-folder-b");
    let long_name =
        "very_long_filename_to_force_fit_all_columns_persistence_across_folders_002.txt";

    let mut view = TabView::new(Navigation::new(folder_a.clone()), SortColumn::Name, true);
    apply_directory_settings_to_view(&mut view, &settings);
    view.files = vec![make_file(r"C:\eden-test-all-folder-a", long_name)];
    view.item_viewer_filter_state.dirty = true;

    let _ = render_item_viewer_pass(&ctx, &icon_cache, &mut view, 2);
    let _ = render_item_viewer_pass(&ctx, &icon_cache, &mut view, 2);

    view.column_state.pending_fit_request = Some(ItemViewerColumnFitRequest::All);
    view.column_state.bump_layout_generation();

    let fit_action = render_item_viewer_pass(&ctx, &icon_cache, &mut view, 2);
    assert!(
        matches!(
            fit_action,
            Some(ItemViewerAction::ColumnSizesChanged { finished: true })
        ),
        "expected FitAllColumns to trigger an immediate save"
    );

    let fitted_sizes = view.column_state.file_column_sizes.clone();
    let _ = persist_directory_settings_snapshot(
        &mut settings.directory_settings,
        directory_settings_snapshot_for_view(&view),
    );

    switch_view_directory(
        &mut view,
        &settings,
        folder_b,
        vec![make_file(r"C:\eden-test-all-folder-b", "short.txt")],
    );
    let _ = render_item_viewer_pass(&ctx, &icon_cache, &mut view, 2);

    switch_view_directory(
        &mut view,
        &settings,
        folder_a,
        vec![make_file(r"C:\eden-test-all-folder-a", long_name)],
    );
    let _ = render_item_viewer_pass(&ctx, &icon_cache, &mut view, 2);

    for (index, (fitted, restored)) in fitted_sizes
        .iter()
        .zip(view.column_state.file_column_sizes.iter())
        .enumerate()
    {
        assert!(
            (restored - fitted).abs() <= 0.5,
            "column {index} width did not persist after returning (fitted={fitted}, restored={restored})"
        );
    }
}

#[test]
fn reloading_or_duplicating_views_assigns_distinct_layout_generations() {
    let settings = AppSettings::default();
    let mut view = TabView::new(
        Navigation::new(PathBuf::from(r"C:\eden-test-generations")),
        SortColumn::Name,
        true,
    );

    let mut seen = HashSet::new();
    assert!(seen.insert(view.column_state.layout_generation));

    apply_directory_settings_to_view(&mut view, &settings);
    assert!(seen.insert(view.column_state.layout_generation));

    let duplicated = view.duplicate_as_new();
    assert!(seen.insert(duplicated.column_state.layout_generation));

    let restored = ItemViewerColumnState::from_saved_orders(
        settings.item_viewer_file_column_order.clone(),
        settings.item_viewer_drive_column_order.clone(),
        settings.recycle_bin_column_order.clone(),
        settings.item_viewer_file_column_sizes.clone(),
        settings.item_viewer_drive_column_sizes.clone(),
        settings.recycle_bin_column_sizes.clone(),
    );
    assert!(seen.insert(restored.layout_generation));
}
