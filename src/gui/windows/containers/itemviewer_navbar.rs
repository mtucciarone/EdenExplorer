use crate::core::i18n::I18n;
use crate::core::platform_services::NewFileTemplate;
use crate::gui::icon_system::{AppIcon, StyledIcon, draw_icon, paint_icon};
use crate::gui::theme::{ThemePalette, error_color};
use crate::gui::utils::{clickable_icon, expand_environment_variables};
use crate::gui::windows::containers::enums::{ItemViewerContextAction, ItemViewerNavAction};
use crate::gui::windows::containers::itemviewer_helper::draw_new_file_template_buttons;
use crate::gui::windows::containers::structs::{
    Breadcrumb, ItemViewerDisplayMode, ItemViewerNavBarAction, RenderedBreadcrumb, TabView,
};
use crate::platform::windows::icons::IconCache;
use crate::platform::{gui_platform_services, path_service};
use eframe::egui;
use egui::FontId;
use egui::containers::{Popup, PopupCloseBehavior};
use egui::text::{CCursor, CCursorRange};
use std::path::{Path, PathBuf};
use std::process::Command;

pub fn draw_itemviewer_navigation_bar(
    ui: &mut egui::Ui,
    i18n: &I18n,
    icon_cache: &IconCache,
    tab: &mut TabView,
    tab_id: u64,
    palette: &ThemePalette,
    is_favorited: bool,
    drag_active: bool,
    drag_hover_target: Option<PathBuf>,
    extra_actions_bar: bool,
    clipboard_has_files: bool,
) -> ItemViewerNavBarAction {
    let mut action = ItemViewerNavBarAction::default();
    let tabbar_rect = ui.available_rect_before_wrap();
    ui.set_clip_rect(tabbar_rect);

    let pointer_pos = ui.input(|i| i.pointer.interact_pos().or_else(|| i.pointer.hover_pos()));
    let pointer_released =
        ui.input(|i| i.pointer.any_released() && i.pointer.interact_pos().is_some());
    let hovered_target_ref = drag_hover_target.as_ref();
    let mut breadcrumb_drop_target: Option<PathBuf> = None;
    let pointer_in_tabbar = pointer_pos
        .map(|pos| tabbar_rect.contains(pos))
        .unwrap_or(false);
    let can_go_back = tab.nav.can_go_back();
    let can_go_forward = tab.nav.can_go_forward();
    let is_recycle_bin = tab.nav.is_recycle_bin();
    let is_virtual_results = tab.virtual_results.is_some();

    ui.horizontal(|ui| {
        ui.add_space(1.5);
        let toolbar_action = draw_navigation_bar_buttons(
            ui,
            i18n,
            palette,
            is_favorited,
            &tab.nav.current,
            tab.nav.is_root() || is_virtual_results,
            is_recycle_bin,
            can_go_back,
            can_go_forward,
            tab.display_mode,
            extra_actions_bar,
            &tab.explorer_state.selected_paths,
            clipboard_has_files,
        );

        merge_toolbar_action(&mut action, toolbar_action);
        if action.toggle_gallery {
            tab.display_mode = match tab.display_mode {
                ItemViewerDisplayMode::Details => ItemViewerDisplayMode::Gallery,
                ItemViewerDisplayMode::Gallery => ItemViewerDisplayMode::Details,
            };
        }

        ui.separator();

        let mut address_bar = ui.available_rect_before_wrap();
        address_bar.max.x = (address_bar.max.x - 6.0).max(address_bar.min.x);

        let show_address_bar = !is_virtual_results && !tab.breadcrumb_path_editing;
        let show_address_border = !is_virtual_results;

        if show_address_bar {
            ui.add_space(ui.spacing().item_spacing.x);
        }

        let breadcrumb_width = (address_bar.width() - ui.spacing().item_spacing.x * 2.0).max(0.0);
        if let Some(result_view) = tab.virtual_results.as_ref() {
            ui.label(
                egui::RichText::new(&result_view.title)
                    .size(palette.text_size)
                    .color(palette.text_header_section),
            );
        } else if tab.breadcrumb_path_editing {
            let text_edit_id = ui.id().with(("breadcrumbs_path_edit", tab_id));

            if tab.breadcrumb_select_all_on_focus {
                let mut state =
                    egui::widgets::text_edit::TextEditState::load(ui.ctx(), text_edit_id)
                        .unwrap_or_default();
                let cursor_end = CCursor::new(tab.breadcrumb_path_buffer.chars().count());
                state
                    .cursor
                    .set_char_range(Some(CCursorRange::two(CCursor::new(0), cursor_end)));
                state.store(ui.ctx(), text_edit_id);
            }

            let mut offset_x = 0.0;
            if tab.breadcrumb_path_error {
                let t = (ui.input(|i| i.time) - tab.breadcrumb_path_error_animation_time) as f32;

                if t < 0.4 {
                    let frequency = 30.0_f32;
                    let amplitude = 4.0 * (1.0 - t / 0.4); // decay
                    offset_x = (t * frequency).sin() * amplitude;
                }
            }

            ui.add_space(offset_x);

            let time_since_error = ui.input(|i| i.time) - tab.breadcrumb_path_error_animation_time;
            let error_strength = (1.0 - time_since_error * 2.0).clamp(0.0, 1.0);

            let stroke_color = if tab.breadcrumb_path_error {
                let error = error_color(ui.visuals().dark_mode);
                let alpha = (255.0 * error_strength) as u8;
                egui::Color32::from_rgba_unmultiplied(error.r(), error.g(), error.b(), alpha)
            } else {
                ui.visuals().widgets.inactive.bg_stroke.color
            };

            ui.add_space(6.0);

            let frame = egui::Frame::NONE
                .stroke(egui::Stroke::new(1.5, stroke_color))
                .corner_radius(egui::CornerRadius::same(palette.medium_radius));

            let (mut resp, cancel_clicked) = frame
                .show(ui, |ui| {
                    egui::Frame::NONE
                        .inner_margin(egui::Margin {
                            left: 0,
                            right: 0,
                            top: -1,
                            bottom: 0,
                        })
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                ui.visuals_mut().selection.stroke.color = ui.visuals().text_color();

                                let cancel_width = 28.0;
                                let spacing = ui.spacing().item_spacing.x;
                                let text_width =
                                    (ui.available_width() - cancel_width - spacing).max(40.0);

                                let resp = ui.add(
                                    egui::TextEdit::singleline(&mut tab.breadcrumb_path_buffer)
                                        .id(text_edit_id)
                                        .frame(if tab.breadcrumb_path_error {
                                            egui::Frame::NONE
                                        } else {
                                            egui::Frame::default()
                                        })
                                        .desired_width(text_width)
                                        .font(FontId::new(
                                            palette.text_size,
                                            egui::FontFamily::Proportional,
                                        )),
                                );

                                let cancel_clicked =
                                    clickable_icon(ui, AppIcon::X.regular(), palette)
                                        .on_hover_text(
                                            egui::RichText::new(
                                                i18n.tr("tooltip_cancel_path_editing"),
                                            )
                                            .size(palette.tooltip_text_size)
                                            .color(palette.tooltip_text_color),
                                        )
                                        .on_hover_cursor(egui::CursorIcon::PointingHand)
                                        .clicked();

                                (resp, cancel_clicked)
                            })
                            .inner
                        })
                        .inner
                })
                .inner;

            if cancel_clicked {
                tab.breadcrumb_path_buffer = tab.nav.current.to_string_lossy().to_string();

                tab.breadcrumb_path_editing = false;
                tab.breadcrumb_just_started_editing = false;
                tab.breadcrumb_path_error = false;
                tab.breadcrumb_path_error_animation_time = 0.0;

                action.is_breadcrumb_path_edit_active = false;

                ui.memory_mut(|mem| mem.surrender_focus(text_edit_id));
            } else {
                if resp.changed() {
                    tab.breadcrumb_path_error = false;
                }

                if tab.breadcrumb_path_error && resp.hovered() {
                    resp = resp.on_hover_text(
                        egui::RichText::new(i18n.tr("tooltip_path_does_not_exist"))
                            .size(palette.tooltip_text_size)
                            .color(palette.tooltip_text_color),
                    );
                }

                if !tab.breadcrumb_just_started_editing || tab.breadcrumb_path_error {
                    resp.request_focus();
                    tab.breadcrumb_just_started_editing = true;
                }

                if resp.has_focus() {
                    tab.breadcrumb_select_all_on_focus = false;
                }

                action.is_breadcrumb_path_edit_active = resp.has_focus();

                let enter = ui.input(|i| i.key_pressed(egui::Key::Enter));
                let escape = ui.input(|i| i.key_pressed(egui::Key::Escape));

                let mut exit_edit_mode = false;

                if enter {
                    let input = tab.breadcrumb_path_buffer.trim().trim_matches('"');
                    let expanded_input = expand_environment_variables(input);
                    let new_path = PathBuf::from(&expanded_input);

                    if new_path.exists() {
                        action.nav_to = Some(new_path);
                        exit_edit_mode = true;
                    } else {
                        println!(
                            "{}: {} ({}: {})",
                            i18n.tr("tooltip_invalid_path"),
                            tab.breadcrumb_path_buffer,
                            i18n.tr("tooltip_invalid_path_expanded"),
                            expanded_input
                        );

                        tab.breadcrumb_path_error = true;
                        tab.breadcrumb_path_error_animation_time = ui.input(|i| i.time);
                    }
                } else if escape || resp.lost_focus() {
                    tab.breadcrumb_path_buffer = tab.nav.current.to_string_lossy().to_string();

                    exit_edit_mode = true;
                }

                if exit_edit_mode {
                    tab.breadcrumb_path_editing = false;
                    tab.breadcrumb_just_started_editing = false;
                    tab.breadcrumb_path_error = false;
                    tab.breadcrumb_path_error_animation_time = 0.0;

                    ui.memory_mut(|mem| mem.surrender_focus(text_edit_id));
                }
            }
        } else if tab.nav.is_root() || tab.nav.is_recycle_bin() {
            draw_location_icon(
                ui,
                &tab.nav.current,
                icon_cache,
                palette,
                tab.nav.is_root(),
                tab.nav.is_recycle_bin(),
            );

            if ui
                .add(
                    egui::Label::new(
                        egui::RichText::new(if tab.nav.is_recycle_bin() {
                            i18n.tr("recycle_bin")
                        } else {
                            i18n.tr("thispc")
                        })
                        .size(palette.text_size)
                        .color(palette.text_header_section),
                    )
                    .selectable(false)
                    .sense(egui::Sense::click()),
                )
                .clicked()
            {
                action.nav_to = Some(if tab.nav.is_recycle_bin() {
                    path_service().recycle_bin_path()
                } else {
                    path_service().my_pc_path()
                });
            }
        } else {
            let font_id = egui::FontId::new(palette.text_size, egui::FontFamily::Proportional);

            let icon_drawn =
                draw_location_icon(ui, &tab.nav.current, icon_cache, palette, false, false);

            let breadcrumb_available_width = if icon_drawn {
                breadcrumb_width - palette.text_size - 6.0
            } else {
                breadcrumb_width
            };

            let breadcrumbs = build_breadcrumbs(&tab.nav.current);
            let segments =
                layout_breadcrumbs(ui, &breadcrumbs, breadcrumb_available_width, &font_id);

            let mut first = true;

            for crumb in &segments {
                if !first {
                    let old_spacing = ui.spacing().item_spacing;
                    ui.spacing_mut().item_spacing.x = 10.0;

                    let arrow_width = 8.0;
                    let arrow_height = palette.text_size + 2.0;

                    let (rect, _) = ui.allocate_exact_size(
                        egui::vec2(arrow_width, arrow_height),
                        egui::Sense::hover(),
                    );

                    ui.painter().text(
                        rect.center() - egui::vec2(0.0, 1.5),
                        egui::Align2::CENTER_CENTER,
                        ">",
                        egui::FontId::new(palette.text_size, egui::FontFamily::Proportional),
                        palette.text_header_section,
                    );

                    ui.spacing_mut().item_spacing = old_spacing;
                }
                first = false;

                let resp = draw_breadcrumb(ui, crumb, palette);

                handle_breadcrumb_drag(
                    ui,
                    &resp,
                    crumb,
                    &segments,
                    palette,
                    drag_active,
                    hovered_target_ref,
                    pointer_pos,
                    pointer_released,
                    &mut breadcrumb_drop_target,
                    &mut action,
                );

                handle_breadcrumb_hover(ui, &resp);

                handle_breadcrumb_click(&resp, crumb, &segments, drag_active, &mut action);
            }
        }

        if show_address_border && address_bar.is_positive() {
            let border = if ui.rect_contains_pointer(address_bar) {
                palette.borders_active.gamma_multiply(0.65)
            } else {
                palette.borders_active.gamma_multiply(0.25)
            };
            ui.painter().rect_stroke(
                address_bar,
                palette.large_radius,
                egui::Stroke::new(1.0, border),
                egui::StrokeKind::Inside,
            );
            let empty_area = ui.available_rect_before_wrap().intersect(address_bar);
            if empty_area.is_positive()
                && ui
                    .interact(
                        empty_area,
                        ui.id().with("breadcrumb_empty"),
                        egui::Sense::click(),
                    )
                    .on_hover_cursor(egui::CursorIcon::Text)
                    .clicked()
            {
                tab.breadcrumb_path_editing = true;
                tab.breadcrumb_select_all_on_focus = true;
                tab.breadcrumb_path_buffer = if tab.nav.is_root() || is_recycle_bin {
                    String::new()
                } else {
                    tab.nav.current.to_string_lossy().to_string()
                };
            }
        }
    });

    if action.nav.is_none() && pointer_in_tabbar && !tab.breadcrumb_path_editing {
        if can_go_back && ui.input(|i| i.pointer.button_pressed(egui::PointerButton::Extra1)) {
            action.nav = Some(ItemViewerNavAction::Back);
        } else if can_go_forward
            && ui.input(|i| i.pointer.button_pressed(egui::PointerButton::Extra2))
        {
            action.nav = Some(ItemViewerNavAction::Forward);
        }
    }

    action.move_files_to_breadcrumb_dir = breadcrumb_drop_target;
    action
}

