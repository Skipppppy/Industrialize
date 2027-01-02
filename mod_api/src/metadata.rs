use crate::compatibility::mod_compatibility;
use crate::conflicts::mod_conflict;
use crate::dependencies::mod_dependencies;
use crate::mod_type::mod_type;
use crate::version::version;
use serde::{Deserialize, Serialize};
use std::collections::HashSet;

#[allow(non_camel_case_types)]
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct mod_metadata {
    #[serde(rename = "mod")]
    pub mod_info: mod_info,
    pub compatibility: mod_compatibility,
    #[serde(default)]
    pub dependencies: Vec<mod_dependencies>,
    #[serde(default)]
    pub optional_dependencies: Vec<mod_dependencies>,
    #[serde(default)]
    pub conflicts: Vec<mod_conflict>,
    #[serde(default)]
    pub native: Option<mod_native>,
}

#[allow(non_camel_case_types)]
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct mod_info {
    pub id: String,
    pub name: String,
    pub version: version,
    pub author: String,
    pub description: String,
    #[serde(rename = "type")]
    pub mod_type: mod_type,
    #[serde(default)]
    pub allow_multiple: bool,
}

#[allow(non_camel_case_types)]
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct mod_native {
    pub library: String,
}

pub fn _validate_mod_id(_id: &str) -> Result<(), String> {
    if _id.is_empty() {
        return Err("mod ID cannot be empty".to_string());
    }

    if !_id.chars().all(|_char| {
        _char.is_ascii_lowercase() || _char.is_ascii_digit() || _char == '_' || _char == '-'
    }) {
        return Err("mod ID contains invalid characters".to_string());
    }

    Ok(())
}

impl mod_metadata {
    pub fn validate(&self) -> Result<(), String> {
        _validate_mod_id(&self.mod_info.id)?;

        if self.mod_info.name.trim().is_empty() {
            return Err("mod name cannot be empty".to_string());
        }

        if self.mod_info.author.trim().is_empty() {
            return Err("mod author cannot be empty".to_string());
        }

        if self.mod_info.description.trim().is_empty() {
            return Err("mod description cannot be empty".to_string());
        }

        self.compatibility.validate()?;

        let mut _dependencies = HashSet::new();
        let mut _optional_dependencies = HashSet::new();
        let mut _conflicts = HashSet::new();

        for _dependency in &self.dependencies {
            _dependency.validate()?;

            if _dependency.id == self.mod_info.id {
                return Err("mod cannot depend on itself".to_string());
            }

            if !_dependencies.insert(_dependency.id.as_str()) {
                return Err(format!("duplicate dependency: {}", _dependency.id));
            }
        }

        for _dependency in &self.optional_dependencies {
            _dependency.validate()?;

            if _dependency.id == self.mod_info.id {
                return Err("mod cannot optionally depend on itself".to_string());
            }

            if !_optional_dependencies.insert(_dependency.id.as_str()) {
                return Err(format!("duplicate optional dependency: {}", _dependency.id));
            }

            if _dependencies.contains(_dependency.id.as_str()) {
                return Err(format!(
                    "mod cannot have both required and optional dependency: {}",
                    _dependency.id
                ));
            }
        }

        for _conflict in &self.conflicts {
            _conflict.validate()?;

            if _conflict.id == self.mod_info.id {
                return Err("mod cannot conflict with itself".to_string());
            }

            if !_conflicts.insert(_conflict.id.as_str()) {
                return Err(format!("duplicate conflict: {}", _conflict.id));
            }

            if _dependencies.contains(_conflict.id.as_str())
                || _optional_dependencies.contains(_conflict.id.as_str())
            {
                return Err(format!(
                    "mod cannot depend on and conflict with the same mod: {}",
                    _conflict.id
                ));
            }
        }
        if let Some(_native) = &self.native {
            if _native.library.trim().is_empty() {
                return Err("native library path cannot be empty".to_string());
            }
        }

        Ok(())
    }
}
