
use abi_stable::external_types::RMutex;
use abi_stable::library::RootModule;
use abi_stable::std_types::{RArc, RBox, RResult, RString, RVec};
use foundation_api::{
    coordinator_interface,
    registry_interface_TO,
    registry_root_module_Ref,
    runtime_error,
    runtime_interface_TO,
    runtime_root_module_Ref,
    runtime_shutdown_error,
};

#[allow(non_camel_case_types)]
pub struct foundation_coordinator {
    _runtime: Option<runtime_loader>,
    _registry: Option<registry_loader>,
    _subsystems: Vec<loaded_subsystem>,
}

#[allow(non_camel_case_types)]
pub struct runtime_loader {
    pub runtime: runtime_interface_TO<'static, RBox<()>>,
    pub _module: runtime_root_module_Ref,
    pub _path: std::path::PathBuf,
}

#[allow(non_camel_case_types)]
pub struct registry_loader {
    pub _module: registry_root_module_Ref,
    pub _registry: Option<registry_interface_TO<'static, RBox<()>>>,
}

#[allow(non_camel_case_types)]
pub struct loaded_subsystem {
    pub _id: String,
    pub _path: std::path::PathBuf,
}

pub fn load_runtime() -> Result<runtime_loader, Box<dyn std::error::Error>> {
    let _exe_path = std::env::current_exe()?;
    let _exe_dir = _exe_path
        .parent()
        .ok_or("failed to locate launcher directory")?;

    let _runtime_path = _exe_dir
        .join("foundation")
        .join("lib")
        .join("foundation_runtime.dll");

    let _module = runtime_root_module_Ref::load_from_file(&_runtime_path)?;
    let _create_runtime = _module.create_runtime();
    let _runtime = _create_runtime();

    Ok(runtime_loader {
        runtime: _runtime,
        _module,
        _path: _runtime_path,
    })
}

impl foundation_coordinator {
    pub fn new() -> Self {
        Self {
            _runtime: None,
            _registry: None,
            _subsystems: Vec::new(),
        }
    }

    pub fn load_runtime(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        let _runtime = load_runtime()?;

        self.register_subsystem(
            String::from("foundation_runtime"),
            _runtime._path.clone(),
        )?;

        self._runtime = Some(_runtime);
        self.load_registry()?;

        Ok(())
    }

    pub fn load_registry(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        let _exe_path = std::env::current_exe()?;
        let _exe_dir = _exe_path
            .parent()
            .ok_or("failed to locate launcher directory")?;

        let _registry_path = _exe_dir
            .join("foundation")
            .join("lib")
            .join("foundation_registry.dll");

        let _module = registry_root_module_Ref::load_from_file(&_registry_path)?;

        let _get_version = _module.get_version();
        let _version = _get_version();

        if _version._major != 1 || _version._minor != 0 {
            return Err(Box::new(std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                format!(
                    "incompatible registry ABI version: {}.{}",
                    _version._major,
                    _version._minor
                ),
            )));
        }

        let _create_registry = _module.create_registry();
        let _registry = _create_registry();

        self.register_subsystem(
            String::from("foundation_registry"),
            _registry_path,
        )?;

        self._registry = Some(registry_loader {
            _module,
            _registry: Some(_registry),
        });

        Ok(())
    }

    pub fn has_subsystem(&self, _id: &str) -> bool {
        self._subsystems
            .iter()
            .any(|_subsystem| _subsystem._id == _id)
    }

    pub fn register_subsystem(
        &mut self,
        _id: String,
        _path: std::path::PathBuf,
    ) -> Result<(), Box<dyn std::error::Error>> {
        if !_path.is_file() {
            return Err(Box::new(std::io::Error::new(
                std::io::ErrorKind::NotFound,
                format!("subsystem file not found: {}", _path.display()),
            )));
        }

        if self.has_subsystem(&_id) {
            return Err(Box::new(std::io::Error::new(
                std::io::ErrorKind::AlreadyExists,
                format!("subsystem '{}' is already registered", _id),
            )));
        }

        self._subsystems.push(loaded_subsystem {
            _id,
            _path,
        });

        Ok(())
    }
}

impl coordinator_interface for foundation_coordinator {
    fn initialize(
        &mut self,
        _mods_path: RString,
        _stop_requested: RArc<RMutex<bool>>,
    ) -> RResult<(), runtime_error> {
        let Some(_runtime) = self._runtime.as_mut() else {
            return RResult::RErr(runtime_error {
                _code: 1,
                _message: RString::from("runtime is not loaded"),
            });
        };

        let Some(_registry_loader) = self._registry.as_mut() else {
            return RResult::RErr(runtime_error {
                _code: 2,
                _message: RString::from("registry is not loaded"),
            });
        };

        let Some(_registry) = _registry_loader._registry.take() else {
            return RResult::RErr(runtime_error {
                _code: 3,
                _message: RString::from("registry is already initialized"),
            });
        };

        _runtime.runtime.initialize(
            _mods_path,
            _stop_requested,
            _registry,
        )
    }

    fn run(&mut self) -> RResult<(), runtime_error> {
        let Some(_runtime) = self._runtime.as_mut() else {
            return RResult::RErr(runtime_error {
                _code: 2,
                _message: RString::from("runtime is not loaded"),
            });
        };

        _runtime.runtime.run()
    }

    fn is_running(&self) -> bool {
        self._runtime
            .as_ref()
            .is_some_and(|_runtime| _runtime.runtime.is_running())
    }

    fn has_finished(&self) -> bool {
        self._runtime
            .as_ref()
            .is_some_and(|_runtime| _runtime.runtime.has_finished())
    }

    fn shutdown(&mut self) -> RVec<runtime_shutdown_error> {
        let Some(_runtime) = self._runtime.as_mut() else {
            return RVec::new();
        };

        _runtime.runtime.shutdown()
    }
}
