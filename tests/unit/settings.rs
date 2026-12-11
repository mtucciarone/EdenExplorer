use super::{escape_closes_settings, hotkey_matches, truncate_path_tail};
use crate::gui::windows::structs::SettingsWindow;

#[test]
fn truncate_path_tail_keeps_short_strings() {
    assert_eq!(truncate_path_tail("C:/data", 40), "C:/data");
    let exact = "a".repeat(40);
    assert_eq!(truncate_path_tail(&exact, 40), exact);
}

#[test]
fn truncate_path_tail_keeps_last_chars_of_long_ascii() {
    let s = format!("C:/{}/end", "x".repeat(60));
    let out = truncate_path_tail(&s, 40);
    assert_eq!(out, format!("...{}", &s[s.len() - 40..]));
    assert!(out.ends_with("/end"));
}

#[test]
fn truncate_path_tail_does_not_split_multibyte_chars() {
    let s = format!("C:/{}", "日本語のフォルダ".repeat(6));
    let chars: Vec<char> = s.chars().collect();
    let tail: String = chars[chars.len() - 40..].iter().collect();
    assert_eq!(truncate_path_tail(&s, 40), format!("...{tail}"));
}

#[test]
fn escape_closes_settings_only_without_an_open_confirmation_or_recording() {
    assert!(escape_closes_settings(true, false, false));
    assert!(!escape_closes_settings(true, true, false));
    assert!(!escape_closes_settings(true, false, true));
    assert!(!escape_closes_settings(false, false, false));
    assert!(!escape_closes_settings(false, true, false));
}

#[test]
fn customized_hotkeys_round_trip_with_app_settings() {
    let mut settings = SettingsWindow::default().current_settings;
    settings.hotkey_values[2] = "Alt+T".to_string();

    let encoded = postcard::to_allocvec(&settings).expect("settings should serialize");
    let decoded: crate::gui::windows::structs::AppSettings =
        postcard::from_bytes(&encoded).expect("settings should deserialize");

    assert_eq!(decoded.hotkey_values[2], "Alt+T");
}

#[test]
fn customized_hotkey_matching_uses_the_saved_binding() {
    let modifiers = egui::Modifiers {
        alt: true,
        ..Default::default()
    };

    assert!(hotkey_matches("Alt+T", egui::Key::T, modifiers));
    assert!(!hotkey_matches(
        "Alt+T",
        egui::Key::T,
        egui::Modifiers::NONE
    ));
    assert!(!hotkey_matches("Alt+T", egui::Key::R, modifiers));
}
