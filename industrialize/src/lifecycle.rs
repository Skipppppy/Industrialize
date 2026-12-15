use mod_api::lifecycle::{mod_context,mod_error,mod_result,mod_functions,mod_module_ref,mod_module};
use abi_stable::prefix_type::PrefixTypeTrait;

pub extern "C" fn _initialize(_context: mod_context) -> mod_result {
    Ok(()).into()
}

pub extern "C" fn _register(_context: mod_context) -> mod_result {
    Ok(()).into()
}

pub extern "C" fn _shutdown(_context: mod_context) -> mod_result {
    Ok(()).into()
}

#[abi_stable::export_root_module]
pub fn get_mod() -> mod_module_ref {
    mod_module {
        api_major: mod_api::_mod_api_major,
        api_minor: mod_api::_mod_api_minor,
        abi_major: mod_api::_mod_abi_major,
        abi_minor: mod_api::_mod_abi_minor,
        functions: mod_functions {
            initialize: _initialize,
            register: _register,
            shutdown: _shutdown,
        },
    }
    .leak_into_prefix()
}