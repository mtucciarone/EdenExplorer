use crate::core::i18n::I18n;
use crate::gui::theme::{
    ThemeMode, ThemePalette, apply_color_preset, get_color_presets, get_default_palette,
    regenerate_base_derived_colors,
};
use crate::gui::utils::rgba_color_edit_button;
use crate::gui::utils::widgets::{
    apply_eden_visual_overrides, draw_checkbox, draw_dropdown, eden_button, eden_text_label,
    eden_toggle_button,
};
use crate::gui::windows::enums::ThemeCustomizerAction;
use crate::gui::windows::structs::ThemeCustomizer;
use crate::platform::gui_platform_services;
use crate::platform::windows::fonts::get_font_list;
use eframe::egui;

fn selectable_mode(
    ui: &mut egui::Ui,
    palette: &ThemePalette,
    current: ThemeMode,
    target: ThemeMode,
    label: &str,
) -> bool {
    eden_toggle_button(ui, palette, current == target, label).clicked()
}

pub fn draw_theme_customizer(
    i18n: &I18n,
    ctx: &egui::Context,
    customizer: &mut ThemeCustomizer,
    palette: &ThemePalette,
) -> Option<ThemeCustomizerAction> {
    let mut action = None;
    let mut window_open = customizer.open;

    if !window_open {
        return None;
    }

    // 🌑 Dark background overlay (modal effect); clicking it dismisses the window
    let modal_bg_clicked = egui::Area::new(egui::Id::new("theme_modal_bg"))
        .order(egui::Order::Middle)
        .interactable(true)
        .show(ctx, |ui| {
            let rect = ctx.content_rect();
            ui.painter()
                .rect_filled(rect, 0.0, palette.modal_background_effect_color);
            ui.interact(
                rect,
                ui.id().with("theme_modal_bg_click"),
                egui::Sense::click(),
            )
            .clicked()
        })
        .inner;

    if modal_bg_clicked || ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
        customizer.open = false;
    }

    egui::Window::new(i18n.tr("theme_title"))
        .collapsible(false)
        .resizable(false)
        .fixed_size(
            gui_platform_services().clamp_dialog_size([600.0, 550.0], ctx.content_rect().size()),
        )
        .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
        .open(&mut window_open)
        .frame(
            egui::Frame::popup(&ctx.style_of(ctx.theme()))
                .corner_radius(egui::CornerRadius::same(palette.large_radius)),
        )
        .show(ctx, |ui| {
            ui.set_width(ui.available_width());
            // TOP SECTION: select which palette to edit
            ui.horizontal(|ui| {
                if selectable_mode(
                    ui,
                    palette,
                    customizer.selected_mode,
                    ThemeMode::Dark,
                    &i18n.tr("theme_dark"),
                ) {
                    customizer.selected_mode = ThemeMode::Dark;
                }

                if selectable_mode(
                    ui,
                    palette,
                    customizer.selected_mode,
                    ThemeMode::Light,
                    &i18n.tr("theme_light"),
                ) {
                    customizer.selected_mode = ThemeMode::Light;
                }
            });

            // Capture the mode AFTER the selection buttons have been processed.
            let selected_mode = customizer.selected_mode;

            let (editing_palette, preset_name) = match selected_mode {
                ThemeMode::Dark => (
                    &mut customizer.dark_palette,
                    &mut customizer.dark_preset_name,
                ),
                ThemeMode::Light => (
                    &mut customizer.light_palette,
                    &mut customizer.light_preset_name,
                ),
            };

            let mut changed = false;

            if eden_button(ui, palette, &i18n.tr("theme_explorer_colors"))
                .on_hover_text(i18n.tr("theme_explorer_colors_hint"))
                .clicked()
            {
                apply_explorer_colors(editing_palette, customizer.selected_mode);
                changed = true;
            }

            // SCROLLABLE CONTENT
            egui::ScrollArea::vertical()
                .auto_shrink([false, true])
                .show(ui, |ui| {
                    ui.group(|ui| {
                        apply_eden_visual_overrides(ui, palette);
                        eden_text_label(ui, palette, &i18n.tr("theme_typography"));

                        ui.add_space(6.0);
                        egui::Grid::new("typography_settings")
                            .num_columns(2)
                            .spacing([12.0, 6.0])
                            .show(ui, |ui| {
                                eden_text_label(ui, palette, &i18n.tr("theme_textsize"));
                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        apply_eden_visual_overrides(ui, palette);
                                        changed |= ui
                                            .add_sized(
                                                egui::vec2(90.0, 0.0),
                                                egui::DragValue::new(
                                                    &mut editing_palette.text_size,
                                                )
                                                .range(8.0..=24.0)
                                                .speed(0.2),
                                            )
                                            .changed();
                                    },
                                );
                                ui.end_row();

                                eden_text_label(ui, palette, &i18n.tr("theme_tooltip_textsize"));
                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        apply_eden_visual_overrides(ui, palette);
                                        changed |= ui
                                            .add_sized(
                                                egui::vec2(90.0, 0.0),
                                                egui::DragValue::new(
                                                    &mut editing_palette.tooltip_text_size,
                                                )
                                                .range(8.0..=24.0)
                                                .speed(0.2),
                                            )
                                            .changed();
                                    },
                                );
                                ui.end_row();

                                eden_text_label(ui, palette, &i18n.tr("theme_explorer_rowheight"));
                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        apply_eden_visual_overrides(ui, palette);
                                        changed |= ui
                                            .add_sized(
                                                egui::vec2(90.0, 0.0),
                                                egui::DragValue::new(
                                                    &mut editing_palette.row_height,
                                                )
                                                .range(8.0..=32.0)
                                                .speed(0.5),
                                            )
                                            .changed();
                                    },
                                );
                                ui.end_row();

                                eden_text_label(ui, palette, &i18n.tr("theme_sidebar_iconsize"));
                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        apply_eden_visual_overrides(ui, palette);
                                        changed |= ui
                                            .add_sized(
                                                egui::vec2(90.0, 0.0),
                                                egui::DragValue::new(
                                                    &mut editing_palette.sidebar_icon_size,
                                                )
                                                .range(8.0..=32.0)
                                                .speed(0.2),
                                            )
                                            .changed();
                                    },
                                );
                                ui.end_row();

                                eden_text_label(ui, palette, &i18n.tr("theme_tab_iconsize"));
                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        apply_eden_visual_overrides(ui, palette);
                                        changed |= ui
                                            .add_sized(
                                                egui::vec2(90.0, 0.0),
                                                egui::DragValue::new(
                                                    &mut editing_palette.tab_icon_size,
                                                )
                                                .range(8.0..=32.0)
                                                .speed(0.2),
                                            )
                                            .changed();
                                    },
                                );
                                ui.end_row();

                                eden_text_label(
                                    ui,
                                    palette,
                                    &i18n.tr("theme_sidebar_item_spacing_y"),
                                );
                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        apply_eden_visual_overrides(ui, palette);
                                        changed |= ui
                                            .add_sized(
                                                egui::vec2(90.0, 0.0),
                                                egui::DragValue::new(
                                                    &mut editing_palette.sidebar_item_spacing_y,
                                                )
                                                .range(-0.3..=2.0)
                                                .speed(0.1),
                                            )
                                            .changed();
                                    },
                                );
                                ui.end_row();
                            });

                        ui.add_space(8.0);

                        egui::Grid::new("typography_font_settings")
                            .num_columns(2)
                            .spacing([12.0, 6.0])
                            .show(ui, |ui| {
                                eden_text_label(ui, palette, &i18n.tr("theme_font"));
                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        if let Some(new_font) = font_selector(
                                            ui,
                                            palette,
                                            "theme_font_selector",
                                            &editing_palette.font_name,
                                        ) {
                                            editing_palette.font_name = new_font;
                                            changed = true;
                                        }
                                    },
                                );
                                ui.end_row();
                            });

                        ui.add_space(6.0);
                        ui.separator();

                        eden_text_label(ui, palette, &i18n.tr("theme_core_colors"));

                        ui.add_space(6.0);

                        egui::Grid::new("theme_corecolors")
                            .num_columns(2)
                            .spacing([12.0, 6.0])
                            .show(ui, |ui| {
                                eden_text_label(ui, palette, &i18n.tr("theme_colors_presets"));

                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        apply_eden_visual_overrides(ui, palette);

                                        if let Some(new_preset_name) = color_presets_selector(
                                            ui,
                                            palette,
                                            "theme_color_presets",
                                            preset_name,
                                        ) {
                                            if apply_color_preset(
                                                editing_palette,
                                                &new_preset_name,
                                                selected_mode,
                                            ) {
                                                *preset_name = new_preset_name;
                                                changed = true;
                                            }
                                        }
                                    },
                                );
                                ui.end_row();

                                eden_text_label(ui, palette, &i18n.tr("theme_colors_primary"));

                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        apply_eden_visual_overrides(ui, palette);

                                        let primary_changed =
                                            color_picker_control(ui, &mut editing_palette.primary);

                                        if primary_changed {
                                            regenerate_base_derived_colors(
                                                editing_palette,
                                                selected_mode == ThemeMode::Dark,
                                            );
                                            *preset_name = "Custom".to_string();
                                            changed = true;
                                        }
                                    },
                                );
                                ui.end_row();

                                eden_text_label(
                                    ui,
                                    palette,
                                    &i18n.tr("theme_colors_primary_hover"),
                                );

                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        apply_eden_visual_overrides(ui, palette);

                                        let hover_changed = color_picker_control(
                                            ui,
                                            &mut editing_palette.primary_hover,
                                        );

                                        if hover_changed {
                                            *preset_name = "Custom".to_string();
                                            changed = true;
                                        }
                                    },
                                );
                                ui.end_row();

                                eden_text_label(
                                    ui,
                                    palette,
                                    &i18n.tr("theme_colors_primary_active"),
                                );

                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        apply_eden_visual_overrides(ui, palette);

                                        let active_changed = color_picker_control(
                                            ui,
                                            &mut editing_palette.primary_active,
                                        );

                                        if active_changed {
                                            *preset_name = "Custom".to_string();
                                            changed = true;
                                        }
                                    },
                                );
                                ui.end_row();

                                eden_text_label(ui, palette, &i18n.tr("theme_active_tab_outline"));

                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        ui.allocate_ui_with_layout(
                                            egui::vec2(16.0, ui.available_height()),
                                            egui::Layout::right_to_left(egui::Align::Center),
                                            |ui| {
                                                apply_eden_visual_overrides(ui, palette);
                                                let outline_changed = draw_checkbox(
                                                    ui,
                                                    palette,
                                                    &mut editing_palette.active_tab_outline,
                                                    "theme_active_tab_outline",
                                                )
                                                .clicked();

                                                if outline_changed {
                                                    *preset_name = "Custom".to_string();
                                                    changed = true;
                                                }
                                            },
                                        );
                                    },
                                );
                                ui.end_row();

                                eden_text_label(
                                    ui,
                                    palette,
                                    &i18n.tr("theme_colors_borders_default"),
                                );

                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        apply_eden_visual_overrides(ui, palette);

                                        let borders_changed = color_picker_control(
                                            ui,
                                            &mut editing_palette.borders_default,
                                        );

                                        if borders_changed {
                                            *preset_name = "Custom".to_string();
                                            changed = true;
                                        }
                                    },
                                );
                                ui.end_row();

                                eden_text_label(
                                    ui,
                                    palette,
                                    &i18n.tr("theme_colors_borders_active"),
                                );

                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        apply_eden_visual_overrides(ui, palette);

                                        let active_borders_changed = color_picker_control(
                                            ui,
                                            &mut editing_palette.borders_active,
                                        );

                                        if active_borders_changed {
                                            *preset_name = "Custom".to_string();
                                            changed = true;
                                        }
                                    },
                                );
                                ui.end_row();

                                eden_text_label(
                                    ui,
                                    palette,
                                    &i18n.tr("theme_colors_application_background"),
                                );

                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        apply_eden_visual_overrides(ui, palette);

                                        let bg_changed = color_picker_control(
                                            ui,
                                            &mut editing_palette.application_bg_color,
                                        );

                                        if bg_changed {
                                            *preset_name = "Custom".to_string();
                                            changed = true;
                                        }
                                    },
                                );
                                ui.end_row();
                            });
                    });
                });

            // FOOTER
            ui.horizontal(|ui| {
                if eden_button(ui, palette, &i18n.tr("theme_export")).clicked() {
                    action = Some(ThemeCustomizerAction::ExportTheme(selected_mode));
                }

                if eden_button(ui, palette, &i18n.tr("theme_import")).clicked() {
                    action = Some(ThemeCustomizerAction::ImportTheme(selected_mode));
                }
                if eden_button(ui, palette, &i18n.tr("theme_reset")).clicked() {
                    let default = get_default_palette(selected_mode);

                    match selected_mode {
                        ThemeMode::Dark => {
                            customizer.dark_palette = default;
                            customizer.dark_preset_name = "Eden".to_string();
                        }
                        ThemeMode::Light => {
                            customizer.light_palette = default;
                            customizer.light_preset_name = "Eden".to_string();
                        }
                    }

                    action = Some(ThemeCustomizerAction::ResetToDefaults(selected_mode));
                }
            });

            if changed && action.is_none() {
                action = Some(ThemeCustomizerAction::ThemeUpdated(selected_mode));
            }
        });

    customizer.open = window_open;

    action
}

