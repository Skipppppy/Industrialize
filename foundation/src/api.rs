use abi_stable::library::RootModule;
use abi_stable::prefix_type::PrefixTypeTrait;
use abi_stable::std_types::{RBox,RResult,RString,RVec};
use foundation_api::{
    foundation_interface,
    foundation_version,
    foundation_interface_TO,
    foundation_root_module,
    foundation_root_module_Ref,
    runtime_error,
    runtime_interface,
    runtime_interface_TO,
    runtime_root_module_Ref,
    runtime_shutdown_error,
};

#[allow(non_camel_case_types)]
pub struct foundation_api_impl;

#[allow(non_camel_case_types)]
pub struct runtime_instance {
    _module: runtime_root_module_Ref,
    _runtime: runtime_interface_TO<'static,RBox<()>>,
}

impl runtime_interface for runtime_instance {
    fn initialize(&mut self,_mods_path: RString) -> RResult<(),runtime_error> {
        self._runtime.initialize(_mods_path)
    }

    fn run(&mut self) -> RResult<(),runtime_error> {
        self._runtime.run()
    }

    fn is_running(&self) -> bool {
        self._runtime.is_running()
    }

    fn has_finished(&self) -> bool {
        self._runtime.has_finished()
    }

    fn shutdown(&mut self) -> RVec<runtime_shutdown_error> {
        self._runtime.shutdown()
    }
}

#[abi_stable::export_root_module]
pub fn get_foundation() -> foundation_root_module_Ref {
    foundation_root_module {
        get_version: get_foundation_version,
        create_runtime,
    }
    .leak_into_prefix()
}

pub extern "C" fn create_runtime() -> RResult<runtime_interface_TO<'static,RBox<()>>,runtime_error> {
    let _exe_path = match std::env::current_exe() {
        Ok(_path) => _path,
        Err(_error) => return RResult::RErr(runtime_error {
            _code: 10,
            _message: RString::from(_error.to_string()),
        }),
    };

    let _exe_dir = match _exe_path.parent() {
        Some(_path) => _path,
        None => return RResult::RErr(runtime_error {
            _code: 10,
            _message: RString::from("failed to locate launcher directory"),
        }),
    };

    let _runtime_path = _exe_dir.join("foundation").join("lib").join("foundation_runtime.dll");

    let _module = match runtime_root_module_Ref::load_from_file(&_runtime_path) {
        Ok(_module) => _module,
        Err(_error) => return RResult::RErr(runtime_error {
            _code: 11,
            _message: RString::from(format!("{:?}",_error)),
        }),
    };

    let _create_runtime = _module.create_runtime();
    let _runtime = _create_runtime();

    let _instance = runtime_instance {
        _module,
        _runtime,
    };

    RResult::ROk(runtime_interface_TO::from_value(
        _instance,
        abi_stable::sabi_trait::TD_Opaque,
    ))
}

impl foundation_interface for foundation_api_impl {
    fn get_version(&self) -> foundation_version {
        foundation_version {
            _major: 1,
            _minor: 0,
        }
    }
}

pub fn create_api() -> foundation_interface_TO<'static,RBox<()>> {
    foundation_interface_TO::from_value(
        foundation_api_impl,
        abi_stable::sabi_trait::TD_Opaque,
    )
}

pub extern "C" fn get_version() -> foundation_version {
    foundation_version {
        _major: 1,
        _minor: 0,
    }
}

pub extern "C" fn get_foundation_version() -> foundation_version {
    foundation_version {
        _major: 1,
        _minor: 0,
    }
}