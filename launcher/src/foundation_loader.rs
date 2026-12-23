use abi_stable::library::RootModule;
use abi_stable::std_types::{RBox,RResult};
use foundation_api::{
    foundation_root_module_Ref,
    runtime_interface_TO,
};

#[allow(non_camel_case_types)]
pub struct loaded_foundation {
    _module: foundation_root_module_Ref,
    pub runtime: runtime_interface_TO<'static,RBox<()>>,
}

pub fn load_foundation() -> Result<loaded_foundation,Box<dyn std::error::Error>> {
    let _exe_path = std::env::current_exe()?;
    let _exe_dir = _exe_path.parent().ok_or("failed to locate launcher directory")?;
    let _foundation_path = _exe_dir.join("foundation").join("foundation.dll");

    let _module = foundation_root_module_Ref::load_from_file(&_foundation_path)?;

    let _create_runtime = _module.create_runtime();
    let _runtime = match _create_runtime() {
        RResult::ROk(_runtime) => _runtime,
        RResult::RErr(_error) => {
            return Err(std::io::Error::other(
                _error._message.to_string(),
            ).into());
        }
    };

    Ok(loaded_foundation {
        _module,
        runtime: _runtime,
    })
}