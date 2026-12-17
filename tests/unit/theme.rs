use super::*;

// WCAG 2.x relative luminance of an opaque sRGB color.
fn relative_luminance(c: Color32) -> f64 {
    let linear = |v: u8| {
        let s = v as f64 / 255.0;
        if s <= 0.03928 {
            s / 12.92
        } else {
            ((s + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * linear(c.r()) + 0.7152 * linear(c.g()) + 0.0722 * linear(c.b())
}

// WCAG contrast ratio between two opaque colors, in the range 1.0..=21.0.
fn contrast_ratio(a: Color32, b: Color32) -> f64 {
    let (la, lb) = (relative_luminance(a), relative_luminance(b));
    let (hi, lo) = if la > lb { (la, lb) } else { (lb, la) };
    (hi + 0.05) / (lo + 0.05)
}

fn assert_contrast(label: &str, fg: Color32, bg: Color32) {
    let ratio = contrast_ratio(fg, bg);
    assert!(
        ratio >= 4.5,
        "{label}: {fg:?} on {bg:?} is {ratio:.2}:1, need at least 4.5:1"
    );
}

#[test]
fn test_contrast_ratio_known_values() {
    let black = Color32::BLACK;
    let white = Color32::WHITE;
    assert!((contrast_ratio(black, white) - 21.0).abs() < 0.01);
    assert!((contrast_ratio(white, white) - 1.0).abs() < 1e-9);
    // Mid gray (119) on white is a well-known 4.48:1 pair.
    let gray = Color32::from_gray(119);
    assert!((contrast_ratio(gray, white) - 4.48).abs() < 0.02);
}

#[test]
fn test_default_dark_palette_text_contrast() {
    let p = &*DEFAULT_PALETTE_DARK;
    let popup = egui::Visuals::dark().window_fill;
    assert_contrast("dark body text", p.text_normal, p.application_bg_color);
    assert_contrast("dark body text on row", p.text_normal, p.row_bg);
    assert_contrast(
        "dark rename field text",
        p.item_viewer_row_text_selected,
        p.row_selected_bg,
    );
    assert_contrast(
        "dark header text",
        p.text_header_section,
        p.application_bg_color,
    );
    assert_contrast("dark customized hotkey", p.text_header_section, popup);
    assert_contrast(
        "dark active tab text",
        active_tab_text_color(p, true),
        p.primary_active,
    );
}

#[test]
fn test_default_light_palette_text_contrast() {
    let p = &*DEFAULT_PALETTE_LIGHT;
    let popup = egui::Visuals::light().window_fill;
    assert_contrast("light body text", p.text_normal, p.application_bg_color);
    assert_contrast("light body text on row", p.text_normal, p.row_bg);
    assert_contrast(
        "light rename field text",
        p.item_viewer_row_text_selected,
        p.row_selected_bg,
    );
    assert_contrast(
        "light header text",
        p.text_header_section,
        p.application_bg_color,
    );
    assert_contrast("light customized hotkey", p.text_header_section, popup);
    assert_contrast(
        "light active tab text",
        active_tab_text_color(p, false),
        p.primary_active,
    );
}

#[test]
fn test_error_color_contrast_on_surfaces() {
    let dark = DEFAULT_PALETTE_DARK.application_bg_color;
    let light = DEFAULT_PALETTE_LIGHT.application_bg_color;
    assert_contrast(
        "dark error on popup",
        error_color(true),
        egui::Visuals::dark().window_fill,
    );
    assert_contrast("dark error on panel", error_color(true), dark);
    assert_contrast(
        "light error on popup",
        error_color(false),
        egui::Visuals::light().window_fill,
    );
    assert_contrast("light error on panel", error_color(false), light);
}

#[test]
fn test_active_tab_text_color_follows_mode() {
    let p = &*DEFAULT_PALETTE_LIGHT;
    assert_eq!(active_tab_text_color(p, true), p.tab_text_selected);
    assert_eq!(active_tab_text_color(p, false), p.text_header_section);
}

#[test]
fn test_default_active_tab_outline_is_enabled() {
    assert!(DEFAULT_PALETTE_DARK.active_tab_outline);
    assert!(DEFAULT_PALETTE_LIGHT.active_tab_outline);
}

#[test]
fn test_light_row_selected_bg_is_light() {
    // The rename field must not be dark gray in the light theme.
    let bg = DEFAULT_PALETTE_LIGHT.row_selected_bg;
    assert!(relative_luminance(bg) > 0.5);
}

#[test]
fn explorer_colors_preserve_typography_and_keep_text_readable_in_both_modes() {
    for mode in [ThemeMode::Dark, ThemeMode::Light] {
        let mut palette = get_default_palette(mode);
        palette.text_size = 17.0;
        palette.font_name = "Test Font".to_owned();
        let previous_background = palette.application_bg_color;

        apply_explorer_colors(&mut palette, mode);

        assert_ne!(palette.application_bg_color, previous_background);
        assert_eq!(palette.text_size, 17.0);
        assert_eq!(palette.font_name, "Test Font");
        assert_contrast("body", palette.text_normal, palette.application_bg_color);
        assert_contrast("row", palette.text_normal, palette.row_bg);
        assert_contrast(
            "selection",
            palette.item_viewer_row_text_selected,
            palette.row_selected_bg,
        );
        assert_contrast(
            "active tab",
            active_tab_text_color(&palette, mode == ThemeMode::Dark),
            palette.primary_active,
        );
    }
}
