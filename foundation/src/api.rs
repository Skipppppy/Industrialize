use foundation_api::{foundation_interface, foundation_version, foundation_interface_TO, foundation_root_module, foundation_root_module_Ref};
use abi_stable::std_types::RBox;
use abi_stable::prefix_type::PrefixTypeTrait;

#[allow(non_camel_case_types)]
pub struct foundation_api_impl;

#[abi_stable::export_root_module]
pub fn get_foundation() -> foundation_root_module_Ref {
    foundation_root_module {
        get_version: get_foundation_version,
    }
    .leak_into_prefix()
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
    foundation_interface_TO::from_value(foundation_api_impl, abi_stable:: sabi_trait::TD_Opaque)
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