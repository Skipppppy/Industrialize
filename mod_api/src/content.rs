use std::collections::HashSet;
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

impl content_manifest {
    pub fn validate(&self) -> Result<(),String> {
        let mut _ids = HashSet::new();
        for _item in &self.items {
            _validate_id(&_item.id)?;
            if !_ids.insert(&_item.id) {
                return Err(format!("duplicate content ID: {}",_item.id));
            }

            if _item.name.trim().is_empty() {
                return Err(format!("empty item name: {}",_item.id));
            }

            if _item.description.trim().is_empty() {
                return Err(format!("empty item description: {}",_item.id));
            }

            if _item.max_stack == 0 {
                return Err(format!("invalid max_stack: {}",_item.id));
            }
        }

        for _building in &self.buildings {
            _validate_id(&_building.id)?;

            if !_ids.insert(&_building.id) {
                return Err(format!("duplicate content ID: {}",_building.id));
            }

            if _building.name.trim().is_empty() {
                return Err(format!("empty building name: {}",_building.id));
            }

            if _building.description.trim().is_empty() {
                return Err(format!("empty building description: {}",_building.id));
            }

            if !_building.health.is_finite() || _building.health <= 0.0 {
                return Err(format!("invalid building health: {}",_building.id));
            }

            if _building.width == 0 || _building.height == 0 {
                return Err(format!("invalid building size: {}",_building.id));
            }
        }

        Ok(())
    }
}

pub fn _validate_id(_id: &str) -> Result<(),String> {
    let mut _parts = _id.split(':');

    let _namespace = _parts.next().unwrap_or("");
    let _name = _parts.next().unwrap_or("");

    if _namespace.is_empty() || _name.is_empty() || _parts.next().is_some() {
        return Err(format!("invalid content ID: {}",_id));
    }

    if !_namespace.chars().all(|_c| _c.is_ascii_alphanumeric() || _c == '_' || _c == '-') {
        return Err(format!("invalid namespace: {}",_namespace));
    }

    if !_name.chars().all(|_c| _c.is_ascii_alphanumeric() || _c == '_' || _c == '-') {
        return Err(format!("invalid content name: {}",_name));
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

    #[test]
    fn test_validate_id() {
        assert!(_validate_id("industrialize:iron_ore").is_ok());
        assert!(_validate_id("core:water").is_ok());
        assert!(_validate_id("industrialize:iron-furnace").is_ok());

        assert!(_validate_id("iron_ore").is_err());
        assert!(_validate_id("industrialize:").is_err());
        assert!(_validate_id(":iron_ore").is_err());
        assert!(_validate_id("industrialize:iron:ore").is_err());
        assert!(_validate_id("industrialize:iron ore").is_err());
    }

    #[test]
    fn test_valid_content() {
        let _content = content_manifest {
            items: vec![
                item_definition {
                    id: "industrialize:iron".to_string(),
                    name: "Iron".to_string(),
                    description: "Iron ore".to_string(),
                    max_stack: 100,
                    icon: None,
                    model: None,
                }
            ],
            buildings: vec![
                building_definition {
                    id: "industrialize:furnace".to_string(),
                    name: "Furnace".to_string(),
                    description: "Iron furnace".to_string(),
                    health: 500.0,
                    width: 3,
                    height: 3,
                    icon: None,
                    model: None,
                }
            ],
        };

        assert!(_content.validate().is_ok());
    }

    #[test]
    fn test_duplicate_content_id() {
        let _content = content_manifest {
            items: vec![
                item_definition {
                    id: "industrialize:iron".to_string(),
                    name: "Iron".to_string(),
                    description: "Iron ore".to_string(),
                    max_stack: 100,
                    icon: None,
                    model: None,
                }
            ],
            buildings: vec![
                building_definition {
                    id: "industrialize:iron".to_string(),
                    name: "Iron".to_string(),
                    description: "Iron building".to_string(),
                    health: 100.0,
                    width: 1,
                    height: 1,
                    icon: None,
                    model: None,
                }
            ],
        };

        assert!(_content.validate().is_err());
    }

    #[test]
    fn test_invalid_building() {
        let _content = content_manifest {
            buildings: vec![
                building_definition {
                    id: "industrialize:furnace".to_string(),
                    name: "Furnace".to_string(),
                    description: "Iron furnace".to_string(),
                    health: f32::NAN,
                    width: 0,
                    height: 3,
                    icon: None,
                    model: None,
                }
            ],
            ..Default::default()
        };

        assert!(_content.validate().is_err());
    }
}
