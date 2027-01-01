/* Platform-owned window, shell, and drag/drop implementations. */
pub mod clipboard;
pub mod dialogs;
pub mod dragdrop;
pub mod drives;
pub mod files;
pub mod filesystem;
pub mod fonts;
pub mod icons;
pub mod launch;
pub mod path_services;
pub mod portable;
pub mod recycle_bin;
pub mod runtime;
pub mod shell_context_menu;
pub mod shell_new;
pub mod thumbnails;
pub mod window_services;
pub mod windowsoverrides;

use crate::platform::WindowHandle;
use windows::Win32::Foundation::HWND;

pub(crate) fn from_hwnd(hwnd: HWND) -> WindowHandle {
    WindowHandle::from_raw(hwnd.0 as usize)
}

pub(crate) fn as_hwnd(handle: WindowHandle) -> HWND {
    HWND(handle.raw() as *mut std::ffi::c_void)
}
