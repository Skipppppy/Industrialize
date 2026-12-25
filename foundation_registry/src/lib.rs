use abi_stable::{
    prefix_type::PrefixTypeTrait,
    std_types::{RBox, RResult, RString, RVec},
    sabi_trait::TD_Opaque,
};
use foundation_api::{
    foundation_version,
    registry_entry,
    registry_error,
    registry_interface,
    registry_interface_TO,
    registry_root_module,
    registry_root_module_Ref,
};
use std::collections::HashMap;

#[allow(non_camel_case_types)]
pub struct registry_api_impl {
    _entries: HashMap<u64, registry_entry>,
    _namespaces: HashMap<String, u64>,
    _load_order: Vec<u64>,
}

impl registry_api_impl {
    pub fn new() -> Self {
        Self {
            _entries: HashMap::new(),
            _namespaces: HashMap::new(),
            _load_order: Vec::new(),
        }
    }
}

impl registry_interface for registry_api_impl {
    fn register(
        &mut self,
        _runtime_id: u64,
        _manifest_id: RString,
        _namespace: RString,
    ) -> RResult<(), registry_error> {
        if self._entries.contains_key(&_runtime_id) {
            return RResult::RErr(registry_error {
                _code: 1,
                _message: RString::from("runtime id already registered"),
            });
        }

        if self._namespaces.contains_key(_namespace.as_str()) {
            return RResult::RErr(registry_error {
                _code: 2,
                _message: RString::from("command namespace already registered"),
            });
        }

        self._entries.insert(
            _runtime_id,
            registry_entry {
                _runtime_id,
                _manifest_id,
                _namespace: _namespace.clone(),
            },
        );

        self._namespaces
            .insert(_namespace.to_string(), _runtime_id);

        self._load_order.push(_runtime_id);

        RResult::ROk(())
    }

    fn unregister(&mut self, _runtime_id: u64) -> RResult<(), registry_error> {
        let Some(_entry) = self._entries.remove(&_runtime_id) else {
            return RResult::RErr(registry_error {
                _code: 3,
                _message: RString::from("runtime id not found"),
            });
        };

        self._namespaces.remove(_entry._namespace.as_str());
        self._load_order.retain(|_id| *_id != _runtime_id);

        RResult::ROk(())
    }

    fn contains_runtime_id(&self, _runtime_id: u64) -> bool {
        self._entries.contains_key(&_runtime_id)
    }

    fn find_runtime_id_by_namespace(
        &self,
        _namespace: RString,
    ) -> RResult<u64, registry_error> {
        match self._namespaces.get(_namespace.as_str()) {
            Some(_runtime_id) => RResult::ROk(*_runtime_id),
            None => RResult::RErr(registry_error {
                _code: 4,
                _message: RString::from("command namespace not found"),
            }),
        }
    }

    fn get_entry(
        &self,
        _runtime_id: u64,
    ) -> RResult<registry_entry, registry_error> {
        match self._entries.get(&_runtime_id) {
            Some(_entry) => RResult::ROk(registry_entry {
                _runtime_id: _entry._runtime_id,
                _manifest_id: _entry._manifest_id.clone(),
                _namespace: _entry._namespace.clone(),
            }),
            None => RResult::RErr(registry_error {
                _code: 3,
                _message: RString::from("runtime id not found"),
            }),
        }
    }

    fn get_load_order(&self) -> RVec<u64> {
        self._load_order.iter().copied().collect()
    }

    fn get_count(&self) -> u64 {
        self._entries.len() as u64
    }
}

pub extern "C" fn create_registry() -> registry_interface_TO<'static, RBox<()>> {
    registry_interface_TO::from_value(registry_api_impl::new(), TD_Opaque)
}

#[abi_stable::export_root_module]
pub fn get_subsystem() -> registry_root_module_Ref {
    registry_root_module {
        get_version,
        create_registry,
    }
    .leak_into_prefix()
}

pub extern "C" fn get_version() -> foundation_version {
    foundation_version {
        _major: 1,
        _minor: 0,
    }
}