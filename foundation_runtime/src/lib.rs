use abi_stable::external_types::RMutex;
use abi_stable::prefix_type::PrefixTypeTrait;
use abi_stable::std_types::{RArc, RBox, RResult, RString, RVec};
use foundation_api::{
    registry_interface_TO, runtime_error, runtime_interface, runtime_interface_TO,
    runtime_root_module, runtime_root_module_Ref, runtime_shutdown_error,
};
use std::path::PathBuf;

pub mod mods;
pub mod runtime;

#[cfg(test)]
mod tests;

#[allow(non_camel_case_types)]
pub struct runtime_api_impl {
    _runtime: Option<runtime::foundation_runtime>,
}

impl runtime_interface for runtime_api_impl {
    fn initialize(
        &mut self,
        _mods_path: RString,
        _config_path: RString,
        _stop_requested: RArc<RMutex<bool>>,
        _registry: registry_interface_TO<'static, RBox<()>>,
    ) -> RResult<(), runtime_error> {
        let _path = PathBuf::from(_mods_path.to_string());
        let _config_path = PathBuf::from(_config_path.to_string());

        if self._runtime.is_none() {
            self._runtime = Some(runtime::foundation_runtime::new());
        }

        let Some(_runtime) = self._runtime.as_mut() else {
            return RResult::RErr(runtime_error {
                _code: 1,
                _message: RString::from("failed to create runtime"),
            });
        };

        match _runtime.initialize(
            &_path,
            &_config_path,
            _stop_requested,
            _registry,
        ) {
            Ok(()) => RResult::ROk(()),
            Err(_error) => RResult::RErr(runtime_error {
                _code: 1,
                _message: RString::from(format!("{_error:?}")),
            }),
        }
    }

    fn run(&mut self) -> RResult<(), runtime_error> {
        let Some(_runtime) = self._runtime.as_mut() else {
            return RResult::RErr(runtime_error {
                _code: 2,
                _message: RString::from("runtime is not initialized"),
            });
        };

        match _runtime.run() {
            Ok(()) => RResult::ROk(()),
            Err(_error) => RResult::RErr(runtime_error {
                _code: 3,
                _message: RString::from(_error.to_string()),
            }),
        }
    }

    fn is_running(&self) -> bool {
        self._runtime
            .as_ref()
            .is_some_and(|_runtime| _runtime.is_running())
    }

    fn has_finished(&self) -> bool {
        self._runtime
            .as_ref()
            .is_some_and(|_runtime| _runtime.has_finished())
    }

    fn shutdown(&mut self) -> RVec<runtime_shutdown_error> {
        let Some(_runtime) = self._runtime.as_mut() else {
            return RVec::new();
        };

        _runtime
            .shutdown_session()
            .into_iter()
            .map(|(_runtime_id, _code)| runtime_shutdown_error { _runtime_id, _code })
            .collect()
    }
}

pub extern "C" fn create_runtime() -> runtime_interface_TO<'static, RBox<()>> {
    runtime_interface_TO::from_value(
        runtime_api_impl { _runtime: None },
        abi_stable::sabi_trait::TD_Opaque,
    )
}

#[abi_stable::export_root_module]
pub fn get_runtime() -> runtime_root_module_Ref {
    runtime_root_module { create_runtime }.leak_into_prefix()
}
