use crate::mods::loader::{discover_and_load_mods, mod_loading_error};
use crate::mods::native::native_mod_error;
use crate::mods::runtime::mod_runtime_id;
use crate::mods::storage::mod_storage;
use abi_stable::std_types::RBox;
use bevy::prelude::Resource;
use foundation_api::registry_interface_TO;
use sim::data::items::{item_database, item_load_error, load_item_database_from_paths};
use std::path::Path;
use std::sync::{Arc, Mutex};

#[allow(non_camel_case_types)]
#[derive(Debug)]
pub enum foundation_runtime_error {
    mod_loading_failed(mod_loading_error),
    base_mod_instance_missing,
    item_data_loading_failed(item_load_error),
    session_already_running,
    session_already_initialized,
    runtime_stopped,
}

#[allow(non_camel_case_types)]
pub struct game_session {
    pub storage: Arc<Mutex<mod_storage>>,
    pub registry: registry_interface_TO<'static, RBox<()>>,
    pub item_database: item_database,
    _shutdown: bool,
}

#[allow(non_camel_case_types)]
#[derive(Resource, Clone)]
pub struct foundation_game_data {
    pub items: item_database,
}

#[allow(non_camel_case_types)]
#[derive(Resource, Clone)]
pub struct mod_storage_resource {
    pub storage: Arc<Mutex<mod_storage>>,
}

impl game_session {
    pub fn load(
        _mods_path: &Path,
        mut _registry: registry_interface_TO<'static, RBox<()>>,
    ) -> Result<Self, foundation_runtime_error> {
        let _report = discover_and_load_mods(_mods_path, &mut _registry)
            .map_err(foundation_runtime_error::mod_loading_failed)?;

        let mut _storage = _report.storage;
        let _load_order = _registry.get_load_order();

        let _item_paths = _load_order
            .iter()
            .filter_map(|_runtime_id| {
                _storage
                    .get(mod_runtime_id(*_runtime_id))
                    .map(|_mod| {
                        _mod.path
                            .join("assets")
                            .join("data")
                            .join("items")
                    })
            })
            .collect::<Vec<_>>();

        let _item_database = match load_item_database_from_paths(&_item_paths) {
            Ok(_database) => _database,
            Err(_error) => {
                _storage.shutdown_all();

                let mut _rollback_order = _registry.get_load_order().to_vec();
                _rollback_order.reverse();

                for _runtime_id in _rollback_order {
                    let _ = _registry.unregister(_runtime_id);
                }

                return Err(foundation_runtime_error::item_data_loading_failed(_error));
            }
        };

        Ok(Self {
            storage: Arc::new(Mutex::new(_storage)),
            registry: _registry,
            item_database: _item_database,
            _shutdown: false,
        })
    }

    pub fn shutdown(&mut self) -> Vec<(mod_runtime_id, native_mod_error)> {
        if self._shutdown {
            return Vec::new();
        }

        self._shutdown = true;

        let mut _storage = self.storage
            .lock()
            .unwrap_or_else(|_poisoned| _poisoned.into_inner());

        let _errors = _storage.shutdown_all();

        let mut _load_order = self.registry.get_load_order().to_vec();
        _load_order.reverse();

        for _runtime_id in _load_order {
            let _ = self.registry.unregister(_runtime_id);
        }

        _errors
    }
}
