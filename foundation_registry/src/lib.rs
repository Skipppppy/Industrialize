use abi_stable::prefix_type::PrefixTypeTrait;
use foundation_api::{foundation_version, registry_root_module, registry_root_module_Ref};

#[abi_stable::export_root_module]
pub fn get_subsystem() -> registry_root_module_Ref {
    registry_root_module { get_version }.leak_into_prefix()
}

pub extern "C" fn get_version() -> foundation_version {
    foundation_version {
        _major: 1,
        _minor: 0,
    }
}
