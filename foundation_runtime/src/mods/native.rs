use abi_stable::library::lib_header_from_path;
use foundation_api::platform::library_filename;
use mod_api::lifecycle::{
    mod_context, mod_error, mod_frame_context, mod_functions, mod_module_ref,
};
use std::ffi::c_void;
use std::path::{Path, PathBuf};

#[allow(non_camel_case_types)]
pub struct native_mod {
    pub module: mod_module_ref,
    pub context: mod_context,
    pub initialized: bool,
    pub registered: bool,
}

#[allow(non_camel_case_types)]
#[derive(Debug)]
pub enum native_mod_error {
    library_load_failed(String),
    incompatible_api,
    incompatible_abi,
    initialization_failed(mod_error),
    registration_failed(mod_error),
    shutdown_failed(mod_error),
    invalid_library_path(String),
    library_path_resolution_failed(String),
    library_path_outside_mod,
    update_failed(mod_error),
    app_registration_failed(mod_error),
}

fn _assert_send<T: Send>() {}

pub fn load_native_mod(_mod_path: &Path, _library: &str) -> Result<native_mod, native_mod_error> {
    _assert_send::<native_mod>();

    let _path = resolve_native_library_path(_mod_path, _library)?;

    let _header = lib_header_from_path(&_path)
        .map_err(|_error| native_mod_error::library_load_failed(format!("{:?}", _error)))?;

    let _module = _header
        .init_root_module::<mod_module_ref>()
        .map_err(|_error| native_mod_error::library_load_failed(format!("{:?}", _error)))?;

    if _module.api_major() != mod_api::_mod_api_major {
        return Err(native_mod_error::incompatible_api);
    }

    if _module.abi_major() != mod_api::_mod_abi_major {
        return Err(native_mod_error::incompatible_abi);
    }

    let _context = mod_context {
        api_major: mod_api::_mod_api_major,
        api_minor: mod_api::_mod_api_minor,
        abi_major: mod_api::_mod_abi_major,
        abi_minor: mod_api::_mod_abi_minor,
    };

    Ok(native_mod {
        module: _module,
        context: _context,
        initialized: false,
        registered: false,
    })
}

impl native_mod {
    pub fn initialize(&mut self) -> Result<(), native_mod_error> {
        let _functions = self.module.functions();

        match (_functions.initialize)(self.context) {
            abi_stable::std_types::RResult::ROk(()) => {
                self.initialized = true;
                Ok(())
            }
            abi_stable::std_types::RResult::RErr(_error) => {
                Err(native_mod_error::initialization_failed(_error))
            }
        }
    }

    pub fn register(&mut self) -> Result<(), native_mod_error> {
        if !self.initialized {
            return Err(native_mod_error::registration_failed(mod_error::new(
                mod_api::lifecycle::_mod_error_invalid_context,
                "mod is not initialized",
            )));
        }

        let _functions = self.module.functions();

        match (_functions.register)(self.context) {
            abi_stable::std_types::RResult::ROk(()) => {
                self.registered = true;
                Ok(())
            }
            abi_stable::std_types::RResult::RErr(_error) => {
                Err(native_mod_error::registration_failed(_error))
            }
        }
    }

    pub fn register_app(&mut self, _app: *mut c_void) -> Result<(), native_mod_error> {
        if !self.initialized || !self.registered || _app.is_null() {
            return Err(native_mod_error::app_registration_failed(mod_error::new(
                mod_api::lifecycle::_mod_error_invalid_context,
                "mod is not initialized or registered, or app pointer is null",
            )));
        }

        let _functions = self.module.functions();

        match (_functions.register_app)(self.context, _app) {
            abi_stable::std_types::RResult::ROk(()) => Ok(()),
            abi_stable::std_types::RResult::RErr(_error) => {
                Err(native_mod_error::app_registration_failed(_error))
            }
        }
    }

    pub fn shutdown(&mut self) -> Result<(), native_mod_error> {
        if !self.initialized {
            return Ok(());
        }

        let _functions = self.module.functions();

        match (_functions.shutdown)(self.context) {
            abi_stable::std_types::RResult::ROk(()) => {
                self.initialized = false;
                self.registered = false;
                Ok(())
            }
            abi_stable::std_types::RResult::RErr(_error) => {
                Err(native_mod_error::shutdown_failed(_error))
            }
        }
    }

    pub fn update(&mut self, _frame: mod_frame_context) -> Result<(), native_mod_error> {
        if !self.initialized || !self.registered {
            return Err(native_mod_error::update_failed(mod_error::new(
                mod_api::lifecycle::_mod_error_invalid_context,
                "mod is not registered",
            )));
        }

        let _functions = self.module.functions();

        match (_functions.update)(self.context, _frame) {
            abi_stable::std_types::RResult::ROk(()) => Ok(()),
            abi_stable::std_types::RResult::RErr(_error) => {
                Err(native_mod_error::update_failed(_error))
            }
        }
    }

    pub fn callback_functions(&self) -> Option<(mod_context, mod_functions)> {
        if !self.initialized || !self.registered {
            return None;
        }

        Some((self.context, self.module.functions()))
    }
}

pub fn resolve_native_library_path(
    _mod_path: &Path,
    _library: &str,
) -> Result<PathBuf, native_mod_error> {
    if _library.is_empty()
        || !_library
            .chars()
            .all(|_char| _char.is_ascii_alphanumeric() || _char == '_' || _char == '-')
    {
        return Err(native_mod_error::invalid_library_path(_library.to_string()));
    }

    let _filename = library_filename(_library);
    let _library_path = Path::new(&_filename);

    let _mod_root = _mod_path.canonicalize().map_err(|_error| {
        native_mod_error::library_path_resolution_failed(format!(
            "mod directory '{}': {}",
            _mod_path.display(),
            _error
        ))
    })?;

    let _library_full_path = _mod_root.join(_library_path);
    let _resolved_path = _library_full_path.canonicalize().map_err(|_error| {
        native_mod_error::library_path_resolution_failed(format!(
            "library '{}': {}",
            _library, _error
        ))
    })?;

    if !_resolved_path.starts_with(&_mod_root) {
        return Err(native_mod_error::library_path_outside_mod);
    }

    if !_resolved_path.is_file() {
        return Err(native_mod_error::library_path_resolution_failed(
            "native library is not a file".to_string(),
        ));
    }

    Ok(_resolved_path)
}
