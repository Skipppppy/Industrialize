use crate::mods::discovery::discovered_mod;
use crate::mods::discovery::{discover_mods, mod_discovery_error};
use crate::mods::instance::{mod_instance_error, mod_instance_factory};
use crate::mods::native::{load_native_mod, native_mod_error};
use crate::mods::registry::{mod_registry, mod_registry_error};
use crate::mods::resolver::{mod_resolution_error, resolve_mods};
use std::path::Path;

#[allow(non_camel_case_types)]
#[derive(Debug)]
pub enum mod_loading_error {
    base_mod_missing,
    resolution_failed(Vec<mod_resolution_error>),
    instance_creation_failed(mod_instance_error),
    registration_failed(mod_registry_error),
    discovery_failed(std::io::Error),
    native_failed(native_mod_error),
}

pub fn load_mods(_mods: &[discovered_mod]) -> Result<mod_registry, mod_loading_error> {
    if !_mods
        .iter()
        .any(|_mod| _mod.metadata.mod_info.id == "industrialize")
    {
        return Err(mod_loading_error::base_mod_missing);
    }

    let _report = resolve_mods(_mods);

    if !_report.errors.is_empty() {
        return Err(mod_loading_error::resolution_failed(_report.errors));
    }

    let mut _factory = mod_instance_factory::new();
    let mut _registry = mod_registry::new();

    for _index in _report.load_order {
        let _mod = &_mods[_index];

        let mut _loaded_mod = if _mod.metadata.mod_info.id == "industrialize" {
            _factory.create_base_instance(_mod)
        } else {
            _factory.create_instance(_mod)
        }
        .map_err(mod_loading_error::instance_creation_failed)?;

        if let Some(_native_metadata) = &_loaded_mod.metadata.native {
            let mut _native = load_native_mod(&_loaded_mod.path, &_native_metadata.library)
                .map_err(mod_loading_error::native_failed)?;

            _native
                .initialize()
                .map_err(mod_loading_error::native_failed)?;

            _native
                .register()
                .map_err(mod_loading_error::native_failed)?;

            _loaded_mod.native = Some(_native);
        }

        _registry
            .register(_loaded_mod)
            .map_err(mod_loading_error::registration_failed)?;
    }

    Ok(_registry)
}

#[allow(non_camel_case_types)]
pub struct mod_loading_report {
    pub registry: mod_registry,
    pub skipped_mods: Vec<mod_discovery_error>,
}

pub fn discover_and_load_mods(_mods_path: &Path) -> Result<mod_loading_report, mod_loading_error> {
    let _discovery = discover_mods(_mods_path).map_err(mod_loading_error::discovery_failed)?;

    let _registry = load_mods(&_discovery.mods)?;

    Ok(mod_loading_report {
        registry: _registry,
        skipped_mods: _discovery.errors,
    })
}