fn nav_icon_button(
    ui: &mut egui::Ui,
    icon: StyledIcon,
    palette: &ThemePalette,
    enabled: bool,
    hover_text: &str,
) -> egui::Response {
    let size = palette.text_size + 2.0;
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(size, size), egui::Sense::click());
    paint_icon(
        ui,
        rect,
        icon,
        size,
        if enabled {
            ui.visuals().text_color()
        } else {
            ui.visuals().weak_text_color()
        },
    );

    if enabled && resp.hovered() {
        paint_icon(ui, resp.rect, icon, size, palette.primary);
    }

    let resp = resp.on_hover_text(
        egui::RichText::new(hover_text)
            .size(palette.tooltip_text_size)
            .color(palette.tooltip_text_color),
    );

    if enabled {
        resp.on_hover_cursor(egui::CursorIcon::PointingHand)
    } else {
        resp
    }
}

fn draw_navigation_bar_buttons(
    ui: &mut egui::Ui,
    i18n: &I18n,
    palette: &ThemePalette,
    is_favorited: bool,
    current_dir: &Path,
    is_root: bool,
    is_recycle_bin: bool,
    can_go_back: bool,
    can_go_forward: bool,
    display_mode: ItemViewerDisplayMode,
    extra_actions_bar: bool,
    selected_paths: &std::collections::HashSet<PathBuf>,
    clipboard_has_files: bool,
) -> ItemViewerNavBarAction {
    let mut action = ItemViewerNavBarAction::default();

    // Navigation buttons
    if nav_icon_button(
        ui,
        AppIcon::ArrowLeft.regular(),
        palette,
        can_go_back,
        &i18n.tr("tooltip_nav_back"),
    )
    .clicked()
        && can_go_back
    {
        action.nav = Some(ItemViewerNavAction::Back);
    }

    if nav_icon_button(
        ui,
        AppIcon::ArrowRight.regular(),
        palette,
        can_go_forward,
        &i18n.tr("tooltip_nav_forward"),
    )
    .clicked()
        && can_go_forward
    {
        action.nav = Some(ItemViewerNavAction::Forward);
    }

    let can_go_up = !is_root && !is_recycle_bin;
    if nav_icon_button(
        ui,
        AppIcon::ArrowUp.regular(),
        palette,
        can_go_up,
        &i18n.tr("tooltip_nav_up"),
    )
    .clicked()
        && can_go_up
    {
        action.nav = Some(ItemViewerNavAction::Up);
    }

    if clickable_icon(ui, AppIcon::ArrowsClockwise.regular(), palette)
        .on_hover_text(
            egui::RichText::new(i18n.tr("tooltip_refresh"))
                .size(palette.tooltip_text_size)
                .color(palette.tooltip_text_color),
        )
        .on_hover_cursor(egui::CursorIcon::PointingHand)
        .clicked()
    {
        action.refresh_current_directory = true;
    }

    // Action buttons
    if nav_icon_button(
        ui,
        AppIcon::FolderPlus.regular(),
        palette,
        !is_recycle_bin,
        &i18n.tr("tooltip_newfolder"),
    )
    .clicked()
        && !is_recycle_bin
    {
        action.create_folder = true;
    }

    let new_file_resp = nav_icon_button(
        ui,
        AppIcon::FilePlus.regular(),
        palette,
        !is_recycle_bin,
        &i18n.tr("tooltip_newfile"),
    );
    if new_file_resp.clicked() && !is_recycle_bin {
        action.create_file = Some(NewFileTemplate::default_text());
    }
    if !is_recycle_bin && !is_root {
        Popup::context_menu(&new_file_resp)
            .close_behavior(PopupCloseBehavior::CloseOnClickOutside)
            .show(|ui| {
                let templates = gui_platform_services().new_file_templates();
                if let Some(template) = draw_new_file_template_buttons(ui, palette, &templates) {
                    action.create_file = Some(template);
                }
            });
    }

    let star_icon = if is_favorited {
        AppIcon::Star.filled()
    } else {
        AppIcon::Star.regular()
    };
    let star_color = if is_favorited {
        palette.button_favorite_fill
    } else {
        palette.tooltip_text_color
    };

    let star_resp = draw_icon(ui, star_icon, palette.text_size + 2.0, star_color);

    let star_resp = if is_root || is_recycle_bin {
        star_resp.on_hover_text(
            egui::RichText::new(i18n.tr("tooltip_favorites_disabled"))
                .size(palette.tooltip_text_size)
                .color(palette.tooltip_text_color),
        )
    } else {
        star_resp
            .on_hover_text(
                egui::RichText::new(if is_favorited {
                    i18n.tr("tooltip_favorites_remove")
                } else {
                    i18n.tr("tooltip_favorites_add")
                })
                .size(palette.tooltip_text_size)
                .color(palette.tooltip_text_color),
            )
            .on_hover_cursor(egui::CursorIcon::PointingHand)
    };

    if star_resp.clicked() {
        if is_favorited {
            action.remove_favorite = true;
        } else {
            action.add_favorite = true;
        }
    }

    let gallery_color = if display_mode == ItemViewerDisplayMode::Gallery {
        palette.primary
    } else {
        ui.visuals().text_color()
    };
    let gallery_resp = draw_icon(
        ui,
        AppIcon::ImagesSquare.regular(),
        palette.text_size + 2.0,
        gallery_color,
    )
    .on_hover_text(
        egui::RichText::new(i18n.tr("tooltip_gallery_view"))
            .size(palette.tooltip_text_size)
            .color(palette.tooltip_text_color),
    )
    .on_hover_cursor(egui::CursorIcon::PointingHand);
    if gallery_resp.clicked() && !is_recycle_bin && !is_root {
        action.toggle_gallery = true;
    }

    if nav_icon_button(
        ui,
        AppIcon::Terminal.regular(),
        palette,
        !is_recycle_bin,
        &i18n.tr("tooltip_open_terminal"),
    )
    .clicked()
        && !is_recycle_bin
    {
        open_default_terminal(current_dir);
    }

    if extra_actions_bar {
        let mut selected: Vec<PathBuf> = selected_paths.iter().cloned().collect();
        selected.sort();
        let has_selection = !selected.is_empty();
        let edit_enabled = has_selection && !is_recycle_bin;
        let paste_enabled = edit_enabled && clipboard_has_files;

        ui.separator();
        let extra_button = |ui: &mut egui::Ui, icon: StyledIcon, enabled: bool, label: String| {
            nav_icon_button(ui, icon, palette, enabled, &label)
        };
        if extra_button(
            ui,
            AppIcon::ActionCut.regular(),
            edit_enabled,
            i18n.tr("inputs_cut"),
        )
        .clicked()
            && edit_enabled
        {
            action.context_action = Some(ItemViewerContextAction::Cut(selected.clone()));
        }
        if extra_button(
            ui,
            AppIcon::ActionCopy.regular(),
            edit_enabled,
            i18n.tr("inputs_copy"),
        )
        .clicked()
            && edit_enabled
        {
            action.context_action = Some(ItemViewerContextAction::Copy(selected.clone()));
        }
        if extra_button(
            ui,
            AppIcon::ActionPaste.regular(),
            paste_enabled,
            i18n.tr("inputs_paste"),
        )
        .clicked()
            && paste_enabled
        {
            action.context_action = Some(ItemViewerContextAction::Paste);
        }
        if extra_button(
            ui,
            AppIcon::ActionDelete.regular(),
            has_selection,
            i18n.tr("inputs_delete"),
        )
        .clicked()
            && has_selection
        {
            action.context_action = Some(ItemViewerContextAction::Delete {
                paths: selected.clone(),
                permanent: is_recycle_bin,
            });
        }
        if extra_button(
            ui,
            AppIcon::ActionRename.regular(),
            edit_enabled,
            i18n.tr("inputs_rename"),
        )
        .clicked()
            && edit_enabled
        {
            if let Some(path) = selected.first() {
                action.rename_path = Some(path.clone());
            }
        }
        if extra_button(
            ui,
            AppIcon::ActionProperties.regular(),
            has_selection,
            i18n.tr("properties"),
        )
        .clicked()
            && has_selection
        {
            action.context_action = Some(ItemViewerContextAction::Properties(selected));
        }
    }

    action
}

