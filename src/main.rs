
use std::fs::File;
use std::io;
use std::os::windows::io::AsRawHandle;
use std::path::Path;

use windows::Win32::Foundation::HANDLE;
use windows::Win32::Storage::FileSystem::{
    GetFileInformationByHandleEx,
    FILE_BASIC_INFO,
    FileBasicInfo,
};

const WINDOWS_EPOCH_OFFSET: i64 = 116_444_736_000_000_000;

fn filetime_to_unix_seconds(filetime: i64) -> i64 {
    (filetime - WINDOWS_EPOCH_OFFSET) / 10_000_000
}

fn get_file_times(path: &Path) -> io::Result<()> {
    let file = File::open(path)?;

    let handle = HANDLE(file.as_raw_handle() as *mut _);
    let mut info = FILE_BASIC_INFO::default();

    unsafe {
        GetFileInformationByHandleEx(
            handle,
            FileBasicInfo,
            &mut info as *mut _ as *mut _,
            std::mem::size_of::<FILE_BASIC_INFO>() as u32,
        )
        .map_err(io::Error::other)?;
    }

    println!("\nFile: {}", path.display());

    println!("Creation Time:       {}",filetime_to_unix_seconds(info.CreationTime));

    println!("Last Access Time:    {}",filetime_to_unix_seconds(info.LastAccessTime));

    println!("Last Write Time:     {}",filetime_to_unix_seconds(info.LastWriteTime));

    println!("Change Time (ctime): {}",filetime_to_unix_seconds(info.ChangeTime));

    Ok(())
}

fn main() -> io::Result<()> {
    let path = Path::new(r"C:\Users\Administrator\Documents\Work\test.txt");

    if !path.exists() {
        return Err(io::Error::new(
            io::ErrorKind::NotFound,
            "File does not exist",
        ));
    }

    get_file_times(path)?;

    Ok(())
}
