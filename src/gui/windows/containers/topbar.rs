use crate::core::i18n::I18n;
use crate::gui::icon_system::{AppIcon, paint_icon};
use crate::gui::utils::{clickable_active_icon, clickable_icon};
use crate::gui::windows::containers::structs::TopbarAction;
use crate::platform::WindowHandle;
use crate::platform::gui_platform_services;
use eframe::egui;
use egui::Pos2;

pub fn draw_topbar(
    ui: &mut egui::Ui,
    i18n: &I18n,
    is_dark: bool,
    is_file_explorer: bool,
    sidebar_collapsed: bool,
    window_handle: Option<WindowHandle>,
    palette: &crate::gui::theme::ThemePalette,
    has_split: bool,
) -> TopbarAction {
    let mut action = TopbarAction::default();

    if sidebar_collapsed {
        // Collapsed: icons stack in a narrow vertical rail, centered.
        ui.with_layout(egui::Layout::top_down(egui::Align::Center), |ui| {
            draw_hamburger_menu(ui, i18n, palette, &mut action);
            draw_mode_icons(
                ui,
                i18n,
                is_dark,
                is_file_explorer,
                sidebar_collapsed,
                palette,
                &mut action,
                has_split,
            );
            draw_drag_region(ui, window_handle);
        });
    } else {
        // Expanded: original horizontal topbar row.
        ui.horizontal(|ui| {
            ui.add_space(12.0);
            draw_hamburger_menu(ui, i18n, palette, &mut action);

            ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                draw_mode_icons(
                    ui,
                    i18n,
                    is_dark,
                    is_file_explorer,
                    sidebar_collapsed,
                    palette,
                    &mut action,
                    has_split,
                );
            });

            draw_drag_region(ui, window_handle);
        });
    }

    action
}

fn draw_hamburger_menu(
    ui: &mut egui::Ui,
    i18n: &I18n,
    palette: &crate::gui::theme::ThemePalette,
    action: &mut TopbarAction,
) {
    let menu_id = egui::Id::unique("topbar_hamburger_menu");

    let mut menu_open = ui.memory(|mem| mem.data.get_temp::<bool>(menu_id).unwrap_or(false));
    if menu_open && ui.input(|i| i.key_pressed(egui::Key::Escape)) {
        menu_open = false;
        ui.memory_mut(|mem| mem.data.insert_temp(menu_id, false));
    }

    if clickable_icon(ui, AppIcon::List.regular(), palette)
        .on_hover_text(
            egui::RichText::new(&i18n.tr("tooltip_mainmenu"))
                .size(palette.tooltip_text_size)
                .color(palette.tooltip_text_color),
        )
        .on_hover_cursor(egui::CursorIcon::PointingHand)
        .clicked()
    {
        ui.memory_mut(|mem| mem.data.insert_temp(menu_id, !menu_open));
    }

    if menu_open {
        let icon_rect = ui.min_rect();
        let popup_pos = Pos2::new(icon_rect.min.x, icon_rect.max.y);

        let area_response = egui::Area::new(egui::Id::unique("topbar_hamburger_menu_area"))
            .fixed_pos(popup_pos)
            .show(ui.ctx(), |ui| {
                egui::containers::Frame::popup(ui.style()).show(ui, |ui| {
                    // Every row gets the width of the widest label so hit areas and hover
                    // fills line up.
                    let labels = [
                        i18n.tr("theme"),
                        i18n.tr("settings"),
                        i18n.tr("about"),
                        i18n.tr("exit"),
                    ];
                    let menu_width = labels
                        .iter()
                        .map(|label| menu_item_content_width(ui, label, palette))
                        .fold(120.0_f32, f32::max);
                    ui.set_min_width(menu_width);

                    if menu_item(
                        ui,
                        AppIcon::Palette.regular(),
                        &labels[0],
                        palette,
                        menu_width,
                    )
                    .clicked()
                    {
                        action.customize_theme = true;
                        ui.memory_mut(|mem| mem.data.insert_temp(menu_id, false));
                    }

                    if menu_item(
                        ui,
                        AppIcon::Sliders.regular(),
                        &labels[1],
                        palette,
                        menu_width,
                    )
                    .clicked()
                    {
                        action.open_settings = true;
                        ui.memory_mut(|mem| mem.data.insert_temp(menu_id, false));
                    }

                    if menu_item(
                        ui,
                        AppIcon::Question.regular(),
                        &labels[2],
                        palette,
                        menu_width,
                    )
                    .clicked()
                    {
                        action.about = true;
                        ui.memory_mut(|mem| mem.data.insert_temp(menu_id, false));
                    }

                    if menu_item(
                        ui,
                        AppIcon::ArrowsClockwise.regular(),
                        &i18n.tr("check_for_updates"),
                        palette,
                        menu_width,
                    )
                    .clicked()
                    {
                        action.check_for_updates = true;
                        ui.memory_mut(|mem| mem.data.insert_temp(menu_id, false));
                    }

                    if menu_item(ui, AppIcon::X.regular(), &labels[3], palette, menu_width)
                        .clicked()
                    {
                        action.exit = true;
                        ui.memory_mut(|mem| mem.data.insert_temp(menu_id, false));
                    }
                });
            })
            .response;

        if area_response.clicked_elsewhere() {
            ui.memory_mut(|mem| mem.data.insert_temp(menu_id, false));
        }
    }
}

