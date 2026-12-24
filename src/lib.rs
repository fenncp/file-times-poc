pub mod fs;

#[cfg(windows)]
pub mod fs_windows;

#[cfg(any(target_os = "linux", target_os = "macos"))]
pub mod fs_unix;
