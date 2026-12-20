use crate::mods::loaded::loaded_mod;
use crate::mods::runtime::mod_runtime_id;
use std::collections::HashMap;

#[allow(non_camel_case_types)]
pub enum mod_registry_error {
    duplicate_runtime_id,
    duplicate_command_namespace,
}

#[allow(non_camel_case_types)]
pub struct mod_registry {
    _mods: HashMap<mod_runtime_id, loaded_mod>,
    _namespaces: HashMap<String, mod_runtime_id>,
}

impl mod_registry {
    pub fn new() -> Self {
        Self {
            _mods: HashMap::new(),
            _namespaces: HashMap::new(),
        }
    }

    pub fn register(&mut self, _mod: loaded_mod) -> Result<(), mod_registry_error> {
        if self._mods.contains_key(&_mod.runtime_id) {
            return Err(mod_registry_error::duplicate_runtime_id);
        }

        if self._namespaces.contains_key(&_mod.command_namespace) {
            return Err(mod_registry_error::duplicate_command_namespace);
        }

        self._namespaces
            .insert(_mod.command_namespace.clone(), _mod.runtime_id);

        self._mods.insert(_mod.runtime_id, _mod);

        Ok(())
    }

    pub fn unregister(&mut self, _id: mod_runtime_id) -> Option<loaded_mod> {
        let _mod = self._mods.remove(&_id)?;

        self._namespaces.remove(&_mod.command_namespace);

        Some(_mod)
    }

    pub fn get_by_runtime_id(&self, _id: mod_runtime_id) -> Option<&loaded_mod> {
        self._mods.get(&_id)
    }

    pub fn get_by_namespace(&self, _namespace: &str) -> Option<&loaded_mod> {
        let _id = self._namespaces.get(_namespace)?;
        self._mods.get(_id)
    }

    pub fn find_by_manifest_id(&self, _manifest_id: &str) -> Vec<&loaded_mod> {
        self._mods
            .values()
            .filter(|_mod| _mod.metadata.mod_info.id == _manifest_id)
            .collect()
    }

    pub fn len(&self) -> usize {
        self._mods.len()
    }

    pub fn is_empty(&self) -> bool {
        self._mods.is_empty()
    }

    pub fn get_mut(&mut self, _id: mod_runtime_id) -> Option<&mut loaded_mod> {
        self._mods.get_mut(&_id)
    }
}
