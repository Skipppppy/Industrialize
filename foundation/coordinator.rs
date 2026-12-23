use abi_stable::library::RootModule;
use abi_stable::std_types::RBox;
use foundation_api::{runtime_interface_TO, runtime_root_module_Ref};
use std::path::PathBuf;

pub struct runtime_loader {
    _module: runtime_root_module_Ref,
    pub runtime: runtime_interface_TO<'static, RBox<()>>,
}

pub fn load_runtime() -> Result<runtime_loader, Box<dyn std::error::Error>> {
    let _exe_path = std::env::current_exe()?;
    let _exe_dir = _exe_path.parent().ok_or("failed to locate launcher directory")?;

    let _runtime_path = _exe_dir
        .join("foundation")
        .join("lib")
        .join("foundation_runtime.dll");

    let _module = runtime_root_module_Ref::load_from_file(&_runtime_path)?;
    let _runtime = (_module.create_runtime())();

    Ok(runtime_loader {
        _module,
        runtime: _runtime,
    })
}