pub(crate) fn open_default_terminal(current_dir: &Path) {
    let start_dir = if path_service().is_my_pc(current_dir) || !current_dir.exists() {
        dirs::home_dir().unwrap_or_else(|| current_dir.to_path_buf())
    } else {
        current_dir.to_path_buf()
    };

    let launched = Command::new("wt.exe")
        .arg("-d")
        .arg(&start_dir)
        .spawn()
        .is_ok()
        || Command::new("powershell.exe")
            .current_dir(&start_dir)
            .spawn()
            .is_ok()
        || Command::new("cmd.exe")
            .current_dir(&start_dir)
            .spawn()
            .is_ok();

    if !launched {
        eprintln!("Failed to open terminal");
    }
}

fn measure_breadcrumb_width(ui: &egui::Ui, font_id: &egui::FontId, text: &str) -> f32 {
    ui.painter()
        .layout_no_wrap(text.to_owned(), font_id.clone(), ui.visuals().text_color())
        .size()
        .x
}

fn truncate_breadcrumb_to_width(
    ui: &egui::Ui,
    font_id: &egui::FontId,
    text: &str,
    max_width: f32,
) -> (String, bool) {
    if measure_breadcrumb_width(ui, font_id, text) <= max_width {
        return (text.to_owned(), false);
    }

    let ellipsis = "...";
    let ellipsis_width = measure_breadcrumb_width(ui, font_id, ellipsis);

    let mut result = String::new();

    for ch in text.chars() {
        let candidate = format!("{result}{ch}");

        if measure_breadcrumb_width(ui, font_id, &candidate) + ellipsis_width > max_width {
            break;
        }

        result.push(ch);
    }

    result.push_str(ellipsis);

    (result, true)
}

