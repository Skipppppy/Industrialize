use crate::mods::loaded::loaded_mod;
use crate::mods::native::native_mod_error;
use crate::mods::runtime::mod_runtime_id;
use std::collections::HashMap;

#[allow(non_camel_case_types)]
pub struct mod_storage {
    _mods: HashMap<mod_runtime_id, loaded_mod>,
    _load_order: Vec<mod_runtime_id>,
}

impl mod_storage {
    pub fn new() -> Self {
        Self {
            _mods: HashMap::new(),
            _load_order: Vec::new(),
        }
    }

    pub fn insert(&mut self, _mod: loaded_mod) {
        let _runtime_id = _mod.runtime_id;

        self._mods.insert(_runtime_id, _mod);
        self._load_order.push(_runtime_id);
    }

    pub fn remove(&mut self, _runtime_id: mod_runtime_id) -> Option<loaded_mod> {
        let _mod = self._mods.remove(&_runtime_id)?;

        self._load_order.retain(|_id| *_id != _runtime_id);

        Some(_mod)
    }

    pub fn get(&self, _runtime_id: mod_runtime_id) -> Option<&loaded_mod> {
        self._mods.get(&_runtime_id)
    }

    pub fn get_mut(&mut self, _runtime_id: mod_runtime_id) -> Option<&mut loaded_mod> {
        self._mods.get_mut(&_runtime_id)
    }

    pub fn len(&self) -> usize {
        self._mods.len()
    }

    pub fn is_empty(&self) -> bool {
        self._mods.is_empty()
    }

    pub fn iter_in_load_order(&self) -> impl Iterator<Item = &loaded_mod> {
        self._load_order
            .iter()
            .filter_map(|_runtime_id| self._mods.get(_runtime_id))
    }

    pub fn runtime_ids_in_load_order(&self) -> Vec<mod_runtime_id> {
        self._load_order.clone()
    }

    pub fn shutdown_order(&self) -> Vec<mod_runtime_id> {
        self._load_order.iter().rev().copied().collect()
    }

    pub fn shutdown_all(&mut self) -> Vec<(mod_runtime_id, native_mod_error)> {
        let _shutdown_order = self.shutdown_order();
        let mut _errors = Vec::new();

        for _runtime_id in _shutdown_order {
            if let Some(_mod) = self._mods.get_mut(&_runtime_id) {
                if let Some(_native) = _mod.native.as_mut() {
                    if let Err(_error) = _native.shutdown() {
                        _errors.push((_runtime_id, _error));
                    }
                }
            }
        }

        _errors
    }
}
