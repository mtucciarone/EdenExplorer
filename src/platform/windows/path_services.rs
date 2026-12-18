use crate::core::platform_services::PlatformPathService;
use crate::platform::windows::portable;
use crossbeam_channel::Sender;
use std::path::{Path, PathBuf};

pub const MY_PC_PATH: &str = "::MY_PC::";
pub const MY_RECYCLE_BIN_PATH: &str = "::RECYCLE_BIN::";

pub struct WindowsPathService;

pub static WINDOWS_PATH_SERVICE: &WindowsPathService = &WindowsPathService;

impl PlatformPathService for WindowsPathService {
    fn my_pc_path(&self) -> PathBuf {
        PathBuf::from(MY_PC_PATH)
    }

    fn recycle_bin_path(&self) -> PathBuf {
        PathBuf::from(MY_RECYCLE_BIN_PATH)
    }

    fn is_my_pc(&self, path: &Path) -> bool {
        path == Path::new(MY_PC_PATH)
    }

    fn is_recycle_bin(&self, path: &Path) -> bool {
        path == Path::new(MY_RECYCLE_BIN_PATH)
    }

    fn is_portable_path(&self, path: &Path) -> bool {
        portable::is_portable_path(&path.to_path_buf())
    }

    fn is_portable_device_path(&self, path: &Path) -> bool {
        portable::is_portable_device_path(&path.to_path_buf())
    }

    fn portable_device_id(&self, path: &Path) -> Option<String> {
        portable::parse_portable_path(&path.to_path_buf()).map(|(device_id, _)| device_id)
    }

    fn make_portable_path(&self, device_id: &str, object_id: &str) -> PathBuf {
        portable::make_portable_path(device_id, object_id)
    }

    fn list_portable_devices_with_ids(&self) -> Vec<(String, String)> {
        portable::list_portable_devices_with_ids()
    }

    fn scan_portable_async(&self, path: PathBuf, tx: Sender<crate::core::fs::FileItem>) {
        portable::scan_portable_async(path, tx);
    }

    fn build_portable_breadcrumbs(&self, path: &Path) -> Option<Vec<(String, PathBuf)>> {
        portable::build_breadcrumb_segments(&path.to_path_buf())
    }
}
