use std::{io, path::Path, time::SystemTime};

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

    let seconds = match value.duration_since(SystemTime::UNIX_EPOCH) {
        Ok(duration) => duration.as_secs() as i128,
        Err(error) => {
            let duration = error.duration();
            -(duration.as_secs() as i128) - i128::from(duration.subsec_nanos() != 0)
        }
    };
    seconds.to_string()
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
