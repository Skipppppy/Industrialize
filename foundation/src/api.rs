
use abi_stable::prefix_type::PrefixTypeTrait;
use abi_stable::std_types::{RBox, RResult, RString};
use foundation_api::{
    coordinator_interface_TO,
    foundation_interface,
    foundation_interface_TO,
    foundation_root_module,
    foundation_root_module_Ref,
    foundation_version,
    runtime_error,
};

use crate::coordinator;

#[allow(non_camel_case_types)]
pub struct foundation_api_impl;

#[abi_stable::export_root_module]
pub fn get_foundation() -> foundation_root_module_Ref {
    foundation_root_module {
        get_version: get_foundation_version,
        create_runtime,
    }
    .leak_into_prefix()
}

pub extern "C" fn create_runtime(
) -> RResult<coordinator_interface_TO<'static, RBox<()>>, runtime_error> {
    let mut _coordinator = coordinator::foundation_coordinator::new();

    if let Err(_error) = _coordinator.load_runtime() {
        return RResult::RErr(runtime_error {
            _code: 11,
            _message: RString::from(_error.to_string()),
        });
    }

    RResult::ROk(coordinator_interface_TO::from_value(
        _coordinator,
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

pub fn create_api() -> foundation_interface_TO<'static, RBox<()>> {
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
