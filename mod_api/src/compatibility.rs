use serde::{Deserialize,Serialize};
use crate::version::version;

#[allow(non_camel_case_types)]
#[derive(Serialize,Deserialize,Clone,Debug)]
pub struct mod_compatibility {
    pub foundation: String,
    pub api: version,
    pub abi: version,
}
