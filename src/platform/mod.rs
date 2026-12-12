#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct WindowHandle(usize);

impl WindowHandle {
    pub(crate) const fn from_raw(raw: usize) -> Self {
        Self(raw)
    }

    pub(crate) const fn raw(self) -> usize {
        self.0
    }
}

#[cfg(windows)]
pub mod windows;

#[cfg(windows)]
pub fn gui_platform_services() -> std::sync::Arc<dyn crate::gui::services::GuiPlatformServices> {
    std::sync::Arc::new(windows::window_services::WindowsGuiPlatformServices)
}

#[cfg(windows)]
pub fn path_service() -> &'static dyn crate::core::platform_services::PlatformPathService {
    windows::path_services::WINDOWS_PATH_SERVICE
}
