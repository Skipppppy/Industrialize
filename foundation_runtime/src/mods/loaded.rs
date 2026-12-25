use crate::mods::native::native_mod;
use crate::mods::runtime::mod_runtime_id;
use mod_api::metadata::mod_metadata;
use std::path::PathBuf;

#[allow(non_camel_case_types)]
pub struct loaded_mod {
    pub runtime_id: mod_runtime_id,
    pub path: PathBuf,
    pub metadata: mod_metadata,
    pub command_namespace: String,
    pub native: Option<native_mod>,
}
