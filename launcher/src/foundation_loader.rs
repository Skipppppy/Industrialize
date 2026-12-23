use abi_stable::library::RootModule;
use foundation_api::foundation_root_module_Ref;
use std::path::Path;

pub fn load_foundation() -> foundation_root_module_Ref {
    foundation_root_module_Ref::load_from_file(
        Path::new("foundation/foundation.dll")
    ).unwrap()
}