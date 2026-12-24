use std::{
    io,
    path::Path,
    time::{SystemTime, UNIX_EPOCH},
};

/// Access, birth, metadata-change, and data-modification timestamps.
/// `None` means unavailable when reading and unchanged when updating.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FileTimes {
    pub atime: Option<SystemTime>,
    pub btime: Option<SystemTime>,
    pub ctime: Option<SystemTime>,
    pub mtime: Option<SystemTime>,
}

/// Platform-specific operations for reading and updating file timestamps.
pub trait FileSystem {
    fn get_file_times(&self, path: &Path) -> io::Result<FileTimes>;
    fn update_file_times(&self, path: &Path, times: &FileTimes) -> io::Result<()>;

    fn print_times(&self, times: &FileTimes) {
        println!("Access time (atime):  {}", format_time(times.atime));
        println!("Birth time (btime):   {}", format_time(times.btime));
        println!("Change time (ctime):  {}", format_time(times.ctime));
        println!("Modify time (mtime):  {}", format_time(times.mtime));
    }
}

fn format_time(value: Option<SystemTime>) -> String {
    let Some(value) = value else {
        return "unavailable".to_owned();
    };

    let unix_seconds = match value.duration_since(UNIX_EPOCH) {
        Ok(duration) => i128::from(duration.as_secs()),
        Err(error) => -i128::from(error.duration().as_secs()) - 1,
    };
    let Ok(unix_seconds) = libc::time_t::try_from(unix_seconds) else {
        return "unavailable".to_owned();
    };
    let Some(local) = local_time(unix_seconds) else {
        return "unavailable".to_owned();
    };

    format!(
        "{:04}-{:02}-{:02} {:02}:{:02}:{:02} local",
        local.tm_year + 1900,
        local.tm_mon + 1,
        local.tm_mday,
        local.tm_hour,
        local.tm_min,
        local.tm_sec,
    )
}

#[cfg(unix)]
fn local_time(seconds: libc::time_t) -> Option<libc::tm> {
    let mut result = unsafe { std::mem::zeroed::<libc::tm>() };
    let converted = unsafe { libc::localtime_r(&seconds, &mut result) };
    (!converted.is_null()).then_some(result)
}

#[cfg(windows)]
fn local_time(seconds: libc::time_t) -> Option<libc::tm> {
    let mut result = unsafe { std::mem::zeroed::<libc::tm>() };
    let status = unsafe { libc::localtime_s(&mut result, &seconds) };
    (status == 0).then_some(result)
}

#[cfg(not(any(unix, windows)))]
fn local_time(_seconds: libc::time_t) -> Option<libc::tm> {
    None
}

/// Return the filesystem implementation for the current platform.
pub fn platform_file_system() -> impl FileSystem {
    #[cfg(windows)]
    {
        crate::fs_windows::platform_file_system()
    }

    #[cfg(unix)]
    {
        crate::fs_unix::platform_file_system()
    }

    #[cfg(not(any(windows, unix)))]
    {
        UnsupportedFileSystem
    }
}

#[cfg(not(any(windows, unix)))]
struct UnsupportedFileSystem;

#[cfg(not(any(windows, unix)))]
impl FileSystem for UnsupportedFileSystem {
    fn get_file_times(&self, _path: &Path) -> io::Result<FileTimes> {
        Err(io::Error::new(
            io::ErrorKind::Unsupported,
            "file timestamp operations are not implemented for this platform",
        ))
    }

    fn update_file_times(&self, _path: &Path, _times: &FileTimes) -> io::Result<()> {
        Err(io::Error::new(
            io::ErrorKind::Unsupported,
            "file timestamp operations are not implemented for this platform",
        ))
    }
}
