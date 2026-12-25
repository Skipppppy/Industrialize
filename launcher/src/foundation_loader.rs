
use abi_stable::library::RootModule;
use abi_stable::std_types::{RBox, RResult};
use foundation_api::{
    coordinator_interface_TO,
    foundation_root_module_Ref,
};

#[allow(non_camel_case_types)]
pub struct loaded_foundation {
    _module: foundation_root_module_Ref,
}

impl loaded_foundation {
    pub fn create_runtime(
        &self,
    ) -> Result<
        coordinator_interface_TO<'static, RBox<()>>,
        Box<dyn std::error::Error>,
    > {
        let _create_runtime = self._module.create_runtime();

        match _create_runtime() {
            RResult::ROk(_runtime) => Ok(_runtime),
            RResult::RErr(_error) => {
                Err(std::io::Error::other(_error._message.to_string()).into())
            }
        }
    }
}

pub fn load_foundation() -> Result<loaded_foundation, Box<dyn std::error::Error>> {
    let _exe_path = std::env::current_exe()?;
    let _exe_dir = _exe_path
        .parent()
        .ok_or("failed to locate launcher directory")?;

    let _foundation_path = _exe_dir
        .join("foundation")
        .join("foundation.dll");

    let _module = foundation_root_module_Ref::load_from_file(&_foundation_path)?;

    Ok(loaded_foundation {
        _module,
    })
}
