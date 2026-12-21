use crate::platform::windows::fonts::{apply_custom_font_definitions, load_font_data};
use eframe::egui::{Color32, CornerRadius};
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use std::sync::{LazyLock, RwLock};

pub const THEME_VERSION: u32 = 11;

fn default_itemviewer_row_height() -> f32 {
    16.0
}

fn default_sidebar_icon_size() -> f32 {
    18.0
}

fn default_tab_icon_size() -> f32 {
    16.0
}

fn default_text_size() -> f32 {
    11.0
}

fn default_font_name() -> String {
    "Segoe UI".to_string()
}

fn default_active_tab_outline() -> bool {
    false
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq)]
pub enum ThemeMode {
    Light,
    Dark,
}

#[derive(Clone)]
pub struct ColorPreset {
    pub name: String,
    pub dark_palette: ThemePalette,
    pub light_palette: ThemePalette,
}

impl Default for ThemeMode {
    fn default() -> Self {
        ThemeMode::Dark
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ThemePalette {
    // 🔤 Typography
    #[serde(default = "default_text_size")]
    pub text_size: f32,
    pub tooltip_text_size: f32,
    #[serde(default = "default_sidebar_icon_size")]
    pub sidebar_icon_size: f32,
    #[serde(default = "default_tab_icon_size")]
    pub tab_icon_size: f32,
    #[serde(default = "default_font_name")]
    pub font_name: String,

    // 🎯 Brand / primary colors
    pub primary: Color32,
    pub primary_hover: Color32,
    pub primary_active: Color32,
    pub text_normal: Color32,
    pub text_header_section: Color32,

    // 🧱 Application surfaces
    pub application_bg_color: Color32,
    pub modal_background_effect_color: Color32,

    // 🎯 Icons & text
    pub icon_color: Color32,
    pub icon_windows: Color32,
    pub icon_colored_hover: Color32,
    pub item_viewer_row_text_selected: Color32,
    pub tooltip_text_color: Color32,
    pub tab_text_selected: Color32,

    // 🎯 Rows / list items
    pub row_selected_bg: Color32,
    pub row_bg: Color32,
    #[serde(default = "default_itemviewer_row_height")]
    pub row_height: f32,
    pub sidebar_item_spacing_y: f32,

    // 🎯 Handles / borders
    pub resize_handle: Color32,
    pub borders_default: Color32,
    pub borders_active: Color32,

    // 🎯 Tab button colors
    pub tab_close_hover: Color32,
    pub tab_close_active: Color32,
    pub tab_close_normal: Color32,
    pub tab_add_hover: Color32,
    pub pinned_tab_color: Color32,
    #[serde(default = "default_active_tab_outline")]
    pub active_tab_outline: bool,

    // 🎯 Drive usage colors
    pub drive_usage_critical: Color32,
    pub drive_usage_warning: Color32,
    pub drive_usage_normal: Color32,
    pub drive_usage_background: Color32,
    pub drive_usage_text: Color32,

    // ☑️ Checkbox
    pub checkbox_bg_default: Color32,
    pub checkbox_checkmark_color: Color32,
    pub checkbox_bg_hover: Color32,
    pub checkbox_bg_active: Color32,

    // 🔘 Buttons
    pub button_background: Color32,
    pub button_stroke: Color32,
    pub button_favorite_fill: Color32,
    pub button_seperator_handle_fill: Color32,

    // 🎯 Corner radius values
    pub small_radius: u8,
    pub medium_radius: u8,
    pub large_radius: u8,
    pub tab_active_radius: CornerRadius,
    pub tab_inactive_radius: CornerRadius,
    pub tab_button_radius: CornerRadius,
}

fn base_color() -> Color32 {
    Color32::from_rgb(110, 85, 160)
}

pub fn error_color(dark_mode: bool) -> Color32 {
    if dark_mode {
        Color32::from_rgb(240, 96, 96)
    } else {
        Color32::from_rgb(190, 40, 40)
    }
}

pub fn active_tab_text_color(palette: &ThemePalette, dark_mode: bool) -> Color32 {
    if dark_mode {
        palette.tab_text_selected
    } else {
        palette.text_header_section
    }
}

pub fn active_tab_text_outline_color(palette: &ThemePalette, dark_mode: bool) -> Color32 {
    let label = active_tab_text_color(palette, dark_mode);
    let background = palette.primary_active;
    let luminance = |color: Color32| {
        let linear = |channel: u8| {
            let value = channel as f32 / 255.0;
            if value <= 0.03928 {
                value / 12.92
            } else {
                ((value + 0.055) / 1.055).powf(2.4)
            }
        };
        0.2126 * linear(color.r()) + 0.7152 * linear(color.g()) + 0.0722 * linear(color.b())
    };
    let background_luminance = luminance(background);
    let preferred = if background_luminance > 0.5 {
        Color32::BLACK
    } else {
        Color32::WHITE
    };
    if preferred != label {
        preferred
    } else if preferred == Color32::BLACK {
        Color32::WHITE
    } else {
        Color32::BLACK
    }
}
// 🌙 Dark theme palette (defaults)
pub static DEFAULT_PALETTE_DARK: LazyLock<ThemePalette> = LazyLock::new(|| {
    let base = base_color();
    ThemePalette {
        // 🔤 Typography
        text_size: 12.0,
        tooltip_text_size: 13.0,
        sidebar_icon_size: default_sidebar_icon_size(),
        tab_icon_size: default_tab_icon_size(),
        font_name: default_font_name(),

        // 🎯 Brand / primary colors
        primary: base,
        primary_hover: Color32::from_rgba_unmultiplied(95, 75, 135, 128),
        primary_active: Color32::from_rgb(70, 55, 110),
        text_normal: Color32::from_rgb(160, 170, 180),
        text_header_section: Color32::WHITE,

        // 🧱 Application surfaces
        application_bg_color: Color32::from_rgb(20, 22, 26),
        modal_background_effect_color: Color32::from_black_alpha(180),

        // 🎯 Icons & text
        icon_color: Color32::WHITE,
        icon_windows: Color32::WHITE,
        icon_colored_hover: Color32::WHITE,
        item_viewer_row_text_selected: Color32::WHITE,
        tooltip_text_color: Color32::from_rgb(160, 170, 180),
        tab_text_selected: Color32::WHITE,

        // 🎯 Rows / list items
        row_selected_bg: Color32::from_rgb(70, 78, 86),
        row_bg: Color32::from_rgb(40, 45, 50),
        row_height: default_itemviewer_row_height(),
        sidebar_item_spacing_y: 0.5,

        // 🎯 Handles / borders
        resize_handle: Color32::from_rgb(160, 170, 180),
        borders_default: Color32::from_rgba_unmultiplied(95, 75, 135, 60),
        borders_active: base,

        // 🎯 Tab button colors
        tab_close_hover: Color32::from_rgb(200, 52, 52),
        tab_close_active: Color32::WHITE,
        tab_close_normal: Color32::from_rgb(160, 170, 180),
        tab_add_hover: Color32::from_rgb(54, 168, 82),
        pinned_tab_color: Color32::from_rgb(242, 201, 76),
        active_tab_outline: true,

        // 🎯 Drive usage colors
        drive_usage_critical: Color32::from_rgb(220, 60, 60),
        drive_usage_warning: Color32::from_rgb(245, 170, 60),
        drive_usage_normal: Color32::from_rgb(60, 190, 110),
        drive_usage_background: Color32::from_rgba_unmultiplied(160, 170, 180, 20),
        drive_usage_text: Color32::WHITE,

        // ☑️ Checkbox
        checkbox_bg_default: Color32::from_rgba_unmultiplied(160, 170, 180, 20),
        checkbox_checkmark_color: Color32::WHITE,
        checkbox_bg_hover: base,
        checkbox_bg_active: base,

        // 🔘 Buttons
        button_background: Color32::from_rgba_unmultiplied(160, 170, 180, 20),
        button_stroke: Color32::from_rgba_unmultiplied(160, 170, 180, 60),
        button_favorite_fill: Color32::from_rgb(242, 201, 76),
        button_seperator_handle_fill: Color32::from_gray(120),

        // 🎯 Corner radius values
        small_radius: 2,
        medium_radius: 4,
        large_radius: 6,
        tab_active_radius: CornerRadius {
            nw: 8,
            ne: 8,
            sw: 0,
            se: 0,
        },
        tab_inactive_radius: CornerRadius {
            nw: 6,
            ne: 6,
            sw: 0,
            se: 0,
        },
        tab_button_radius: CornerRadius::same(4),
    }
});

// ☀️ Light theme palette (defaults)
pub static DEFAULT_PALETTE_LIGHT: LazyLock<ThemePalette> = LazyLock::new(|| {
    let base = base_color();
    ThemePalette {
        // 🔤 Typography
        text_size: 12.0,
        tooltip_text_size: 13.0,
        sidebar_icon_size: default_sidebar_icon_size(),
        tab_icon_size: default_tab_icon_size(),
        font_name: default_font_name(),

        // 🎯 Brand / primary colors
        primary: base,
        primary_hover: Color32::from_rgba_unmultiplied(110, 85, 160, 90),
        primary_active: Color32::from_rgb(140, 120, 200),
        text_normal: Color32::from_rgb(70, 78, 86),
        text_header_section: Color32::BLACK,

        // 🧱 Application surfaces
        application_bg_color: Color32::from_rgb(245, 245, 245),
        modal_background_effect_color: Color32::from_black_alpha(180),

        // 🎯 Icons & text
        icon_color: Color32::from_rgb(40, 40, 40),
        icon_windows: Color32::WHITE,
        icon_colored_hover: Color32::WHITE,
        item_viewer_row_text_selected: Color32::BLACK,
        tooltip_text_color: Color32::from_rgb(40, 40, 40),
        tab_text_selected: Color32::WHITE,

        // 🎯 Rows / list items
        // Light tint matching the selected-row fill (primary at 40/255 over row_bg),
        // so the black rename text stays readable inside a selected row.
        row_selected_bg: Color32::from_rgb(220, 220, 236),
        row_bg: Color32::from_rgb(240, 245, 250),
        row_height: default_itemviewer_row_height(),
        sidebar_item_spacing_y: 0.5,

        // 🎯 Handles / borders
        resize_handle: Color32::from_rgb(160, 170, 180),
        borders_default: Color32::from_rgba_unmultiplied(110, 85, 160, 40),
        borders_active: base,

        // 🎯 Tab button colors
        tab_close_hover: Color32::from_rgb(200, 52, 52),
        tab_close_active: Color32::WHITE,
        tab_close_normal: Color32::from_rgb(40, 40, 40),
        tab_add_hover: Color32::from_rgb(54, 168, 82),
        pinned_tab_color: Color32::from_rgb(242, 201, 76),
        active_tab_outline: true,

        // 🎯 Drive usage colors
        drive_usage_critical: Color32::from_rgb(200, 52, 52),
        drive_usage_warning: Color32::from_rgb(235, 155, 60),
        drive_usage_normal: Color32::from_rgb(54, 168, 82),
        drive_usage_background: Color32::from_rgba_unmultiplied(200, 210, 220, 120),
        drive_usage_text: Color32::from_rgb(70, 78, 86),

        // ☑️ Checkbox
        checkbox_bg_default: Color32::from_rgba_unmultiplied(160, 170, 180, 95),
        checkbox_checkmark_color: Color32::WHITE,
        checkbox_bg_hover: base,
        checkbox_bg_active: base,

        // 🔘 Buttons
        button_background: Color32::from_rgba_unmultiplied(160, 170, 180, 95),
        button_stroke: Color32::from_rgba_unmultiplied(160, 170, 180, 60),
        button_favorite_fill: Color32::from_rgb(242, 201, 76),
        button_seperator_handle_fill: Color32::from_gray(180),

        // 🎯 Corner radius values
        small_radius: 2,
        medium_radius: 4,
        large_radius: 6,
        tab_active_radius: CornerRadius {
            nw: 8,
            ne: 8,
            sw: 0,
            se: 0,
        },
        tab_inactive_radius: CornerRadius {
            nw: 6,
            ne: 6,
            sw: 0,
            se: 0,
        },
        tab_button_radius: CornerRadius::same(4),
    }
});

// 🎯 Runtime-editable palettes
static PALETTE_DARK: LazyLock<RwLock<ThemePalette>> =
    LazyLock::new(|| RwLock::new(DEFAULT_PALETTE_DARK.clone()));
static PALETTE_LIGHT: LazyLock<RwLock<ThemePalette>> =
    LazyLock::new(|| RwLock::new(DEFAULT_PALETTE_LIGHT.clone()));

// Usage:
pub fn get_palette(mode: ThemeMode) -> ThemePalette {
    match mode {
        ThemeMode::Dark => PALETTE_DARK
            .read()
            .map(|p| p.clone())
            .unwrap_or_else(|_| DEFAULT_PALETTE_DARK.clone()),
        ThemeMode::Light => PALETTE_LIGHT
            .read()
            .map(|p| p.clone())
            .unwrap_or_else(|_| DEFAULT_PALETTE_LIGHT.clone()),
    }
}

pub fn get_default_palette(mode: ThemeMode) -> ThemePalette {
    match mode {
        ThemeMode::Dark => DEFAULT_PALETTE_DARK.clone(),
        ThemeMode::Light => DEFAULT_PALETTE_LIGHT.clone(),
    }
}

pub fn apply_explorer_colors(palette: &mut ThemePalette, mode: ThemeMode) {
    let dark = mode == ThemeMode::Dark;
    palette.primary = Color32::from_rgb(0, 104, 154);
    regenerate_base_derived_colors(palette, dark);
    palette.drive_usage_normal = palette.primary;

    if dark {
        palette.application_bg_color = Color32::from_rgb(30, 33, 36);
        palette.row_bg = Color32::from_rgb(37, 41, 45);
        palette.row_selected_bg = Color32::from_rgb(39, 65, 81);
        palette.primary_active = Color32::from_rgb(34, 69, 88);
        palette.text_normal = Color32::from_gray(226);
        palette.text_header_section = Color32::from_gray(246);
        palette.item_viewer_row_text_selected = Color32::WHITE;
        palette.tab_text_selected = Color32::WHITE;
        palette.borders_default = Color32::from_gray(64);
    } else {
        palette.application_bg_color = Color32::from_rgb(249, 250, 252);
        palette.row_bg = Color32::from_rgb(240, 244, 248);
        palette.row_selected_bg = Color32::from_rgb(216, 234, 246);
        palette.primary_active = Color32::from_rgb(207, 230, 245);
        palette.text_normal = Color32::from_rgb(36, 44, 52);
        palette.text_header_section = Color32::from_rgb(25, 34, 42);
        palette.item_viewer_row_text_selected = palette.text_header_section;
        palette.borders_default = Color32::from_rgb(208, 217, 225);
    }
}

pub fn set_palette(mode: ThemeMode, palette: ThemePalette) {
    let target = match mode {
        ThemeMode::Dark => &PALETTE_DARK,
        ThemeMode::Light => &PALETTE_LIGHT,
    };

    if let Ok(mut guard) = target.write() {
        *guard = palette;
    }
}

pub fn apply_theme(ctx: &egui::Context, mode: ThemeMode) {
    let theme = match mode {
        ThemeMode::Dark => egui::Theme::Dark,
        ThemeMode::Light => egui::Theme::Light,
    };

    let mut style = (*ctx.style_of(theme)).clone();
    let palette = get_palette(mode);

    style.visuals = match mode {
        ThemeMode::Dark => egui::Visuals::dark(),
        ThemeMode::Light => egui::Visuals::light(),
    };

    // 📐 Layout / spacing
    style.spacing.item_spacing = egui::vec2(10.0, 8.0);
    style.spacing.button_padding = egui::vec2(10.0, 6.0);
    style.spacing.window_margin = egui::Margin::same(10);

    // 🔤 Typography
    style.text_styles.insert(
        egui::TextStyle::Heading,
        egui::FontId::proportional(palette.text_size + 4.0),
    );
    style.text_styles.insert(
        egui::TextStyle::Body,
        egui::FontId::proportional(palette.text_size),
    );

    // 🔲 Shape
    style.visuals.window_corner_radius = CornerRadius::same(palette.large_radius.saturating_add(4));
    style.visuals.widgets.inactive.corner_radius = CornerRadius::same(palette.medium_radius);
    style.visuals.widgets.hovered.corner_radius = CornerRadius::same(palette.medium_radius);
    style.visuals.widgets.active.corner_radius = CornerRadius::same(palette.medium_radius);

    match mode {
        ThemeMode::Dark => {
            style.visuals.panel_fill = palette.application_bg_color;
            style.visuals.faint_bg_color = Color32::from_rgb(26, 30, 36);

            style.visuals.widgets.inactive.bg_fill = Color32::from_rgb(30, 34, 40);

            // 🎯 PRIMARY SYSTEM
            style.visuals.widgets.hovered.bg_fill = palette.primary_hover;
            style.visuals.widgets.hovered.weak_bg_fill = palette.primary_hover;
            style.visuals.widgets.hovered.bg_stroke.color = palette.primary_hover;

            style.visuals.widgets.active.bg_fill = palette.primary_active;

            style.visuals.selection.bg_fill = palette.primary_hover;
            style.visuals.selection.stroke.color = palette.primary_active;

            // 🔤 Text
            style.visuals.widgets.inactive.fg_stroke.color = Color32::from_rgb(220, 226, 232);
            style.visuals.widgets.hovered.fg_stroke.color = Color32::from_rgb(245, 240, 255);
            style.visuals.widgets.active.fg_stroke.color = Color32::from_rgb(255, 250, 255);

            style.visuals.widgets.noninteractive.fg_stroke.color = Color32::from_rgb(160, 170, 180);
        }

        ThemeMode::Light => {
            style.visuals.panel_fill = palette.application_bg_color;
            style.visuals.faint_bg_color = Color32::from_rgb(244, 246, 249);

            style.visuals.widgets.inactive.bg_fill = Color32::from_rgb(247, 248, 250);

            // 🎯 SAME SYSTEM (just lighter)
            style.visuals.widgets.hovered.bg_fill = palette.primary_hover;
            style.visuals.widgets.hovered.weak_bg_fill = palette.primary_hover;
            style.visuals.widgets.hovered.bg_stroke.color = palette.primary_hover;

            style.visuals.widgets.active.bg_fill = palette.primary_active;

            style.visuals.selection.bg_fill = palette.borders_default;
            style.visuals.selection.stroke.color = palette.primary;

            // 🔤 Text
            style.visuals.widgets.inactive.fg_stroke.color = Color32::from_rgb(35, 41, 47);
            style.visuals.widgets.hovered.fg_stroke.color = Color32::from_rgb(25, 29, 33);
            style.visuals.widgets.active.fg_stroke.color = Color32::from_rgb(15, 18, 22);

            style.visuals.widgets.noninteractive.fg_stroke.color = Color32::from_rgb(70, 78, 86);
        }
    }

    ctx.set_style_of(theme, style);
    ctx.set_theme(theme);
}

pub fn apply_checkbox_colors(ui: &mut egui::Ui, palette: &ThemePalette, checked: bool) {
    let visuals = &mut ui.visuals_mut().widgets;

    // Determine the background color depending on checked state
    let bg_fill = if checked {
        palette.checkbox_bg_active // "base" color when checked
    } else {
        palette.checkbox_bg_default
    };

    // Background fill
    visuals.inactive.bg_fill = bg_fill;
    visuals.hovered.bg_fill = if checked {
        palette.checkbox_bg_active
    } else {
        palette.checkbox_bg_hover
    };
    visuals.active.bg_fill = palette.checkbox_bg_active;

    // Border / stroke
    visuals.inactive.bg_stroke.color = bg_fill;
    visuals.hovered.bg_stroke.color = if checked {
        palette.checkbox_bg_active
    } else {
        palette.checkbox_bg_hover
    };
    visuals.active.bg_stroke.color = palette.checkbox_bg_active;

    // Checkmark color
    visuals.inactive.fg_stroke.color = palette.checkbox_checkmark_color;
    visuals.hovered.fg_stroke.color = palette.checkbox_checkmark_color;
    visuals.active.fg_stroke.color = palette.checkbox_checkmark_color;
}

pub fn regenerate_base_derived_colors(palette: &mut ThemePalette, is_dark: bool) {
    let base = palette.primary;

    if is_dark {
        palette.primary_hover = Color32::from_rgba_unmultiplied(base.r(), base.g(), base.b(), 128);
        palette.primary_active = Color32::from_rgb(
            ((base.r() as u16 * 7) / 10) as u8, // 70% of red
            ((base.g() as u16 * 7) / 10) as u8, // 70% of green
            ((base.b() as u16 * 7) / 10) as u8, // 70% of blue
        );
        palette.borders_default = Color32::from_rgba_unmultiplied(base.r(), base.g(), base.b(), 60);
    } else {
        palette.primary_hover = Color32::from_rgba_unmultiplied(base.r(), base.g(), base.b(), 90);
        palette.primary_active = Color32::from_rgb(
            ((base.r() as u16 * 14) / 10).min(255) as u8, // 140% of red
            ((base.g() as u16 * 14) / 10).min(255) as u8, // 140% of green
            ((base.b() as u16 * 14) / 10).min(255) as u8, // 140% of blue
        );
        palette.borders_default = Color32::from_rgba_unmultiplied(base.r(), base.g(), base.b(), 40);
    }

    palette.borders_active = base;
    palette.checkbox_bg_hover = base;
    palette.checkbox_bg_active = base;
}

pub fn apply_font_to_context(ctx: &egui::Context, palette: &ThemePalette) {
    let mut fonts = egui::FontDefinitions::default();

    // Load proportional font
    if let Some(font_data) = load_font_data(&palette.font_name) {
        fonts.font_data.insert(
            "custom_proportional".to_string(),
            Arc::new(egui::FontData::from_owned(font_data)),
        );

        fonts
            .families
            .entry(egui::FontFamily::Proportional)
            .or_default()
            .insert(0, "custom_proportional".to_string());
    }

    apply_custom_font_definitions(&mut fonts);

    ctx.set_fonts(fonts);
    ctx.request_repaint();
}

pub fn apply_color_preset(palette: &mut ThemePalette, preset_name: &str, mode: ThemeMode) -> bool {
    let presets = get_color_presets();

    let Some(preset) = presets.iter().find(|p| p.name == preset_name) else {
        return false;
    };

    let source = match mode {
        ThemeMode::Dark => &preset.dark_palette,
        ThemeMode::Light => &preset.light_palette,
    };

    // Preserve typography and layout settings.
    let text_size = palette.text_size;
    let tooltip_text_size = palette.tooltip_text_size;
    let sidebar_icon_size = palette.sidebar_icon_size;
    let tab_icon_size = palette.tab_icon_size;
    let font_name = palette.font_name.clone();
    let row_height = palette.row_height;
    let sidebar_item_spacing_y = palette.sidebar_item_spacing_y;

    let small_radius = palette.small_radius;
    let medium_radius = palette.medium_radius;
    let large_radius = palette.large_radius;
    let tab_active_radius = palette.tab_active_radius;
    let tab_inactive_radius = palette.tab_inactive_radius;
    let tab_button_radius = palette.tab_button_radius;

    *palette = source.clone();

    palette.text_size = text_size;
    palette.tooltip_text_size = tooltip_text_size;
    palette.sidebar_icon_size = sidebar_icon_size;
    palette.tab_icon_size = tab_icon_size;
    palette.font_name = font_name;
    palette.row_height = row_height;
    palette.sidebar_item_spacing_y = sidebar_item_spacing_y;

    palette.small_radius = small_radius;
    palette.medium_radius = medium_radius;
    palette.large_radius = large_radius;
    palette.tab_active_radius = tab_active_radius;
    palette.tab_inactive_radius = tab_inactive_radius;
    palette.tab_button_radius = tab_button_radius;

    true
}

fn build_preset(
    name: &str,
    primary: Color32,
    dark_bg: Color32,
    dark_row: Color32,
    dark_selected: Color32,
    light_bg: Color32,
    light_row: Color32,
    light_selected: Color32,
) -> ColorPreset {
    let mut dark = get_default_palette(ThemeMode::Dark);
    let mut light = get_default_palette(ThemeMode::Light);

    dark.primary = primary;
    dark.application_bg_color = dark_bg;
    dark.row_bg = dark_row;
    dark.row_selected_bg = dark_selected;
    dark.text_normal = Color32::from_rgb(205, 210, 220);
    dark.text_header_section = Color32::WHITE;
    dark.item_viewer_row_text_selected = Color32::WHITE;
    dark.tab_text_selected = Color32::WHITE;
    dark.icon_color = Color32::from_rgb(190, 195, 210);

    regenerate_base_derived_colors(&mut dark, true);
    dark.drive_usage_normal = primary;

    light.primary = primary;
    light.application_bg_color = light_bg;
    light.row_bg = light_row;
    light.row_selected_bg = light_selected;
    light.text_normal = Color32::from_rgb(55, 60, 70);
    light.text_header_section = Color32::from_rgb(30, 35, 45);
    light.item_viewer_row_text_selected = light.text_header_section;
    light.tab_text_selected = Color32::WHITE;
    light.icon_color = Color32::from_rgb(65, 70, 85);

    regenerate_base_derived_colors(&mut light, false);
    light.drive_usage_normal = primary;

    ColorPreset {
        name: name.to_string(),
        dark_palette: dark,
        light_palette: light,
    }
}

pub fn get_color_presets() -> Vec<ColorPreset> {
    vec![
        build_preset(
            "Eden",
            Color32::from_rgb(110, 85, 160),
            Color32::from_rgb(20, 22, 26),
            Color32::from_rgb(40, 45, 50),
            Color32::from_rgb(70, 78, 86),
            Color32::from_rgb(245, 245, 245),
            Color32::from_rgb(240, 245, 250),
            Color32::from_rgb(220, 220, 236),
        ),
        build_preset(
            "Nord",
            Color32::from_rgb(136, 192, 208),
            Color32::from_rgb(46, 52, 64),
            Color32::from_rgb(59, 66, 82),
            Color32::from_rgb(76, 86, 106),
            Color32::from_rgb(236, 239, 244),
            Color32::from_rgb(229, 233, 240),
            Color32::from_rgb(216, 222, 233),
        ),
        build_preset(
            "Dracula",
            Color32::from_rgb(189, 147, 249),
            Color32::from_rgb(40, 42, 54),
            Color32::from_rgb(52, 55, 70),
            Color32::from_rgb(68, 71, 90),
            Color32::from_rgb(248, 247, 252),
            Color32::from_rgb(239, 235, 248),
            Color32::from_rgb(225, 215, 245),
        ),
        build_preset(
            "Tokyo Night",
            Color32::from_rgb(122, 162, 247),
            Color32::from_rgb(26, 27, 38),
            Color32::from_rgb(36, 40, 59),
            Color32::from_rgb(65, 72, 104),
            Color32::from_rgb(242, 244, 252),
            Color32::from_rgb(231, 235, 248),
            Color32::from_rgb(211, 222, 250),
        ),
        build_preset(
            "Catppuccin",
            Color32::from_rgb(203, 166, 247),
            Color32::from_rgb(30, 30, 46),
            Color32::from_rgb(49, 50, 68),
            Color32::from_rgb(69, 71, 90),
            Color32::from_rgb(239, 241, 248),
            Color32::from_rgb(230, 233, 242),
            Color32::from_rgb(218, 214, 240),
        ),
        build_preset(
            "Explorer",
            Color32::from_rgb(0, 104, 154),
            Color32::from_rgb(30, 33, 36),
            Color32::from_rgb(37, 41, 45),
            Color32::from_rgb(39, 65, 81),
            Color32::from_rgb(249, 250, 252),
            Color32::from_rgb(240, 244, 248),
            Color32::from_rgb(216, 234, 246),
        ),
    ]
}

#[cfg(test)]
#[path = "../../tests/unit/theme.rs"]
mod tests;