fn build_breadcrumbs(path: &Path) -> Vec<Breadcrumb> {
    use std::path::Component;

    if path_service().is_portable_path(path) {
        return path_service()
            .build_portable_breadcrumbs(path)
            .unwrap_or_default()
            .into_iter()
            .map(|(label, path)| Breadcrumb { label, path })
            .collect();
    }

    let mut breadcrumbs = Vec::new();
    let mut current = PathBuf::new();
    let mut drive_prefix = None;

    for component in path.components() {
        match component {
            Component::Prefix(prefix) => {
                let prefix_text = prefix.as_os_str().to_string_lossy().into_owned();
                current.push(prefix.as_os_str());
                drive_prefix = Some(prefix_text);

                breadcrumbs.push(Breadcrumb {
                    label: prefix.as_os_str().to_string_lossy().into_owned(),
                    path: current.clone(),
                });
            }

            Component::RootDir => {
                // A drive prefix by itself (for example `C:`) is drive-relative
                // on Windows. Build the root explicitly as `C:\\` so clicking
                // the drive breadcrumb cannot resolve against the process cwd.
                if let Some(prefix) = &drive_prefix {
                    current = PathBuf::from(format!("{prefix}\\"));
                } else {
                    current.push(Path::new("\\"));
                }
            }

            Component::Normal(name) => {
                current.push(name);

                breadcrumbs.push(Breadcrumb {
                    label: name.to_string_lossy().into_owned(),
                    path: current.clone(),
                });
            }

            _ => {}
        }
    }

    breadcrumbs
}

