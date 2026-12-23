use std::io;
use std::os::windows::ffi::OsStrExt;
use std::path::Path;

use windows::Win32::Storage::FileSystem::{
    CreateFileW, GetFileInformationByHandleEx,
    FileBasicInfo, FILE_BASIC_INFO,
    FILE_SHARE_DELETE, FILE_SHARE_READ, FILE_SHARE_WRITE,
    OPEN_EXISTING,
};
use windows::Win32::Foundation::{FILE_FLAG_BACKUP_SEMANTICS, HANDLE};

fn get_change_time(path: &Path) -> io::Result<i64> {
    let wide: Vec<u16> = path
        .as_os_str()
        .encode_wide()
        .chain(Some(0))
        .collect();

    unsafe {
        let handle = CreateFileW(
            windows::core::PCWSTR(wide.as_ptr()),
            0,
            FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE,
            None,
            OPEN_EXISTING,
            FILE_FLAG_BACKUP_SEMANTICS,
            None,
        )
        .map_err(io::Error::other)?;

        let mut info = FILE_BASIC_INFO::default();

        let result = GetFileInformationByHandleEx(
            handle,
            FileBasicInfo,
            &mut info as *mut _ as *mut _,
            std::mem::size_of::<FILE_BASIC_INFO>() as u32,
        );

        let _ = windows::Win32::Foundation::CloseHandle(handle);

        result.map_err(io::Error::other)?;

        Ok(info.ChangeTime)
    }
}