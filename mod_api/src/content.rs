
use serde::{Deserialize,Serialize};

#[allow(non_camel_case_types)]
#[derive(Serialize,Deserialize,Clone,Debug)]
pub struct item_definition {
    pub id: String,
    pub name: String,
    pub description: String,
    pub max_stack: u32,
    pub icon: Option<String>,
    pub model: Option<String>,
}

#[allow(non_camel_case_types)]
#[derive(Serialize,Deserialize,Clone,Debug)]
pub struct building_definition {
    pub id: String,
    pub name: String,
    pub description: String,
    pub health: f32,
    pub width: u32,
    pub height: u32,
    pub icon: Option<String>,
    pub model: Option<String>,
}

#[allow(non_camel_case_types)]
#[derive(Serialize,Deserialize,Clone,Debug,Default)]
pub struct content_manifest {
    #[serde(default)]
    pub items: Vec<item_definition>,
    #[serde(default)]
    pub buildings: Vec<building_definition>,
}

pub fn _validate_id(_id: &str) -> Result<(),String> {
    let mut _parts = _id.split(':');

    let _namespace = _parts.next().unwrap_or("");
    let _name = _parts.next().unwrap_or("");

    if _namespace.is_empty() || _name.is_empty() || _parts.next().is_some() {
        return Err(format!("Invalid content ID: {}",_id));
    }

    if !_namespace.chars().all(|_c| _c.is_ascii_alphanumeric() || _c == '_' || _c == '-') {
        return Err(format!("Invalid namespace: {}",_namespace));
    }

    if !_name.chars().all(|_c| _c.is_ascii_alphanumeric() || _c == '_' || _c == '-') {
        return Err(format!("Invalid content name: {}",_name));
    }

    Ok(())
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_content_deserialization() {
        let _toml = r#"
[[items]]
id = "industrialize:iron_ore"
name = "Iron Ore"
description = "Raw iron ore"
max_stack = 100

[[buildings]]
id = "industrialize:iron_furnace"
name = "Iron Furnace"
description = "A furnace"
health = 500.0
width = 3
height = 3
"#;

        let _content: content_manifest = toml::from_str(_toml).unwrap();

        assert_eq!(_content.items.len(),1);
        assert_eq!(_content.buildings.len(),1);
        assert_eq!(_content.items[0].id,"industrialize:iron_ore");
        assert_eq!(_content.buildings[0].health,500.0);
    }

    #[test]
    fn test_empty_content() {
        let _content: content_manifest = toml::from_str("").unwrap();

        assert!( _content.items.is_empty());
        assert!( _content.buildings.is_empty());
    }
}
