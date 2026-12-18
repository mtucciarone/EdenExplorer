use crossbeam_channel::Sender;
use std::path::{Path, PathBuf};

use crate::core::fs::FileItem;

pub enum ClipboardFileRead {
    Files(Vec<PathBuf>),
    Empty,
    Unavailable,
}

#[derive(Clone, Debug)]
pub enum FileOperationProgress {
    Started,
    Progress {
        total: u32,
        done: u32,
    },
    Item {
        name: String,
    },
    Finished {
        cancelled: bool,
        error: Option<String>,
    },
}

pub enum FileOperationKind {
    Delete { allow_undo: bool },
    Move { destination: PathBuf },
    Copy { destination: PathBuf },
}

/*
 * Platform paths are represented by the core contract so navigation and
 * presentation code do not need to know how a platform models virtual roots
 * or portable devices.
 */
pub trait PlatformPathService: Send + Sync {
    fn my_pc_path(&self) -> PathBuf;
    fn recycle_bin_path(&self) -> PathBuf;
    fn is_my_pc(&self, path: &Path) -> bool;
    fn is_recycle_bin(&self, path: &Path) -> bool;
    fn is_portable_path(&self, path: &Path) -> bool;
    fn is_portable_device_path(&self, path: &Path) -> bool;
    fn portable_device_id(&self, path: &Path) -> Option<String>;
    fn make_portable_path(&self, device_id: &str, object_id: &str) -> PathBuf;
    fn list_portable_devices_with_ids(&self) -> Vec<(String, String)>;
    fn scan_portable_async(&self, path: PathBuf, tx: Sender<FileItem>);
    fn build_portable_breadcrumbs(&self, path: &Path) -> Option<Vec<(String, PathBuf)>>;
}
