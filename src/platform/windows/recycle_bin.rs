use crate::core::fs::DateStyle;
use crate::platform::windows::filesystem::get_shell_item_metadata;
use std::path::PathBuf;
use windows::Win32::System::Com::CoTaskMemFree;
use windows::Win32::System::SystemServices::{SFGAO_FOLDER, SFGAO_HIDDEN};
use windows::Win32::UI::Shell::{
    BHID_EnumItems, FOLDERID_RecycleBinFolder, IEnumShellItems, ILFree, ILGetSize, IShellItem,
    SHCreateItemFromIDList, SHGetIDListFromObject, SHGetKnownFolderIDList,
    SIGDN_DESKTOPABSOLUTEPARSING, SIGDN_FILESYSPATH, SIGDN_NORMALDISPLAY,
};

pub struct RecycleBinItem {
    pub display_name: String,
    pub path: PathBuf,
    pub is_dir: bool,
    pub is_hidden: bool,
    pub recycle_bin_pidl: Option<Vec<u8>>,
    pub metadata: (
        Option<u64>,
        Option<String>,
        Option<String>,
        Option<String>,
        Option<i64>,
        Option<i64>,
        Option<i64>,
        Option<String>,
        Option<String>,
    ),
}

pub fn enumerate(
    date_style: DateStyle,
    time_format_24h: bool,
) -> Result<Vec<RecycleBinItem>, String> {
    unsafe {
        let recycle_pidl = SHGetKnownFolderIDList(&FOLDERID_RecycleBinFolder, 0, None)
            .map_err(|err| format!("Failed to resolve Recycle Bin: {err:?}"))?;
        let recycle_item: IShellItem = SHCreateItemFromIDList(recycle_pidl).map_err(|err| {
            CoTaskMemFree(Some(recycle_pidl as _));
            format!("Failed to open Recycle Bin shell item: {err:?}")
        })?;
        let enum_items: IEnumShellItems = recycle_item
            .BindToHandler(None, &BHID_EnumItems)
            .map_err(|err| {
                CoTaskMemFree(Some(recycle_pidl as _));
                format!("Failed to enumerate Recycle Bin items: {err:?}")
            })?;

        let mut items = Vec::new();
        loop {
            let mut fetched_items: [Option<IShellItem>; 1] = [None];
            if let Err(err) = enum_items.Next(&mut fetched_items, None) {
                eprintln!("Failed to read Recycle Bin item: {err:?}");
                break;
            }
            let Some(item) = fetched_items[0].take() else {
                break;
            };

            let recycle_bin_pidl = SHGetIDListFromObject(&item).ok().map(|pidl| {
                let pidl_size = ILGetSize(Some(pidl as _)) as usize;
                let mut bytes = vec![0u8; pidl_size];
                std::ptr::copy_nonoverlapping(pidl as *const u8, bytes.as_mut_ptr(), pidl_size);
                ILFree(Some(pidl as _));
                bytes
            });

            let display_name = item
                .GetDisplayName(SIGDN_NORMALDISPLAY)
                .ok()
                .and_then(|name| {
                    let text = pwstr_to_string(name);
                    CoTaskMemFree(Some(name.0 as _));
                    (!text.is_empty()).then_some(text)
                })
                .unwrap_or_else(|| "Unknown".to_string());

            let path = item
                .GetDisplayName(SIGDN_DESKTOPABSOLUTEPARSING)
                .or_else(|_| item.GetDisplayName(SIGDN_FILESYSPATH))
                .ok()
                .map(|name| {
                    let text = pwstr_to_string(name);
                    CoTaskMemFree(Some(name.0 as _));
                    text
                });
            let Some(path) = path.filter(|path| !path.is_empty()).map(PathBuf::from) else {
                continue;
            };

            let attrs = item.GetAttributes(SFGAO_FOLDER | SFGAO_HIDDEN).ok();
            let is_dir = attrs.is_some_and(|flags| flags.contains(SFGAO_FOLDER));
            let is_hidden = attrs.is_some_and(|flags| flags.contains(SFGAO_HIDDEN));

            items.push(RecycleBinItem {
                display_name,
                path,
                is_dir,
                is_hidden,
                recycle_bin_pidl,
                metadata: get_shell_item_metadata(&item, date_style, time_format_24h),
            });
        }

        CoTaskMemFree(Some(recycle_pidl as _));
        Ok(items)
    }
}

unsafe fn pwstr_to_string(pw: windows::core::PWSTR) -> String {
    if pw.0.is_null() {
        return String::new();
    }
    let mut len = 0usize;
    let mut ptr = pw.0;
    while !ptr.is_null() && unsafe { *ptr } != 0 {
        len += 1;
        ptr = unsafe { ptr.add(1) };
    }
    String::from_utf16_lossy(unsafe { std::slice::from_raw_parts(pw.0, len) })
}
