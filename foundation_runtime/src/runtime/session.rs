use crate::mods::loader::{discover_and_load_mods, mod_loading_error};
use crate::mods::native::native_mod_error;
use crate::mods::registry::mod_registry;
use crate::mods::runtime::mod_runtime_id;
use bevy::prelude::Resource;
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
    pub registry: Arc<Mutex<mod_registry>>,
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
pub struct mod_registry_resource {
    pub registry: Arc<Mutex<mod_registry>>,
}

impl game_session {
    pub fn load(_mods_path: &Path) -> Result<Self, foundation_runtime_error> {
        let _report = discover_and_load_mods(_mods_path)
            .map_err(foundation_runtime_error::mod_loading_failed)?;

        let mut _registry = _report.registry;

        let _item_paths = _registry
            .iter_in_load_order()
            .map(|_mod| _mod.path.join("assets").join("data").join("items"))
            .collect::<Vec<_>>();

        let _item_database = match load_item_database_from_paths(&_item_paths) {
            Ok(_database) => _database,
            Err(_error) => {
                _registry.shutdown_all();

                return Err(foundation_runtime_error::item_data_loading_failed(_error));
            }
        };

        Ok(Self {
            registry: Arc::new(Mutex::new(_registry)),
            item_database: _item_database,
            _shutdown: false,
        })
    }

    pub fn shutdown(&mut self) -> Vec<(mod_runtime_id, native_mod_error)> {
        if self._shutdown {
            return Vec::new();
        }

        self._shutdown = true;

        self.registry
            .lock()
            .unwrap_or_else(|_poisoned| _poisoned.into_inner())
            .shutdown_all()
    }
}