fn layout_breadcrumbs(
    ui: &egui::Ui,
    breadcrumbs: &[Breadcrumb],
    available_width: f32,
    font_id: &egui::FontId,
) -> Vec<RenderedBreadcrumb> {
    let separator_width =
        measure_breadcrumb_width(ui, font_id, ">") + ui.spacing().item_spacing.x + 10.0;
    const ITEM_PADDING: f32 = 12.0;

    if breadcrumbs.is_empty() {
        return Vec::new();
    }

    // Measure every breadcrumb once.
    let measured: Vec<RenderedBreadcrumb> = breadcrumbs
        .iter()
        .map(|crumb| RenderedBreadcrumb {
            label: crumb.label.clone(),
            full_label: crumb.label.clone(),
            path: crumb.path.clone(),
            truncated: false,
            is_ellipsis: false,
            width: measure_breadcrumb_width(ui, font_id, &crumb.label) + ITEM_PADDING,
        })
        .collect();

    // Fast path: everything fits.
    let total_width: f32 = measured.iter().map(|c| c.width).sum::<f32>()
        + separator_width * measured.len().saturating_sub(1) as f32;

    if total_width <= available_width {
        return measured;
    }

    let ellipsis_width = measure_breadcrumb_width(ui, font_id, "...") + ITEM_PADDING;

    let mut result = Vec::new();

    // Always keep the first breadcrumb.
    result.push(measured[0].clone());

    let mut used_width = measured[0].width;

    // Keep as many breadcrumbs from the right as possible.
    let mut right_side = Vec::new();

    for crumb in measured.iter().skip(1).rev() {
        let needed = crumb.width + separator_width;

        // Leave room for:
        //   - separator before "..."
        //   - "..."
        //   - separator after "..."
        let reserved = separator_width + ellipsis_width + separator_width;

        if used_width + reserved + needed <= available_width {
            used_width += needed;
            right_side.push(crumb.clone());
        } else {
            break;
        }
    }

    right_side.reverse();

    let omitted = right_side.len() < measured.len() - 1;

    if omitted {
        result.push(RenderedBreadcrumb {
            label: "...".into(),
            full_label: "...".into(),
            path: measured[0].path.clone(),
            truncated: false,
            is_ellipsis: true,
            width: ellipsis_width,
        });
    }

    result.extend(right_side);

    // Truncate only the final breadcrumb if needed.
    if let Some(last_index) = result.len().checked_sub(1) {
        let consumed: f32 = result[..last_index]
            .iter()
            .map(|c| c.width + separator_width)
            .sum();

        let remaining = (available_width - consumed).max(80.0);

        let full = result[last_index].full_label.clone();

        let (label, truncated) = truncate_breadcrumb_to_width(ui, font_id, &full, remaining);

        result[last_index].label = label;
        result[last_index].truncated = truncated;
    }

    result
}

