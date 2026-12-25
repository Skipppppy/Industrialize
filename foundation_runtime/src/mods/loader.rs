use crate::mods::discovery::discovered_mod;
use crate::mods::discovery::{discover_mods, mod_discovery_error};
use crate::mods::instance::{mod_instance_error, mod_instance_factory};
use crate::mods::loaded::loaded_mod;
use crate::mods::native::{load_native_mod, native_mod_error};
use crate::mods::runtime::mod_runtime_id;
use crate::mods::storage::mod_storage;
use abi_stable::std_types::{RBox, RResult, RString};
use foundation_api::registry_interface_TO;
use std::path::Path;

#[allow(non_camel_case_types)]
#[derive(Debug)]
pub enum mod_loading_error {
    base_mod_missing,
    resolution_failed(Vec<crate::mods::resolver::mod_resolution_error>),
    instance_creation_failed(mod_instance_error),
    registration_failed(String),
    discovery_failed(std::io::Error),
    native_failed(native_mod_error),
    rollback_failed {
        cause: Box<mod_loading_error>,
        shutdown_errors: Vec<(mod_runtime_id, native_mod_error)>,
        registry_errors: Vec<String>,
    },
}

fn rollback_loading_error(
    _cause: mod_loading_error,
    _current: Option<&mut loaded_mod>,
    _storage: &mut mod_storage,
    _registry: &mut registry_interface_TO<'static, RBox<()>>,
) -> mod_loading_error {
    let mut _shutdown_errors = Vec::new();
    let mut _registry_errors = Vec::new();

    if let Some(_loaded_mod) = _current {
        if let Some(_native) = _loaded_mod.native.as_mut() {
            if let Err(_error) = _native.shutdown() {
                _shutdown_errors.push((_loaded_mod.runtime_id, _error));
            }
        }
    }

    _shutdown_errors.extend(_storage.shutdown_all());

    let mut _load_order = _registry.get_load_order().to_vec();
    _load_order.reverse();

    for _runtime_id in _load_order {
        if let RResult::RErr(_error) = _registry.unregister(_runtime_id) {
            _registry_errors.push(_error._message.to_string());
        }
    }

    if _shutdown_errors.is_empty() && _registry_errors.is_empty() {
        _cause
    } else {
        mod_loading_error::rollback_failed {
            cause: Box::new(_cause),
            shutdown_errors: _shutdown_errors,
            registry_errors: _registry_errors,
        }
    }
}

fn base_mod_is_loadable(
    _mods: &[discovered_mod],
    _load_order: &[usize],
) -> bool {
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
    _registry: &mut registry_interface_TO<'static, RBox<()>>,
) -> Result<mod_storage, mod_loading_error> {
    let mut _factory = mod_instance_factory::new();
    let mut _storage = mod_storage::new();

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
                    &mut _storage,
                    _registry,
                ));
            }
        };

        if let Some(_native_metadata) = &_loaded_mod.metadata.native {
            match load_native_mod(&_loaded_mod.path, &_native_metadata.library) {
                Ok(_native) => _loaded_mod.native = Some(_native),
                Err(_error) => {
                    return Err(rollback_loading_error(
                        mod_loading_error::native_failed(_error),
                        Some(&mut _loaded_mod),
                        &mut _storage,
                        _registry,
                    ));
                }
            }

            if let Err(_error) = _loaded_mod.native.as_mut().unwrap().initialize() {
                return Err(rollback_loading_error(
                    mod_loading_error::native_failed(_error),
                    Some(&mut _loaded_mod),
                    &mut _storage,
                    _registry,
                ));
            }

            if let Err(_error) = _loaded_mod.native.as_mut().unwrap().register() {
                return Err(rollback_loading_error(
                    mod_loading_error::native_failed(_error),
                    Some(&mut _loaded_mod),
                    &mut _storage,
                    _registry,
                ));
            }
        }

        let _runtime_id = _loaded_mod.runtime_id.0;
        let _manifest_id = RString::from(_loaded_mod.metadata.mod_info.id.clone());
        let _namespace = RString::from(_loaded_mod.command_namespace.clone());

        if let RResult::RErr(_error) = _registry.register(
            _runtime_id,
            _manifest_id,
            _namespace,
        ) {
            return Err(rollback_loading_error(
                mod_loading_error::registration_failed(_error._message.to_string()),
                Some(&mut _loaded_mod),
                &mut _storage,
                _registry,
            ));
        }

        _storage.insert(_loaded_mod);
    }

    Ok(_storage)
}

pub fn discover_and_load_mods(
    _mods_path: &Path,
    _registry: &mut registry_interface_TO<'static, RBox<()>>,
) -> Result<mod_loading_report, mod_loading_error> {
    let _discovery = discover_mods(_mods_path)
        .map_err(mod_loading_error::discovery_failed)?;

    if !_discovery
        .mods
        .iter()
        .any(|_mod| _mod.metadata.mod_info.id == "industrialize")
    {
        return Err(mod_loading_error::base_mod_missing);
    }

    let _resolution = crate::mods::resolver::resolve_mods(&_discovery.mods);

    if !base_mod_is_loadable(&_discovery.mods, &_resolution.load_order) {
        return Err(mod_loading_error::resolution_failed(_resolution.errors));
    }

    let _storage = load_resolved_mods(
        &_discovery.mods,
        _resolution.load_order,
        _registry,
    )?;

    Ok(mod_loading_report {
        storage: _storage,
        skipped_mods: _discovery.errors,
        resolution_errors: _resolution.errors,
    })
}

#[allow(non_camel_case_types)]
pub struct mod_loading_report {
    pub storage: mod_storage,
    pub skipped_mods: Vec<mod_discovery_error>,
    pub resolution_errors: Vec<crate::mods::resolver::mod_resolution_error>,
}
