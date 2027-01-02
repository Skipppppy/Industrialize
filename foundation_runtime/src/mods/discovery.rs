use mod_api::metadata::mod_metadata;
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

#[allow(non_camel_case_types)]
pub struct discovered_mod {
    pub path: PathBuf,
    pub metadata: mod_metadata,
}

#[allow(non_camel_case_types)]
pub struct mod_discovery_error {
    pub path: PathBuf,
    pub message: String,
}

#[allow(non_camel_case_types)]
pub struct mod_discovery_report {
    pub mods: Vec<discovered_mod>,
    pub errors: Vec<mod_discovery_error>,
}

pub fn discover_mod_directories(_mods_path: &Path) -> Result<Vec<PathBuf>, std::io::Error> {
    let mut _mod_directories = Vec::new();

    for _entry in std::fs::read_dir(_mods_path)? {
        let _entry = _entry?;

        if _entry.file_type()?.is_dir() {
            _mod_directories.push(_entry.path());
        }
    }

    _mod_directories.sort_by(|_a, _b| _a.file_name().cmp(&_b.file_name()));

    Ok(_mod_directories)
}

pub fn load_mod_metadata(_mod_path: &Path) -> Result<mod_metadata, Box<dyn std::error::Error>> {
    let _metadata_path = _mod_path.join("mod.toml");
    let _metadata_content = std::fs::read_to_string(_metadata_path)?;
    let _metadata: mod_metadata = toml::from_str(&_metadata_content)?;

    _metadata
        .validate()
        .map_err(|_error| std::io::Error::new(std::io::ErrorKind::InvalidData, _error))?;

    Ok(_metadata)
}

pub fn discover_mods(_mods_path: &Path) -> Result<mod_discovery_report, std::io::Error> {
    let _directories = discover_mod_directories(_mods_path)?;
    let mut _report = mod_discovery_report {
        mods: Vec::new(),
        errors: Vec::new(),
    };

    for _path in _directories {
        match load_mod_metadata(&_path) {
            Ok(_metadata) => {
                _report.mods.push(discovered_mod {
                    path: _path,
                    metadata: _metadata,
                });
            }
            Err(_error) => {
                _report.errors.push(mod_discovery_error {
                    path: _path,
                    message: _error.to_string(),
                });
            }
        }
    }

    let mut _id_counts = HashMap::new();

    for _mod in &_report.mods {
        *_id_counts
            .entry(_mod.metadata.mod_info.id.clone())
            .or_insert(0usize) += 1;
    }

    let mut _duplicate_ids = HashSet::new();

    for (_id, _count) in &_id_counts {
        if *_count > 1 {
            _duplicate_ids.insert(_id.clone());
        }
    }

    let mut _valid_mods = Vec::new();

    for _mod in _report.mods.drain(..) {
        let _id = _mod.metadata.mod_info.id.clone();

        if _duplicate_ids.contains(&_id) {
            _report.errors.push(mod_discovery_error {
                path: _mod.path,
                message: format!("duplicate mod id: {}", _id),
            });
        } else {
            _valid_mods.push(_mod);
        }
    }

    _valid_mods.sort_by(|_a, _b| {
        let _a_is_base = _a.metadata.mod_info.id == "industrialize";
        let _b_is_base = _b.metadata.mod_info.id == "industrialize";

        (!_a_is_base, &_a.metadata.mod_info.id).cmp(&(!_b_is_base, &_b.metadata.mod_info.id))
    });

    _report.errors.sort_by(|_a, _b| _a.path.cmp(&_b.path));

    _report.mods = _valid_mods;

    Ok(_report)
}
