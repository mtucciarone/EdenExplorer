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
    assert!(run_keys(&[], true, &[0, 1, 2, 3], &f, &mut st).is_none());
}

#[test]
fn shift_arrow_down_extends_range() {
    let f = files(4);
    let mut st = selected(&["f1"]);
    st.selection_anchor = Some(1);
    st.selection_focus = Some(1);
    match run_keys(&[egui::Key::ArrowDown], true, &[0, 1, 2, 3], &f, &mut st) {
        Some(ItemViewerAction::RangeSelect(paths)) => {
            assert_eq!(paths, vec![PathBuf::from("f1"), PathBuf::from("f2")])
        }
        _ => panic!("expected RangeSelect"),
    }
    assert_eq!(st.selection_focus, Some(2));
}

#[test]
fn plain_arrow_down_replaces_selection() {
    let f = files(3);
    let mut st = selected(&["f0"]);
    assert!(
        matches!(run_keys(&[egui::Key::ArrowDown], false, &[0, 1, 2], &f, &mut st), Some(ItemViewerAction::ReplaceSelection(ref p)) if p == &PathBuf::from("f1"))
    );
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
        Some(ItemViewerAction::OpenWithDefault(paths)) => assert_eq!(
            paths,
            vec![PathBuf::from("C:/a.txt"), PathBuf::from("C:/b.txt")]
        ),
        _ => panic!("expected OpenWithDefault"),
    }
}

#[test]
fn enter_with_only_dirs_opens_first_in_view_order() {
    let files = vec![item("C:/d1", true), item("C:/d2", true)];
    let sel: HashSet<PathBuf> = files.iter().map(|f| f.path.clone()).collect();
    for _ in 0..5 {
        match enter_action(&files, &sel) {
            Some(ItemViewerAction::Open(path)) => assert_eq!(path, PathBuf::from("C:/d1")),
            _ => panic!("expected Open"),
        }
    }
    assert!(enter_action(&files, &HashSet::new()).is_none());
}
#[test]
fn visible_file_name_respects_setting_and_edge_cases() {
    use super::visible_file_name;
    use crate::core::fs::FileItem;
    use std::path::PathBuf;
    let make_item = |name: &str, is_dir: bool| FileItem {
        name: name.to_string(),
        path: PathBuf::from(name),
        is_dir,
        is_hidden: false,
        recycle_bin_pidl: None,
        file_size: None,
        modified_time: None,
        created_time: None,
        deleted_time: None,
        modified_time_raw: None,
        created_time_raw: None,
        deleted_time_raw: None,
        original_directory: None,
        total_space: None,
        free_space: None,
    };
    let game = make_item("game.lnk", false);
    let archive = make_item("archive.tar.gz", false);
    let dotfile = make_item(".gitignore", false);
    let trailing = make_item("file.", false);
    let folder = make_item("v1.8.0", true);
    assert_eq!(visible_file_name(&game, true), "game.lnk");
    assert_eq!(visible_file_name(&game, false), "game");
    assert_eq!(visible_file_name(&archive, false), "archive.tar");
    assert_eq!(visible_file_name(&dotfile, false), ".gitignore");
    assert_eq!(visible_file_name(&trailing, false), "file.");
    assert_eq!(visible_file_name(&folder, false), "v1.8.0");
}
