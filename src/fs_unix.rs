use std::{
    ffi::CString,
    io,
    os::unix::ffi::OsStrExt,
    path::Path,
    time::{Duration, SystemTime, UNIX_EPOCH},
};

use crate::fs::{FileSystem, FileTimes};

#[derive(Debug, Default, Clone, Copy)]
pub struct FsUnix;

impl FileSystem for FsUnix {
    fn get_file_times(&self, path: &Path) -> io::Result<FileTimes> {
        let path = path_cstring(path)?;
        let mut info = unsafe { std::mem::zeroed::<libc::stat>() };
        if unsafe { libc::stat(path.as_ptr(), &mut info) } != 0 {
            return Err(io::Error::last_os_error());
        }

        let (atime, ctime, mtime) = (
            system_time(info.st_atime),
            system_time(info.st_ctime),
            system_time(info.st_mtime),
        );

        #[cfg(target_os = "linux")]
        let btime = linux_birth_time(&path);
        #[cfg(target_os = "macos")]
        let btime = system_time(info.st_birthtime);

        Ok(FileTimes {
            atime,
            btime,
            ctime,
            mtime,
        })
    }

    fn update_file_times(&self, path: &Path, times: &FileTimes) -> io::Result<()> {
        let path = path_cstring(path)?;
        let values = [to_timespec(times.atime)?, to_timespec(times.mtime)?];
        if unsafe { libc::utimensat(libc::AT_FDCWD, path.as_ptr(), values.as_ptr(), 0) } != 0 {
            return Err(io::Error::last_os_error());
        }
        // POSIX does not allow callers to set birth time or change time. The OS updates ctime.
        Ok(())
    }
}

pub fn platform_file_system() -> impl FileSystem {
    FsUnix
}

fn path_cstring(path: &Path) -> io::Result<CString> {
    CString::new(path.as_os_str().as_bytes())
        .map_err(|_| io::Error::new(io::ErrorKind::InvalidInput, "path contains a NUL byte"))
}

fn system_time(seconds: i64) -> Option<SystemTime> {
    let seconds = u64::try_from(seconds).ok()?;
    UNIX_EPOCH.checked_add(Duration::from_secs(seconds))
}

fn to_timespec(value: Option<SystemTime>) -> io::Result<libc::timespec> {
    let Some(value) = value else {
        return Ok(libc::timespec {
            tv_sec: 0,
            tv_nsec: libc::UTIME_OMIT,
        });
    };

    let duration = value.duration_since(UNIX_EPOCH).map_err(|_| {
        io::Error::new(
            io::ErrorKind::InvalidInput,
            "timestamps before the Unix epoch are not supported",
        )
    })?;
    let tv_sec = libc::time_t::try_from(duration.as_secs())
        .map_err(|_| io::Error::new(io::ErrorKind::InvalidInput, "timestamp is out of range"))?;
    Ok(libc::timespec { tv_sec, tv_nsec: 0 })
}

#[cfg(target_os = "linux")]
fn linux_birth_time(path: &CString) -> Option<SystemTime> {
    let mut info = unsafe { std::mem::zeroed::<libc::statx>() };
    let result = unsafe {
        libc::statx(
            libc::AT_FDCWD,
            path.as_ptr(),
            0,
            libc::STATX_BTIME,
            &mut info,
        )
    };
    if result != 0 || info.stx_mask & libc::STATX_BTIME == 0 {
        return None;
    }
    system_time(info.stx_btime.tv_sec)
}
