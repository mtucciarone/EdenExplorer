use super::WindowsGuiPlatformServices;
use crate::core::platform_services::{FileOperationKind, FileOperationProgress};
use crate::gui::services::GuiPlatformServices;
use crossbeam_channel::unbounded;
use std::collections::HashMap;
use std::sync::Arc;
use std::sync::atomic::AtomicBool;
use std::time::Duration;

#[test]
fn windows_services_resolve_shortcuts_and_cache_file_type_names() {
    let services = WindowsGuiPlatformServices;
    let mut cache = HashMap::new();

    assert!(
        services
            .resolve_shortcut_target(std::path::Path::new("not-a-shortcut.txt"))
            .is_none()
    );

    let first = services.file_type_name("txt", &mut cache);
    let second = services.file_type_name(".txt", &mut cache);
    assert!(!first.is_empty());
    assert_eq!(first, second);
}

#[test]
fn windows_services_report_completion_for_empty_file_operations() {
    let services = WindowsGuiPlatformServices;
    let (progress_tx, progress_rx) = unbounded();

    services.start_file_operation(
        FileOperationKind::Delete { allow_undo: true },
        Vec::new(),
        None,
        progress_tx,
        Arc::new(AtomicBool::new(false)),
        Arc::new(|| {}),
    );

    assert!(matches!(
        progress_rx.recv_timeout(Duration::from_secs(1)),
        Ok(FileOperationProgress::Finished {
            cancelled: false,
            error: None
        })
    ));
}
