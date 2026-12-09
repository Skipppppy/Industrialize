use std::path::Path;

#[cfg(target_os = "windows")]
mod windows;

#[cfg(target_os = "linux")]
mod linux;

pub(crate) fn _start_install(_archive: &Path) -> Result<(), String> {
    #[cfg(target_os = "windows")]
    {
        return windows::_start_install(_archive);
    }

    #[cfg(target_os = "linux")]
    {
        return linux::_start_install(_archive);
    }

    #[allow(unreachable_code)]
    Err("Unsupported operating system".to_string())
}
