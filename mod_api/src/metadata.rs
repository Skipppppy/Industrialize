
use serde::{Deserialize,Serialize};
use crate::version::version;
use crate::compatibility::mod_compatibility;
use crate::mod_type::mod_type;

#[allow(non_camel_case_types)]
#[derive(Serialize,Deserialize,Clone,Debug)]
pub struct mod_metadata {
    #[serde(rename = "mod")]
    pub mod_info: mod_info,
    pub compatibility: mod_compatibility,
}

#[allow(non_camel_case_types)]
#[derive(Serialize,Deserialize,Clone,Debug)]
pub struct mod_info {
    pub id: String,
    pub name: String,
    pub version: version,
    pub author: String,
    pub description: String,
    #[serde(rename = "type")]
    pub mod_type: mod_type,
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_metadata_deserialization() {
        let _toml = r#"
[mod]
id = "industrialize"
name = "Industrialize"
version = "0.0.1"
author = "kmz"
description = "Main game modification"
type = "hybrid"

[compatibility]
foundation = ">=0.0.1,<0.0.3"
api = "1.0.0"
abi = "1.0.0"
"#;

        let _metadata: mod_metadata = toml::from_str(_toml).unwrap();

        assert_eq!(_metadata.mod_info.id,"industrialize");
        assert_eq!(_metadata.mod_info.version.to_string(),"0.0.1");
        assert_eq!(_metadata.compatibility.api,version::new(1,0,0));
    }
}
