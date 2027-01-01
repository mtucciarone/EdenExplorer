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

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NewFileTemplatePayload {
    Empty,
    Data(Vec<u8>),
    TemplateFile(PathBuf),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NewFileTemplate {
    pub extension: String,
    pub display_name: String,
    pub payload: NewFileTemplatePayload,
}

impl NewFileTemplate {
    pub fn default_text() -> Self {
        Self {
            extension: ".txt".to_string(),
            display_name: "Text Document".to_string(),
            payload: NewFileTemplatePayload::Empty,
        }
    }

    pub fn menu_label(&self) -> String {
        format!("{} ({})", self.display_name, self.extension)
    }
}

pub fn normalize_file_extension(extension: &str) -> String {
    let trimmed = extension.trim();
    if trimmed.is_empty() || trimmed == "." {
        return ".txt".to_string();
    }
    if trimmed.starts_with('.') {
        trimmed.to_ascii_lowercase()
    } else {
        format!(".{}", trimmed.to_ascii_lowercase())
    }
}

pub fn unique_new_file_path(base_dir: &Path, extension: &str) -> (String, PathBuf) {
    let ext = normalize_file_extension(extension);
    let mut name = format!("New File{ext}");
    let mut counter = 1usize;
    let mut path = base_dir.join(&name);

    while path.exists() {
        counter += 1;
        name = format!("New File ({counter}){ext}");
        path = base_dir.join(&name);
    }

    (name, path)
}

pub fn write_new_file_from_template(
    template: &NewFileTemplate,
    destination: &Path,
) -> std::io::Result<()> {
    match &template.payload {
        NewFileTemplatePayload::Empty => std::fs::write(destination, []),
        NewFileTemplatePayload::Data(bytes) => std::fs::write(destination, bytes),
        NewFileTemplatePayload::TemplateFile(source) => {
            let bytes = std::fs::read(source)?;
            std::fs::write(destination, bytes)
        }
    }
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
