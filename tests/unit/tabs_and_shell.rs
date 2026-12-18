#[path = "../common/mod.rs"]
mod common;

use super::{
    MainWindow, active_tab_after_close, move_items_via_shell, prepare_file_location_navigation,
    rename_item_via_shell, tab_index_for_id,
};
use crate::core::utils::tabs::update_tab_infos_cache;
use crate::gui::windows::containers::structs::SplitSide;
use crate::platform::path_service;
use std::path::PathBuf;

#[test]
fn platform_path_service_handles_virtual_and_portable_paths() {
    let service = path_service();
    let my_pc = service.my_pc_path();
    let recycle_bin = service.recycle_bin_path();
    let portable = crate::platform::windows::portable::make_portable_path("device", "DEVICE");

    assert!(service.is_my_pc(&my_pc));
    assert!(service.is_recycle_bin(&recycle_bin));
    assert!(service.is_portable_path(&portable));
    assert!(!service.is_portable_path(&my_pc));
    assert!(service.build_portable_breadcrumbs(&portable).is_some());
}

#[test]
fn closing_tabs_preserves_the_active_tab_or_selects_a_neighbor() {
    for (active, closed, expected) in [
        (2, 0, 'C'),
        (2, 1, 'C'),
        (2, 3, 'C'),
        (2, 2, 'D'),
        (3, 3, 'C'),
        (0, 0, 'B'),
    ] {
        let mut tabs = vec!['A', 'B', 'C', 'D'];
        tabs.remove(closed);
        let next_active = active_tab_after_close(active, closed, tabs.len());
        assert_eq!(tabs[next_active], expected);
    }

    assert_eq!(active_tab_after_close(0, 0, 1), 0);
    assert_eq!(active_tab_after_close(1, 0, 1), 0);
}

#[test]
fn tab_index_for_id_finds_known_and_ignores_stale_ids() {
    let ids = [3u64, 7, 9];
    assert_eq!(tab_index_for_id(ids.into_iter(), 7), Some(1));
    assert_eq!(tab_index_for_id(ids.into_iter(), 8), None);
    assert_eq!(tab_index_for_id(std::iter::empty(), 1), None);
}

#[test]
fn file_location_navigation_marks_tab_metadata_dirty() {
    let mut explorer = MainWindow::default();
    explorer.tab_infos_dirty = false;
    update_tab_infos_cache(
        &explorer.tabs,
        &mut explorer.tab_infos_cache,
        &mut explorer.tab_infos_dirty,
        &explorer.settings_window,
        &explorer.i18n,
    );

    let folder = PathBuf::from(r"C:\eden-test-location");
    let target = folder.join("target.txt");
    prepare_file_location_navigation(&mut explorer, folder.clone(), vec![target.clone()]);

    assert!(explorer.tab_infos_dirty);
    assert_eq!(explorer.current_nav().current, folder);
    assert_eq!(
        explorer
            .active_tab()
            .view(SplitSide::Primary)
            .explorer_state
            .pending_selection_paths,
        Some(vec![target])
    );

    update_tab_infos_cache(
        &explorer.tabs,
        &mut explorer.tab_infos_cache,
        &mut explorer.tab_infos_dirty,
        &explorer.settings_window,
        &explorer.i18n,
    );
    assert_eq!(explorer.tab_infos_cache[0].full_path, folder);
}

#[test]
fn rename_missing_source_returns_error() {
    common::init_com();
    assert!(rename_item_via_shell(&common::missing_path("rename.txt"), "renamed.txt").is_err());
}

#[test]
fn move_skips_vanished_source() {
    common::init_com();
    let sources = [common::missing_path("move.txt")];
    assert!(
        move_items_via_shell(&sources, &std::env::temp_dir())
            .unwrap()
            .is_empty()
    );
}

#[test]
fn move_to_missing_target_returns_error() {
    common::init_com();
    let sources = [common::missing_path("source.txt")];
    assert!(move_items_via_shell(&sources, &common::missing_path("target")).is_err());
}
#[test]
fn remap_favorite_items_updates_renamed_folder_and_children() {
    use super::{FavoriteItem, remap_favorite_items};
    use std::path::Path;
    let mut favorites = vec![
        FavoriteItem {
            path: PathBuf::from(r"C:\Users\user\Desktop\GAME"),
            label: "GAME".to_string(),
        },
        FavoriteItem {
            path: PathBuf::from(r"C:\Users\user\Desktop\GAME\Mods"),
            label: "Mods".to_string(),
        },
        FavoriteItem {
            path: PathBuf::from(r"C:\Users\user\Desktop\Other"),
            label: "Other".to_string(),
        },
    ];
    assert!(remap_favorite_items(
        &mut favorites,
        Path::new(r"C:\Users\user\Desktop\GAME"),
        Path::new(r"C:\Users\user\Desktop\GAMEs"),
    ));
    assert_eq!(
        favorites[0].path,
        PathBuf::from(r"C:\Users\user\Desktop\GAMEs")
    );
    assert_eq!(favorites[0].label, "GAMEs");
    assert_eq!(
        favorites[1].path,
        PathBuf::from(r"C:\Users\user\Desktop\GAMEs\Mods")
    );
    assert_eq!(favorites[1].label, "Mods");
    assert_eq!(
        favorites[2].path,
        PathBuf::from(r"C:\Users\user\Desktop\Other")
    );
}
