use crate::metadata::_validate_mod_id;
use serde::{Deserialize, Serialize};

#[allow(non_camel_case_types)]
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct mod_conflict {
    pub id: String,
}

impl mod_conflict {
    pub fn validate(&self) -> Result<(), String> {
        _validate_mod_id(&self.id)?;

        Ok(())
    }
}
