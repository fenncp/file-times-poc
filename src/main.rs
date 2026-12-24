use std::{fs, io, path::Path};

use file_windows_poc::fs::{platform_backend, FileSystem};

fn copy_file_with_timestamps(source: &Path, destination: &Path) -> io::Result<()> {
    let backend = platform_backend();
    let source_times = backend.get_file_times(source)?;

    println!("Source Path: {}", source.display());
    println!("Source timestamps:");
    backend.print_times(&source_times);

    fs::copy(source, destination)?;
    backend.update_file_times(destination, &source_times)?;

    let destination_times = backend.get_file_times(destination)?;
    println!("\nDestination Path: {}", destination.display());
    println!("Destination timestamps after update:");
    backend.print_times(&destination_times);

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
