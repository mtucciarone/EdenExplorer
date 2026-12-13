use super::*;
use crate::core::fs::MY_RECYCLE_BIN_PATH;

#[test]
fn window_labels_follow_the_current_location() {
    let i18n = I18n::new("en-US");
    let mut nav = Navigation::new(PathBuf::from(MY_PC_PATH));
    assert_eq!(tab_title_for(&nav, &i18n), i18n.tr("thispc"));
    nav.current = PathBuf::from(r"C:\Users\Example\Résumé");
    assert_eq!(tab_title_for(&nav, &i18n), "Résumé");
    nav.current = PathBuf::from(r"D:\");
    assert_eq!(tab_title_for(&nav, &i18n), r"D:\");
    nav.current = PathBuf::from(MY_RECYCLE_BIN_PATH);
    assert_eq!(tab_title_for(&nav, &i18n), i18n.tr("recycle_bin"));
}
