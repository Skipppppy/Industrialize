use abi_stable::prefix_type::PrefixTypeTrait;
use mod_api::lifecycle::{
    mod_context, mod_error, mod_frame_context, mod_functions, mod_module, mod_module_ref,
    mod_result,
};

pub extern "C" fn _initialize(_context: mod_context) -> mod_result {
    if !_context.is_compatible() {
        return mod_result::RErr(mod_error::new(
            mod_api::lifecycle::_mod_error_invalid_context,
            "Incompatible API or ABI version",
        ));
    }

    mod_result::ROk(())
}

pub extern "C" fn _register(_context: mod_context) -> mod_result {
    mod_result::ROk(())
}

pub extern "C" fn _update(_context: mod_context, _frame: mod_frame_context) -> mod_result {
    let _ = (_context, _frame);
    mod_result::ROk(())
}

pub extern "C" fn _shutdown(_context: mod_context) -> mod_result {
    mod_result::ROk(())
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
            update: _update,
            shutdown: _shutdown,
        },
    }
    .leak_into_prefix()
}
