use super::*;

#[test]
fn theme_save_waits_for_pointer_release() {
    let mut pending = false;
    assert!(!take_theme_save(&mut pending, false));
    pending = true;
    assert!(!take_theme_save(&mut pending, true));
    assert!(pending);
    assert!(take_theme_save(&mut pending, false));
    assert!(!pending);
    assert!(!take_theme_save(&mut pending, false));
}

#[test]
fn font_reloads_only_when_the_family_changes() {
    let mut applied = None;
    assert!(font_needs_reload(&mut applied, "Segoe UI"));
    assert!(!font_needs_reload(&mut applied, "Segoe UI"));
    assert!(font_needs_reload(&mut applied, "Arial"));
    assert!(!font_needs_reload(&mut applied, "Arial"));
}

fn init_com() {
    // Shell calls need COM on the test thread; the app does this in main.rs.
    crate::platform::windows::runtime::initialize_com();
}

fn missing_path(name: &str) -> PathBuf {
    std::env::temp_dir().join(format!("eden-test-missing-{}-{name}", std::process::id()))
}

#[test]
fn tab_index_for_id_finds_known_and_ignores_stale_ids() {
    let ids = [3u64, 7, 9];
    assert_eq!(tab_index_for_id(ids.into_iter(), 7), Some(1));
    assert_eq!(tab_index_for_id(ids.into_iter(), 8), None);
    assert_eq!(tab_index_for_id(std::iter::empty(), 1), None);
}

#[test]
fn rename_missing_source_returns_error_instead_of_panicking() {
    init_com();
    let source = missing_path("rename.txt");
    assert!(rename_item_via_shell(&source, "renamed.txt").is_err());
}
#[test]
fn move_skips_vanished_source_without_error() {
    init_com();
    let sources = [missing_path("move.txt")];
    assert!(move_items_via_shell(&sources, &std::env::temp_dir()).is_ok());
}

#[test]
fn move_to_missing_target_returns_error_instead_of_panicking() {
    init_com();
    let sources = [missing_path("source.txt")];
    assert!(move_items_via_shell(&sources, &missing_path("target")).is_err());
}
