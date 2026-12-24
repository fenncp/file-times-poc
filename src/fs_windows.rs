use std::{
    fs::OpenOptions,
    io,
    os::windows::io::AsRawHandle,
    path::Path,
    time::{Duration, SystemTime, UNIX_EPOCH},
};

use windows_sys::Win32::Storage::FileSystem::{
    FILE_BASIC_INFO, FileBasicInfo, GetFileInformationByHandleEx, SetFileInformationByHandle,
};

use crate::fs::{FileTimes, FileSystem};

const WINDOWS_EPOCH_OFFSET_100NS: i128 = 116_444_736_000_000_000;
const HUNDRED_NS_PER_SECOND: i128 = 10_000_000;

#[derive(Debug, Default, Clone, Copy)]
pub struct FsWindows;

impl FileSystem for FsWindows {
    fn get_file_times(&self, path: &Path) -> io::Result<FileTimes> {
        let file = OpenOptions::new().read(true).open(path)?;
        let mut info = FILE_BASIC_INFO::default();
        let success = unsafe {
            GetFileInformationByHandleEx(
                file.as_raw_handle(),
                FileBasicInfo,
                &mut info as *mut FILE_BASIC_INFO as *mut _,
                std::mem::size_of::<FILE_BASIC_INFO>() as u32,
            )
        };
        if success == 0 {
            return Err(io::Error::last_os_error());
        }
        Ok(FileTimes {
            atime: from_windows_time(info.LastAccessTime),
            btime: from_windows_time(info.CreationTime),
            ctime: from_windows_time(info.ChangeTime),
            mtime: from_windows_time(info.LastWriteTime),
        })
    }

    fn update_file_times(&self, path: &Path, times: &FileTimes) -> io::Result<()> {
        let file = OpenOptions::new().write(true).open(path)?;
        let info = FILE_BASIC_INFO {
            LastAccessTime: to_filetime(times.atime)?,
            CreationTime: to_filetime(times.btime)?,
            ChangeTime: to_filetime(times.ctime)?,
            LastWriteTime: to_filetime(times.mtime)?,
            FileAttributes: 0,
        };
        let success = unsafe {
            SetFileInformationByHandle(
                file.as_raw_handle(),
                FileBasicInfo,
                &info as *const FILE_BASIC_INFO as *const _,
                std::mem::size_of::<FILE_BASIC_INFO>() as u32,
            )
        };
        if success == 0 {
            return Err(io::Error::last_os_error());
        }
        Ok(())
    }
}

fn from_windows_time(value: i64) -> Option<std::time::SystemTime> {
    if value == 0 {
        return None;
    }
    let unix_100ns = i128::from(value) - WINDOWS_EPOCH_OFFSET_100NS;
    if unix_100ns >= 0 {
        UNIX_EPOCH.checked_add(duration_from_100ns(unix_100ns))
    } else {
        UNIX_EPOCH.checked_sub(duration_from_100ns(-unix_100ns))
    }
}

fn duration_from_100ns(value: i128) -> Duration {
    let value = value as u128;
    Duration::new(
        (value / HUNDRED_NS_PER_SECOND as u128) as u64,
        ((value % HUNDRED_NS_PER_SECOND as u128) * 100) as u32,
    )
}

fn to_filetime(value: Option<SystemTime>) -> io::Result<i64> {
    let Some(value) = value else {
        return Ok(0);
    };

    let unix_100ns = match value.duration_since(UNIX_EPOCH) {
        Ok(duration) => {
            i128::from(duration.as_secs()) * HUNDRED_NS_PER_SECOND
                + i128::from(duration.subsec_nanos() / 100)
        }
        Err(error) => {
            -(i128::from(error.duration().as_secs()) * HUNDRED_NS_PER_SECOND
                + i128::from(error.duration().subsec_nanos() / 100))
        }
    };
    let ticks = unix_100ns + WINDOWS_EPOCH_OFFSET_100NS;

    i64::try_from(ticks).map_err(|_| {
        io::Error::new(
            io::ErrorKind::InvalidInput,
            "timestamp is outside the Windows FILE_BASIC_INFO range",
        )
    })
}

/// Return the Windows filesystem backend through the shared trait.
pub fn platform_backend() -> impl FileSystem {
    FsWindows
}
