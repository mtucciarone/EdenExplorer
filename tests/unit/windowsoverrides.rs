use super::*;

const CLIENT: RECT = RECT {
    left: 100,
    top: 100,
    right: 1100,
    bottom: 700,
};
const RESIZE: i32 = 8;

fn caption() -> RECT {
    caption_buttons_rect(CLIENT, 1.0)
}

fn hit(x: i32, y: i32, maximized: bool) -> u32 {
    hit_test(x, y, CLIENT, RESIZE, maximized, caption())
}

#[test]
fn caption_rect_matches_drawn_buttons() {
    let r = caption();
    assert_eq!(r.right - r.left, 135);
    assert_eq!(r.bottom - r.top, 26);
    assert_eq!(r.right, CLIENT.right);
    let r2 = caption_buttons_rect(CLIENT, 1.5);
    assert_eq!(r2.right - r2.left, 203);
    assert_eq!(r2.bottom - r2.top, 39);
}

#[test]
fn top_band_over_caption_buttons_is_client() {
    // Top 8 px of Close/Max/Min must not start a resize.
    assert_eq!(hit(1050, 100, false), HTCLIENT);
    assert_eq!(hit(1050, 103, false), HTCLIENT);
    assert_eq!(hit(CLIENT.right - 135, 100, false), HTCLIENT);
}

#[test]
fn top_band_elsewhere_still_resizes() {
    assert_eq!(hit(500, 100, false), HTTOP);
    assert_eq!(hit(500, 107, false), HTTOP);
    assert_eq!(hit(500, 108, false), HTCLIENT);
    assert_eq!(hit(CLIENT.right - 136, 100, false), HTTOP);
}

#[test]
fn corners_and_edges() {
    assert_eq!(hit(95, 100, false), HTTOPLEFT);
    assert_eq!(hit(1105, 100, false), HTTOPRIGHT);
    assert_eq!(hit(95, 705, false), HTBOTTOMLEFT);
    assert_eq!(hit(1105, 705, false), HTBOTTOMRIGHT);
    assert_eq!(hit(95, 400, false), HTLEFT);
    assert_eq!(hit(1105, 400, false), HTRIGHT);
    assert_eq!(hit(500, 705, false), HTBOTTOM);
}

#[test]
fn maximized_uses_outward_top_band() {
    assert_eq!(hit(500, 95, true), HTTOP);
    assert_eq!(hit(500, 101, true), HTCLIENT);
    assert_eq!(hit(1050, 105, true), HTCLIENT);
}

#[test]
fn drag_area_and_content_are_client() {
    assert_eq!(hit(500, 120, false), HTCLIENT);
    assert_eq!(hit(500, 400, false), HTCLIENT);
}

#[test]
fn dpi_scale_defaults_to_one() {
    assert_eq!(dpi_scale(0), 1.0);
    assert_eq!(dpi_scale(96), 1.0);
    assert_eq!(dpi_scale(144), 1.5);
}

#[test]
fn dialog_size_is_clamped_to_window() {
    let small = egui::vec2(600.0, 400.0);
    assert_eq!(clamp_dialog_size([600.0, 550.0], small), [560.0, 360.0]);
    let big = egui::vec2(1920.0, 1080.0);
    assert_eq!(clamp_dialog_size([600.0, 550.0], big), [600.0, 550.0]);
}
