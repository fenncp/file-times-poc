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
        println!("Access time (atime):  {:?}", times.atime);
        println!("Birth time (btime):   {:?}", times.btime);
        println!("Change time (ctime):  {:?}", times.ctime);
        println!("Modify time (mtime):  {:?}", times.mtime);
    }
}


/// Return the filesystem backend for the current platform.
pub fn platform_backend() -> impl FileSystem {
    #[cfg(windows)]
    {
        crate::fs_windows::platform_backend()
    }

    #[cfg(not(windows))]
    {
        UnsupportedBackend
    }
}

#[cfg(not(windows))]
struct UnsupportedBackend;

#[cfg(not(windows))]
impl FileSystem for UnsupportedBackend {
    fn get_file_times(&self, _path: &Path) -> io::Result<FileTimes> {
        Err(io::Error::new(
            io::ErrorKind::Unsupported,
            "file timestamp backend is not implemented for this platform",
        ))
    }

    fn update_file_times(&self, _path: &Path, _times: &FileTimes) -> io::Result<()> {
        Err(io::Error::new(
            io::ErrorKind::Unsupported,
            "file timestamp backend is not implemented for this platform",
        ))
    }
}