fn draw_mode_icons(
    ui: &mut egui::Ui,
    i18n: &I18n,
    is_dark: bool,
    is_file_explorer: bool,
    sidebar_collapsed: bool,
    palette: &crate::gui::theme::ThemePalette,
    action: &mut TopbarAction,
    has_split: bool,
) {
    let sidebar_tooltip_key = if sidebar_collapsed {
        "tooltip_show_sidebar"
    } else {
        "tooltip_hide_sidebar"
    };
    if clickable_active_icon(
        ui,
        AppIcon::SidebarSimple.regular(),
        ui.visuals().text_color(),
        !sidebar_collapsed,
        palette,
    )
    .on_hover_text(
        egui::RichText::new(&i18n.tr(sidebar_tooltip_key))
            .size(palette.tooltip_text_size)
            .color(palette.tooltip_text_color),
    )
    .on_hover_cursor(egui::CursorIcon::PointingHand)
    .clicked()
    {
        action.toggle_sidebar = true;
    }

    let icon = if is_dark {
        AppIcon::Sun.regular()
    } else {
        AppIcon::Moon.regular()
    };

    if clickable_icon(ui, icon, palette)
        .on_hover_text(
            egui::RichText::new(&i18n.tr("tooltip_theme"))
                .size(palette.tooltip_text_size)
                .color(palette.tooltip_text_color),
        )
        .on_hover_cursor(egui::CursorIcon::PointingHand)
        .clicked()
    {
        action.toggle_theme = true;
    }

    ui.separator();

    if clickable_active_icon(
        ui,
        AppIcon::Tabs.regular(),
        ui.visuals().text_color(),
        is_file_explorer,
        palette,
    )
    .on_hover_text(
        egui::RichText::new(&i18n.tr("tooltip_show_file_explorer"))
            .size(palette.tooltip_text_size)
            .color(palette.tooltip_text_color),
    )
    .on_hover_cursor(egui::CursorIcon::PointingHand)
    .clicked()
    {
        action.set_file_explorer = Some(true);
    }

    if clickable_active_icon(
        ui,
        AppIcon::Tag.regular(),
        ui.visuals().text_color(),
        !is_file_explorer,
        palette,
    )
    .on_hover_text(
        egui::RichText::new(&i18n.tr("tooltip_show_tags"))
            .size(palette.tooltip_text_size)
            .color(palette.tooltip_text_color),
    )
    .on_hover_cursor(egui::CursorIcon::PointingHand)
    .clicked()
    {
        action.set_file_explorer = Some(false);
    }

    if is_file_explorer {
        let (icon, tooltip_key) = if has_split {
            (
                AppIcon::ArrowsInLineHorizontal.regular(),
                "tooltip_close_split",
            )
        } else {
            (AppIcon::SplitHorizontal.regular(), "tooltip_open_split")
        };
        if clickable_icon(ui, icon, palette)
            .on_hover_text(
                egui::RichText::new(i18n.tr(tooltip_key))
                    .size(palette.tooltip_text_size)
                    .color(palette.tooltip_text_color),
            )
            .on_hover_cursor(egui::CursorIcon::PointingHand)
            .clicked()
        {
            action.toggle_active_tab_split = true;
        }
    }
}

fn draw_drag_region(ui: &mut egui::Ui, window_handle: Option<WindowHandle>) {
    // Remaining empty space: lets the user drag the window from the topbar.
    let drag_rect = ui.available_rect_before_wrap();
    if drag_rect.width() > 0.0 && drag_rect.height() > 0.0 {
        let resp = ui.allocate_rect(drag_rect, egui::Sense::click_and_drag());
        if resp.double_clicked() {
            if let Some(window_handle) = window_handle {
                gui_platform_services().toggle_window_fullscreen(window_handle);
            }
        }
        if resp.drag_started() || resp.dragged() {
            ui.ctx().send_viewport_cmd(egui::ViewportCommand::StartDrag);
        }
    }
}

/* Width a menu row needs for its icon, spacing, and label. */
fn menu_item_content_width(
    ui: &mut egui::Ui,
    label: &str,
    palette: &crate::gui::theme::ThemePalette,
) -> f32 {
    let text_galley = ui.fonts_mut(|fonts| {
        fonts.layout_no_wrap(
            label.to_owned(),
            egui::FontId::proportional(palette.text_size),
            ui.visuals().text_color(),
        )
    });
    let icon_width = palette.text_size + 2.0;
    let spacing = 4.0;
    icon_width + spacing + text_galley.size().x
}

fn menu_item(
    ui: &mut egui::Ui,
    icon: crate::gui::icon_system::StyledIcon,
    label: &str,
    palette: &crate::gui::theme::ThemePalette,
    width: f32,
) -> egui::Response {
    let row_height = 20.0;
    let icon_width = palette.text_size + 2.0;
    let spacing = 4.0;

    // Span the whole menu width so the entire row is clickable, not just icon + label.
    let row_width = width.max(menu_item_content_width(ui, label, palette));
    let total_size = egui::vec2(row_width, row_height);

    let (rect, response) = ui.allocate_exact_size(total_size, egui::Sense::click());
    if response.hovered() {
        ui.painter()
            .rect_filled(rect, 4.0, ui.visuals().widgets.hovered.weak_bg_fill);
    }
    let mut x = rect.min.x;
    let center_y = rect.center().y;

    let icon_color = if response.hovered() {
        palette.primary
    } else {
        ui.visuals().text_color()
    };
    let icon_rect = egui::Rect::from_min_size(
        egui::pos2(x, center_y - icon_width / 2.0),
        egui::vec2(icon_width, icon_width),
    );
    paint_icon(ui, icon_rect, icon, icon_width, icon_color);
    x += icon_width + spacing;

    let text_color = if response.hovered() {
        palette.primary
    } else {
        ui.visuals().text_color()
    };
    ui.painter().text(
        egui::pos2(x, center_y),
        egui::Align2::LEFT_CENTER,
        label,
        egui::FontId::proportional(palette.text_size),
        text_color,
    );

    response
}