fn draw_breadcrumb(
    ui: &mut egui::Ui,
    crumb: &RenderedBreadcrumb,
    palette: &ThemePalette,
) -> egui::Response {
    let inner = egui::Frame::NONE
        .fill(egui::Color32::TRANSPARENT)
        .inner_margin(egui::Margin {
            left: 6,
            right: 6,
            top: -1,
            bottom: 2,
        })
        .corner_radius(egui::CornerRadius::same(palette.medium_radius))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                let resp = ui.add(
                    egui::Label::new(
                        egui::RichText::new(&crumb.label)
                            .size(palette.text_size)
                            .color(palette.text_header_section),
                    )
                    .selectable(false)
                    .sense(egui::Sense::click()),
                );

                if crumb.truncated {
                    resp.on_hover_text(&crumb.full_label)
                } else {
                    resp
                }
            })
            .inner
        });

    inner.response.union(inner.inner)
}

fn handle_breadcrumb_hover(ui: &egui::Ui, resp: &egui::Response) {
    if resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
}

fn handle_breadcrumb_click(
    resp: &egui::Response,
    crumb: &RenderedBreadcrumb,
    segments: &[RenderedBreadcrumb],
    drag_active: bool,
    action: &mut ItemViewerNavBarAction,
) {
    if drag_active || !resp.clicked() {
        return;
    }

    if crumb.is_ellipsis {
        if let Some(first) = segments.first() {
            action.nav_to = Some(first.path.clone());
        }
    } else {
        action.nav_to = Some(crumb.path.clone());
    }
}

