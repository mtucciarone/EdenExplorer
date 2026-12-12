/* Neutral data contracts for platform drive enumeration. */
use std::path::PathBuf;

#[allow(dead_code)]
#[derive(Clone)]
pub struct DriveInfo {
    pub display: String,
    pub path: PathBuf,
    pub is_removable: bool,
    pub total_space: Option<u64>,
    pub free_space: Option<u64>,
    pub device_path: Option<String>,
}

#[allow(dead_code)]
pub struct RawDriveInfo {
    pub device_path: String,
    pub total_bytes: Option<u64>,
    pub is_removable: bool,
    pub bus_type: Option<u32>,
}
