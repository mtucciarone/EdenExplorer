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
    assert_eq!(default_locale_for_system("fr-FR"), "fr-FR");
    assert_eq!(default_locale_for_system("fr-CA"), "fr-FR");
    assert_eq!(default_locale_for_system("ja-JP"), "ja-JP");
    assert_eq!(default_locale_for_system("id-ID"), "id-ID");
    assert_eq!(default_locale_for_system("de-DE"), "en-US");
}