fn handle_breadcrumb_drag(
    ui: &egui::Ui,
    resp: &egui::Response,
    crumb: &RenderedBreadcrumb,
    segments: &[RenderedBreadcrumb],
    palette: &ThemePalette,
    drag_active: bool,
    hovered_target_ref: Option<&PathBuf>,
    pointer_pos: Option<egui::Pos2>,
    pointer_released: bool,
    breadcrumb_drop_target: &mut Option<PathBuf>,
    action: &mut ItemViewerNavBarAction,
) {
    if !drag_active {
        return;
    }

    let breadcrumb_target_path = if crumb.is_ellipsis {
        segments.first().map(|c| &c.path)
    } else {
        Some(&crumb.path)
    };

    let hovered = breadcrumb_target_path
        .and_then(|target_path| hovered_target_ref.map(|target| target == target_path))
        .unwrap_or_else(|| {
            pointer_pos
                .map(|pointer| resp.rect.contains(pointer))
                .unwrap_or(false)
        });

    if !hovered {
        return;
    }

    let painter = ui
        .ctx()
        .layer_painter(egui::LayerId::new(
            egui::Order::Background,
            ui.id().with("breadcrumb_drop_bg").with(&crumb.path),
        ))
        .with_clip_rect(ui.clip_rect());

    painter.rect_filled(
        resp.rect,
        egui::CornerRadius::same(palette.medium_radius),
        palette.primary_hover,
    );

    if pointer_released {
        let target = if crumb.is_ellipsis {
            segments.first().map(|c| c.path.clone())
        } else {
            Some(crumb.path.clone())
        };

        if let Some(target) = target {
            *breadcrumb_drop_target = Some(target);
            action.move_files_to_breadcrumb_dir_rect = Some(resp.rect);
        }
    }
}

