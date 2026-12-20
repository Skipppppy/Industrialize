use abi_stable::library::RootModule;
use mod_api::lifecycle::mod_module_ref;
use std::path::Path;

fn main() {
    let _path = Path::new("target/debug/industrialize.dll");

    let _module = mod_module_ref::load_from_file(_path).expect("failed to load mod");

    println!("API: {}.{}", _module.api_major(), _module.api_minor());

    println!("ABI: {}.{}", _module.abi_major(), _module.abi_minor());

    let _functions = _module.functions();

    let _context = mod_api::lifecycle::mod_context {
        api_major: mod_api::_mod_api_major,
        api_minor: mod_api::_mod_api_minor,
        abi_major: mod_api::_mod_abi_major,
        abi_minor: mod_api::_mod_abi_minor,
    };

    match (_functions.initialize)(_context) {
        abi_stable::std_types::RResult::ROk(()) => {
            println!("mod initialized");
        }
        abi_stable::std_types::RResult::RErr(_error) => {
            println!("mod initialization failed: {}", _error.message);
            return;
        }
    }
    match (_functions.register)(_context) {
        abi_stable::std_types::RResult::ROk(()) => {
            println!("mod registered");
        }
        abi_stable::std_types::RResult::RErr(_error) => {
            println!("mod registration failed: {}", _error.message);
            return;
        }
    }
    match (_functions.shutdown)(_context) {
        abi_stable::std_types::RResult::ROk(()) => {
            println!("mod shutdown completed");
        }
        abi_stable::std_types::RResult::RErr(_error) => {
            println!("mod shutdown failed: {}", _error.message);
            return;
        }
    }

    println!("mod lifecycle completed");
}
