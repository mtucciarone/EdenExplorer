use super::*;

#[test]
fn empty_query_shows_type_to_filter_hint() {
    assert_eq!(filter_status_key(""), "itemviewer_filter_hint");
}

#[test]
fn non_empty_query_shows_escape_cancel_hint() {
    assert_eq!(filter_status_key("report"), "itemviewer_filter_cancel_hint");
}

#[test]
fn activating_filter_requests_focus_and_marks_state_dirty() {
    let mut state = FilterState {
        active: false,
        focus_requested: true,
        dirty: false,
        ..Default::default()
    };

    activate_filter(&mut state);

    assert!(state.active);
    assert!(!state.focus_requested);
    assert!(state.dirty);
}

#[test]
fn status_bar_margins_are_symmetric() {
    assert_eq!(LEFT_MARGIN, RIGHT_MARGIN);
}
