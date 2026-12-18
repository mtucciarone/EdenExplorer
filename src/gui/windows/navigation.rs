use crate::gui::windows::structs::Navigation;
use crate::platform::path_service;
use std::path::PathBuf;

impl Navigation {
    pub fn new(start: PathBuf) -> Self {
        Self {
            current: start,
            back: Vec::new(),
            forward: Vec::new(),
        }
    }

    pub fn go_to(&mut self, path: PathBuf) {
        let target = if path.as_os_str().is_empty() {
            path_service().my_pc_path()
        } else if is_bare_drive_path(&path) {
            // On Windows, `C:` is drive-relative and resolves against the
            // process working directory. Normalize it to the drive root.
            PathBuf::from(format!("{}\\", path.to_string_lossy()))
        } else {
            path
        };

        if self.current != target {
            self.back.push(self.current.clone());
            self.current = target;
            self.forward.clear();
        }
    }

    pub fn is_recycle_bin(&self) -> bool {
        path_service().is_recycle_bin(&self.current)
    }

    // Get the parent directory of the current path
    pub fn get_parent(&self) -> Option<PathBuf> {
        if path_service().is_my_pc(&self.current) {
            return None;
        }

        if self.is_recycle_bin() {
            return None;
        }

        if let Some(parent) = self.current.parent() {
            if parent.as_os_str().is_empty() {
                Some(path_service().my_pc_path())
            } else {
                Some(parent.to_path_buf())
            }
        } else {
            // Drive root (e.g., "C:\\") has no parent in PathBuf.
            Some(path_service().my_pc_path())
        }
    }

    pub fn go_back(&mut self) {
        if let Some(prev) = self.back.pop() {
            self.forward.push(self.current.clone());
            self.current = prev;
        }
    }

    pub fn go_forward(&mut self) {
        if let Some(next) = self.forward.pop() {
            self.back.push(self.current.clone());
            self.current = next;
        }
    }

    pub fn go_up(&mut self) {
        // Prevent breaking virtual root
        if path_service().is_my_pc(&self.current) {
            return;
        }

        if self.is_recycle_bin() {
            return;
        }

        if self.current.as_os_str().is_empty() || !self.current.is_absolute() {
            self.go_to(path_service().my_pc_path());
            return;
        }

        if let Some(parent) = self.current.parent() {
            if parent.as_os_str().is_empty() {
                self.go_to(path_service().my_pc_path());
            } else {
                self.go_to(parent.to_path_buf());
            }
        } else {
            // Drive root (e.g., "C:\\") has no parent in PathBuf.
            self.go_to(path_service().my_pc_path());
        }
    }

    // Helper: are we at virtual root?
    pub fn is_root(&self) -> bool {
        path_service().is_my_pc(&self.current)
    }

    pub fn can_go_back(&self) -> bool {
        !self.back.is_empty()
    }

    pub fn can_go_forward(&self) -> bool {
        !self.forward.is_empty()
    }
}

fn is_bare_drive_path(path: &std::path::Path) -> bool {
    let text = path.to_string_lossy();
    text.len() == 2 && text.as_bytes()[1] == b':'
}
