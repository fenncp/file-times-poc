mod fs;

#[cfg(windows)]
mod fs_windows;

#[cfg(any(target_os = "linux", target_os = "macos"))]
mod fs_unix;

use std::{io, path::Path};

use crate::fs::{FileSystem, platform_file_system};

fn copy_file_with_timestamps(source: &Path, destination: &Path) -> io::Result<()> {
    let file_system = platform_file_system();
    let source_times = file_system.get_file_times(source)?;

    println!("Source Path: {}", source.display());
    println!("\nSource timestamps:");
    file_system.print_times(&source_times);

    let destination_times = file_system.get_file_times(destination)?;
    println!("\nDestination timestamps before update:");
    file_system.print_times(&destination_times);

    println!("\n\nDestination Path: {}", destination.display());

    file_system.update_file_times(destination, &source_times)?;
    let destination_times = file_system.get_file_times(destination)?;
    println!("\nDestination timestamps after update:");
    file_system.print_times(&destination_times);

    Ok(())
}

fn main() -> io::Result<()> {
    let source = Path::new(r"./data/test.txt");
    let destination = Path::new(r"./data/test_copy.txt");

    if !source.exists() {
        return Err(io::Error::new(
            io::ErrorKind::NotFound,
            "Source file does not exist",
        ));
    }

    copy_file_with_timestamps(source, destination)
}
