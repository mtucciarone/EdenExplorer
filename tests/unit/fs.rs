use super::*;
use std::time::{Duration, Instant};

#[test]
fn debouncer_is_idle_without_events() {
    let mut d = ChangeDebouncer::default();
    let t0 = Instant::now();
    assert!(!d.is_pending());
    assert_eq!(d.time_until_due(t0), None);
    assert!(!d.take_due(t0 + Duration::from_secs(10)));
}

#[test]
fn debouncer_waits_for_quiet_period_then_fires_once() {
    let mut d = ChangeDebouncer::default();
    let t0 = Instant::now();
    d.record_event(t0);
    assert!(!d.take_due(t0 + Duration::from_millis(100)));
    assert!(d.take_due(t0 + WATCH_DEBOUNCE));
    assert!(!d.is_pending());
    assert!(!d.take_due(t0 + Duration::from_secs(5)));
}

#[test]
fn debouncer_burst_coalesces_into_one_rescan() {
    let mut d = ChangeDebouncer::default();
    let t0 = Instant::now();
    for i in 0..10 {
        d.record_event(t0 + Duration::from_millis(i * 100));
    }
    assert!(!d.take_due(t0 + Duration::from_millis(1100)));
    assert!(d.take_due(t0 + Duration::from_millis(1200)));
    assert!(!d.take_due(t0 + Duration::from_millis(1300)));
}

#[test]
fn debouncer_continuous_burst_is_capped_by_max_wait() {
    let mut d = ChangeDebouncer::default();
    let t0 = Instant::now();
    for i in 0..30 {
        d.record_event(t0 + Duration::from_millis(i * 100));
    }
    assert!(d.take_due(t0 + WATCH_MAX_WAIT));
}

#[test]
fn debouncer_reports_remaining_time() {
    let mut d = ChangeDebouncer::default();
    let t0 = Instant::now();
    d.record_event(t0);
    assert_eq!(
        d.time_until_due(t0 + Duration::from_millis(100)),
        Some(WATCH_DEBOUNCE - Duration::from_millis(100))
    );
}