fn color_picker_control(ui: &mut egui::Ui, color: &mut egui::Color32) -> bool {
    rgba_color_edit_button(ui, color).changed()
}

fn font_selector(
    ui: &mut egui::Ui,
    palette: &ThemePalette,
    label: &str,
    current_font: &str,
) -> Option<String> {
    let fonts = get_font_list();

    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
        let mut selected_text = current_font.to_string();
        let mut changed = false;

        draw_dropdown(
            ui,
            palette,
            egui::Id::new(label),
            200.0,
            selected_text.clone(),
            |ui| {
                egui::ScrollArea::vertical()
                    .max_height(200.0)
                    .show(ui, |ui| {
                        for font in fonts.iter() {
                            let rich_text = egui::RichText::new(font.as_str());

                            if ui
                                .selectable_label(font == current_font, rich_text)
                                .clicked()
                            {
                                selected_text = font.clone();
                                changed = true;
                                ui.close();
                            }
                        }
                    });
            },
        );

        if changed { Some(selected_text) } else { None }
    })
    .inner
}

fn color_presets_selector(
    ui: &mut egui::Ui,
    palette: &ThemePalette,
    label: &str,
    current_font: &str,
) -> Option<String> {
    let color_presets = get_color_presets();

    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
        let mut selected_text = current_font.to_string();
        let mut changed = false;

        draw_dropdown(
            ui,
            palette,
            egui::Id::new(label),
            200.0,
            selected_text.clone(),
            |ui| {
                egui::ScrollArea::vertical()
                    .max_height(200.0)
                    .show(ui, |ui| {
                        for preset in color_presets.iter() {
                            let rich_text = egui::RichText::new(preset.name.clone());

                            if ui
                                .selectable_label(preset.name == current_font, rich_text)
                                .clicked()
                            {
                                selected_text = preset.name.clone();
                                changed = true;
                                ui.close();
                            }
                        }
                    });
            },
        );

        if changed { Some(selected_text) } else { None }
    })
    .inner
}
