use std::{
    io,
    path::Path,
    time::{SystemTime, UNIX_EPOCH},
};

/// Timestamp field mappings:
///
/// ```text
/// Field  Windows FILE_BASIC_INFO  Unix stat
/// atime  LastAccessTime           st_atime
/// btime  CreationTime             Linux: statx btime; macOS: st_birthtime
/// ctime  ChangeTime               st_ctime
/// mtime  LastWriteTime            st_mtime
/// ```
///
/// Unix birth time may be unavailable.
///
/// io-fs `metaio` mappings:
/// ```text
/// Field  Windows          Unix
/// atime  LastAccessTime   st_atime
/// btime  Not read         Not read
/// ctime  CreationTime     st_ctime
/// mtime  LastWriteTime    st_mtime
/// ```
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
    let ist_seconds = unix_seconds + 5 * 60 * 60 + 30 * 60;
    let days = ist_seconds.div_euclid(86_400);
    let seconds_in_day = ist_seconds.rem_euclid(86_400);

    // Convert days since 1970-01-01 to a Gregorian calendar date.
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let day_of_era = z - era * 146_097;
    let year_of_era =
        (day_of_era - day_of_era / 1_460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let mut year = year_of_era + era * 400;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let month_prime = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * month_prime + 2) / 5 + 1;
    let month = month_prime + if month_prime < 10 { 3 } else { -9 };
    year += i128::from(month <= 2);

    let hour = seconds_in_day / 3_600;
    let minute = (seconds_in_day % 3_600) / 60;
    let second = seconds_in_day % 60;
    format!("{year:04}-{month:02}-{day:02} {hour:02}:{minute:02}:{second:02} IST")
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
