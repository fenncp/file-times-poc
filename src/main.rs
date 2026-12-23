
use std::{
    fs::{File, OpenOptions},
    io::{self, Seek, SeekFrom, Write},
    os::windows::io::AsRawHandle,
    path::Path,
};

use windows_sys::Win32::{
    Foundation::FILETIME,
    Storage::FileSystem::{
        GetFileInformationByHandleEx,
        SetFileTime,
        FILE_BASIC_INFO,
        FileBasicInfo,
    },
};

fn as_filetime(value: i64) -> FILETIME {
    let value = value as u64;

    FILETIME {
        dwLowDateTime: value as u32,
        dwHighDateTime: (value >> 32) as u32,
    }
}

fn filetime_to_unix_seconds(value: i64) -> i64 {
    const WINDOWS_EPOCH_OFFSET: i64 = 116_444_736_000_000_000;
    (value - WINDOWS_EPOCH_OFFSET) / 10_000_000
}

/// Fetch all four timestamps from a file.
fn get_file_times(path: &Path) -> io::Result<FILE_BASIC_INFO> {
    let file = File::open(path)?;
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

    Ok(info)
}

/// Copy file contents and apply source timestamps to destination.
fn copy_file_with_timestamps(
    source: &Path,
    destination: &Path,
) -> io::Result<()> {
    // Fetch source timestamps.
    let source_info = get_file_times(source)?;

    println!("Source Path: {}", source.display());
    println!("\nSource timestamps:");
    print_times(&source_info);
    
    // Read destination timestamps after applying metadata.
    let destination_info = get_file_times(destination)?;

    println!("\nDestination Path: {}", destination.display());
    println!("\nDestination timestamps Before Update:");
    print_times(&destination_info);

    // Copy source contents to destination.
    let mut source_file = File::open(source)?;

    let mut destination_file = OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .open(destination)?;

    io::copy(&mut source_file, &mut destination_file)?;

    destination_file.flush()?;

    // Apply the three timestamps supported by SetFileTime.
    let creation = as_filetime(source_info.CreationTime);
    let access = as_filetime(source_info.LastAccessTime);
    let write = as_filetime(source_info.LastWriteTime);

    let success = unsafe {
        SetFileTime(
            destination_file.as_raw_handle(),
            &creation,
            &access,
            &write,
        )
    };

    if success == 0 {
        return Err(io::Error::last_os_error());
    }

    // Read destination timestamps after applying metadata.
    let destination_info = get_file_times(destination)?;

    println!("\nDestination timestamps After Update:");
    print_times(&destination_info);

    Ok(())
}

fn print_times(info: &FILE_BASIC_INFO) {
    println!("Creation Time:    {}", filetime_to_unix_seconds(info.CreationTime));

    println!("Last Access Time: {}", filetime_to_unix_seconds(info.LastAccessTime));

    println!("Last Write Time:  {}", filetime_to_unix_seconds(info.LastWriteTime));

    println!("Change Time:      {}", filetime_to_unix_seconds(info.ChangeTime));
}

fn main() -> io::Result<()> {
    let source = Path::new(
        r"C:\Users\Administrator\Documents\Work\test.txt"
    );

    let destination = Path::new(
        r"C:\Users\Administrator\Documents\Work\test_copy.txt"
    );

    if !source.exists() {
        return Err(io::Error::new(
            io::ErrorKind::NotFound,
            "Source file does not exist",
        ));
    }

    copy_file_with_timestamps(source, destination)?;

    Ok(())
}
