use std::path::PathBuf;
use mod_api::metadata::mod_metadata;
use crate::mods::runtime::mod_runtime_id;

#[allow(non_camel_case_types)]
pub struct loaded_mod {
    pub runtime_id: mod_runtime_id,
    pub path: PathBuf,
    pub metadata: mod_metadata,
    pub command_namespace: String,
}