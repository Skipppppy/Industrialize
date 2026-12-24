use crate::mods::discovery::discovered_mod;
use crate::mods::discovery::{discover_mods, mod_discovery_error};
use crate::mods::instance::{mod_instance_error, mod_instance_factory};
use crate::mods::loaded::loaded_mod;
use crate::mods::native::{load_native_mod, native_mod_error};
use crate::mods::registry::{mod_registry, mod_registry_error};
use crate::mods::resolver::{mod_resolution_error, resolve_mods};
use crate::mods::runtime::mod_runtime_id;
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
    rollback_failed {
        cause: Box<mod_loading_error>,
        shutdown_errors: Vec<(mod_runtime_id, native_mod_error)>,
    },
}

fn rollback_loading_error(
    _cause: mod_loading_error,
    _current: Option<&mut loaded_mod>,
    _registry: &mut mod_registry,
) -> mod_loading_error {
    let mut _shutdown_errors = Vec::new();

    if let Some(_loaded_mod) = _current {
        if let Some(_native) = _loaded_mod.native.as_mut() {
            if let Err(_error) = _native.shutdown() {
                _shutdown_errors.push((_loaded_mod.runtime_id, _error));
            }
        }
    }

    _shutdown_errors.extend(_registry.shutdown_all());

    if _shutdown_errors.is_empty() {
        _cause
    } else {
        mod_loading_error::rollback_failed {
            cause: Box::new(_cause),
            shutdown_errors: _shutdown_errors,
        }
    }
}

fn base_mod_is_loadable(_mods: &[discovered_mod], _load_order: &[usize]) -> bool {
    let Some(_base_index) = _mods
        .iter()
        .position(|_mod| _mod.metadata.mod_info.id == "industrialize")
    else {
        return false;
    };

    _load_order.contains(&_base_index)
}

fn load_resolved_mods(
    _mods: &[discovered_mod],
    _load_order: Vec<usize>,
) -> Result<mod_registry, mod_loading_error> {
    let mut _factory = mod_instance_factory::new();
    let mut _registry = mod_registry::new();

    for _index in _load_order {
        let _mod = &_mods[_index];

        let mut _loaded_mod = match if _mod.metadata.mod_info.id == "industrialize" {
            _factory.create_base_instance(_mod)
        } else {
            _factory.create_instance(_mod)
        } {
            Ok(_loaded_mod) => _loaded_mod,
            Err(_error) => {
                return Err(rollback_loading_error(
                    mod_loading_error::instance_creation_failed(_error),
                    None,
                    &mut _registry,
                ));
            }
        };

        if let Some(_native_metadata) = &_loaded_mod.metadata.native {
            let _native_result = load_native_mod(&_loaded_mod.path, &_native_metadata.library);

            match _native_result {
                Ok(_native) => _loaded_mod.native = Some(_native),
                Err(_error) => {
                    return Err(rollback_loading_error(
                        mod_loading_error::native_failed(_error),
                        Some(&mut _loaded_mod),
                        &mut _registry,
                    ));
                }
            }

            let _initialize_result = _loaded_mod.native.as_mut().unwrap().initialize();

            if let Err(_error) = _initialize_result {
                return Err(rollback_loading_error(
                    mod_loading_error::native_failed(_error),
                    Some(&mut _loaded_mod),
                    &mut _registry,
                ));
            }

            let _register_result = _loaded_mod.native.as_mut().unwrap().register();

            if let Err(_error) = _register_result {
                return Err(rollback_loading_error(
                    mod_loading_error::native_failed(_error),
                    Some(&mut _loaded_mod),
                    &mut _registry,
                ));
            }
        }

        if let Err(_error) = _registry.validate_registration(&_loaded_mod) {
            return Err(rollback_loading_error(
                mod_loading_error::registration_failed(_error),
                Some(&mut _loaded_mod),
                &mut _registry,
            ));
        }

        if let Err(_error) = _registry.register(_loaded_mod) {
            return Err(rollback_loading_error(
                mod_loading_error::registration_failed(_error),
                None,
                &mut _registry,
            ));
        }
    }

    Ok(_registry)
}

pub fn load_mods(_mods: &[discovered_mod]) -> Result<mod_registry, mod_loading_error> {
    if !_mods
        .iter()
        .any(|_mod| _mod.metadata.mod_info.id == "industrialize")
    {
        return Err(mod_loading_error::base_mod_missing);
    }

    let _report = resolve_mods(_mods);

    if !base_mod_is_loadable(_mods, &_report.load_order) {
        return Err(mod_loading_error::resolution_failed(_report.errors));
    }

    load_resolved_mods(_mods, _report.load_order)
}

#[allow(non_camel_case_types)]
pub struct mod_loading_report {
    pub registry: mod_registry,
    pub skipped_mods: Vec<mod_discovery_error>,
    pub resolution_errors: Vec<mod_resolution_error>,
}

pub fn discover_and_load_mods(_mods_path: &Path) -> Result<mod_loading_report, mod_loading_error> {
    let _discovery = discover_mods(_mods_path).map_err(mod_loading_error::discovery_failed)?;

    if !_discovery
        .mods
        .iter()
        .any(|_mod| _mod.metadata.mod_info.id == "industrialize")
    {
        return Err(mod_loading_error::base_mod_missing);
    }

    let _resolution = resolve_mods(&_discovery.mods);

    if !base_mod_is_loadable(&_discovery.mods, &_resolution.load_order) {
        return Err(mod_loading_error::resolution_failed(_resolution.errors));
    }

    let _registry = load_resolved_mods(&_discovery.mods, _resolution.load_order)?;

    Ok(mod_loading_report {
        registry: _registry,
        skipped_mods: _discovery.errors,
        resolution_errors: _resolution.errors,
    })
}