fn merge_toolbar_action(action: &mut ItemViewerNavBarAction, toolbar: ItemViewerNavBarAction) {
    if action.nav.is_none() {
        action.nav = toolbar.nav;
    }

    if action.nav_to.is_none() {
        action.nav_to = toolbar.nav_to;
    }

    action.refresh_current_directory |= toolbar.refresh_current_directory;
    action.create_folder |= toolbar.create_folder;
    if action.create_file.is_none() {
        action.create_file = toolbar.create_file;
    }
    action.add_favorite |= toolbar.add_favorite;
    action.remove_favorite |= toolbar.remove_favorite;
    action.toggle_gallery |= toolbar.toggle_gallery;
    if action.context_action.is_none() {
        action.context_action = toolbar.context_action;
    }
    if action.rename_path.is_none() {
        action.rename_path = toolbar.rename_path;
    }
}

fn draw_location_icon(
    ui: &mut egui::Ui,
    path: &Path,
    icon_cache: &IconCache,
    palette: &ThemePalette,
    is_root: bool,
    is_recycle_bin: bool,
) -> bool {
    let size = palette.text_size + 2.0;

    // Recycle Bin
    if is_recycle_bin {
        draw_icon(
            ui,
            AppIcon::Trash.regular(),
            size,
            palette.text_header_section,
        );
        return true;
    }

    // This PC
    if is_root {
        let pc_path = PathBuf::from("C:\\");

        if let Some(icon) = icon_cache.get(&pc_path, true) {
            ui.add(egui::Image::new(&icon).fit_to_exact_size(egui::vec2(size, size)));
            return true;
        }

        return false;
    }

    // Recognized system folders
    if let Some(icon) = icon_cache.get_custom_folder_icon(path, true) {
        draw_icon(ui, icon.regular(), size, palette.text_header_section);
        return true;
    }

    // Windows shell icon fallback
    if let Some(icon) = icon_cache.get(path, true) {
        ui.add(egui::Image::new(&icon).fit_to_exact_size(egui::vec2(size, size)));
        return true;
    }

    false
}
