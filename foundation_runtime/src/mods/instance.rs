use crate::mods::discovery::discovered_mod;
use crate::mods::loaded::loaded_mod;
use crate::mods::runtime::mod_runtime_id_allocator;
use std::collections::HashMap;

#[allow(non_camel_case_types)]
#[derive(Debug)]
pub enum mod_instance_error {
    runtime_id_exhausted,
    multiple_instances_not_allowed,
    base_mod_already_created,
    invalid_base_mod,
    base_mod_requires_special_creation,
}

#[allow(non_camel_case_types)]
pub struct mod_instance_factory {
    _base_created: bool,
    _allocator: mod_runtime_id_allocator,
    _instance_counts: HashMap<String, u32>,
}

impl mod_instance_factory {
    pub fn new() -> Self {
        Self {
            _base_created: false,
            _allocator: mod_runtime_id_allocator::new(),
            _instance_counts: HashMap::new(),
        }
    }

    pub fn create_instance(
        &mut self,
        _mod: &discovered_mod,
    ) -> Result<loaded_mod, mod_instance_error> {
        let _id = &_mod.metadata.mod_info.id;
        if _mod.metadata.mod_info.id == "industrialize" {
            return Err(mod_instance_error::base_mod_requires_special_creation);
        }
        let _instance_index = self._instance_counts.get(_id).copied().unwrap_or(0);

        if _instance_index > 0 && !_mod.metadata.mod_info.allow_multiple {
            return Err(mod_instance_error::multiple_instances_not_allowed);
        }

        let _runtime_id = self
            ._allocator
            .allocate()
            .ok_or(mod_instance_error::runtime_id_exhausted)?;

        let _command_namespace = if _mod.metadata.mod_info.allow_multiple {
            format!("{}_{}", _id, _instance_index)
        } else {
            _id.clone()
        };

        self._instance_counts
            .insert(_id.clone(), _instance_index + 1);

        Ok(loaded_mod {
            runtime_id: _runtime_id,
            path: _mod.path.clone(),
            metadata: _mod.metadata.clone(),
            command_namespace: _command_namespace,
            native: None,
        })
    }

    pub fn create_base_instance(
        &mut self,
        _mod: &discovered_mod,
    ) -> Result<loaded_mod, mod_instance_error> {
        if self._base_created {
            return Err(mod_instance_error::base_mod_already_created);
        }

        if _mod.metadata.mod_info.id != "industrialize" {
            return Err(mod_instance_error::invalid_base_mod);
        }

        let _loaded_mod = loaded_mod {
            runtime_id: crate::mods::runtime::mod_runtime_id(0),
            path: _mod.path.clone(),
            metadata: _mod.metadata.clone(),
            command_namespace: "industrialize".to_string(),
            native: None,
        };

        self._base_created = true;

        Ok(_loaded_mod)
    }
}
