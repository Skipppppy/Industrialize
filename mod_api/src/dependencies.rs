use serde::{Deserialize,Serialize};
use crate::metadata::_validate_mod_id;

#[allow(non_camel_case_types)]
#[derive(Serialize,Deserialize,Clone,Debug)]
pub struct mod_dependencies {
    pub id: String,
    pub version: String,
}

impl mod_dependencies {
    pub fn validate(&self) -> Result<(),String> {
        _validate_mod_id(&self.id)?;

        semver::VersionReq::parse(&self.version)
            .map_err(|_error| _error.to_string())?;

        Ok(())
    }
}
