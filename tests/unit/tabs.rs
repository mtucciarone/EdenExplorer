use super::*;

const SPACING: f32 = 8.0;

// Width the row actually consumes, mirroring the draw order: -2 lead,
// optional nav, tabs, optional nav, + button, each separated by spacing.
fn drawn_width(l: &TabStripLayout) -> f32 {
    let nav = if l.tabs_need_scroll {
        2.0 * (TAB_CONTROL_SIZE + SPACING)
    } else {
        0.0
    };
    -2.0 + nav + l.tab_view_width + SPACING + TAB_CONTROL_SIZE
}

#[test]
fn layout_never_overlaps_caption_buttons() {
    for width in [600.0_f32, 800.0, 1000.0, 1600.0] {
        for count in 0..30 {
            let l = compute_tab_strip_layout(width, count, SPACING);
            let limit = (width - gui_platform_services().caption_controls_width()).max(0.0);
            if width - gui_platform_services().caption_controls_width()
                > 2.0 * TAB_CONTROL_SIZE + 4.0 * SPACING + 80.0
            {
                assert!(
                    drawn_width(&l) <= limit + 0.01,
                    "width {width} count {count}: {} > {limit}",
                    drawn_width(&l)
                );
            }
        }
    }
}

#[test]
fn few_tabs_do_not_scroll_and_use_preferred_width() {
    let l = compute_tab_strip_layout(1600.0, 3, SPACING);
    assert!(!l.tabs_need_scroll);
    assert_eq!(l.tab_width, PREFERRED_TAB_WIDTH);
    assert_eq!(l.tab_view_width, l.tabs_content_width);
}

#[test]
fn many_tabs_scroll_at_minimum_width() {
    let l = compute_tab_strip_layout(900.0, 20, SPACING);
    assert!(l.tabs_need_scroll);
    assert_eq!(l.tab_width, MIN_TAB_WIDTH);
    assert!(l.tabs_content_width > l.tab_view_width);
}

#[test]
fn tab_controls_reserve_drawn_size() {
    // Buttons are drawn at TAB_CONTROL_SIZE; the budget must use the same.
    let l = compute_tab_strip_layout(900.0, 20, SPACING);
    let region =
        900.0 - gui_platform_services().caption_controls_width() - TAB_CONTROL_SIZE - SPACING;
    assert!(l.tab_view_width + 2.0 * TAB_CONTROL_SIZE <= region);
}
