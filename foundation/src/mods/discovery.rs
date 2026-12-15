use std::path::{Path,PathBuf};
use mod_api::metadata::mod_metadata;

pub fn discover_mod_directories(_mods_path: &Path) -> Result<Vec<PathBuf>,std::io::Error> {
    let mut _mod_directories = Vec::new();

    for _entry in std::fs::read_dir(_mods_path)? {
        let _entry = _entry?;

        if _entry.file_type()?.is_dir() {
            _mod_directories.push(_entry.path());
        }
    }

    Ok(_mod_directories)
}

pub fn load_mod_metadata(_mod_path: &Path) -> Result<mod_metadata, Box<dyn std::error::Error>> {
    let _metadata_path = _mod_path.join("mod.toml");
    let _metadata_content = std::fs::read_to_string(_metadata_path)?;
    let _metadata: mod_metadata = toml::from_str(&_metadata_content)?;

    _metadata.validate().map_err(|_error| {
        std::io::Error::new(std::io::ErrorKind::InvalidData,_error)
    })?;

    Ok(_metadata)
}