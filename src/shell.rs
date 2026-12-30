use std::{
    ffi::OsString,
    os::windows::ffi::OsStringExt,
    path::{Path, PathBuf},
};
use windows::{
    Win32::{
        System::Com::CoTaskMemFree,
        UI::{Shell::*, WindowsAndMessaging::SW_SHOWNORMAL},
    },
    core::{GUID, HSTRING, PCWSTR},
};

fn known(id: &GUID) -> Option<PathBuf> {
    known_path(id, KF_FLAG_DEFAULT)
}
pub fn known_path(id: &GUID, flags: KNOWN_FOLDER_FLAG) -> Option<PathBuf> {
    unsafe {
        let text = SHGetKnownFolderPath(id, flags, None).ok()?;
        let path = PathBuf::from(OsString::from_wide(text.as_wide()));
        CoTaskMemFree(Some(text.as_ptr().cast()));
        Some(path)
    }
}
pub fn home() -> PathBuf {
    known(&FOLDERID_Profile)
        .or_else(|| std::env::var_os("USERPROFILE").map(PathBuf::from))
        .unwrap_or_else(|| PathBuf::from(r"C:\"))
}

pub fn open(path: &Path) -> Result<(), String> {
    let file = HSTRING::from(path.as_os_str());
    let result = unsafe {
        ShellExecuteW(
            None,
            PCWSTR::null(),
            &file,
            PCWSTR::null(),
            PCWSTR::null(),
            SW_SHOWNORMAL,
        )
    };
    if result.0 as isize <= 32 {
        Err(format!(
            "Windows couldn’t open this item (error {}).",
            result.0 as isize
        ))
    } else {
        Ok(())
    }
}

pub fn short_name(path: &Path) -> String {
    path.file_name()
        .unwrap_or(path.as_os_str())
        .to_string_lossy()
        .into_owned()
}
pub fn places() -> Vec<(&'static str, PathBuf)> {
    [
        ("Desktop", FOLDERID_Desktop),
        ("Downloads", FOLDERID_Downloads),
        ("Documents", FOLDERID_Documents),
        ("Pictures", FOLDERID_Pictures),
        ("Music", FOLDERID_Music),
        ("Videos", FOLDERID_Videos),
    ]
    .into_iter()
    .filter_map(|(n, id)| known_path(&id, KF_FLAG_DONT_VERIFY).map(|p| (n, p)))
    .collect()
}
