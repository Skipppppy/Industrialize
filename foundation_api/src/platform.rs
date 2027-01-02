#[cfg(target_os = "windows")]
pub fn library_filename(_name: &str) -> String {
    format!("{_name}.dll")
}

#[cfg(target_os = "linux")]
pub fn library_filename(_name: &str) -> String {
    format!("lib{_name}.so")
}

#[cfg(not(any(target_os = "windows", target_os = "linux")))]
compile_error!("only Windows and Linux are supported");
