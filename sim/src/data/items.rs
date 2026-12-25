use serde::Deserialize;
use std::collections::HashMap;
use std::fs;
use std::path::{Component, Path, PathBuf};

#[allow(non_camel_case_types)]
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct item_category {
    pub id: u32,
    pub name: String,
}

#[allow(non_camel_case_types)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Deserialize)]
pub struct item_id {
    pub parent: u32,
    pub sub: u32,
}

#[allow(non_camel_case_types)]
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub enum item_tag_value {
    #[serde(rename = "String")]
    text(String),
    #[serde(rename = "Bool")]
    boolean(bool),
}

#[allow(non_camel_case_types)]
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct item_definition {
    pub id: item_id,
    pub name: String,
    pub description: String,
    pub has_quantity: bool,
    pub max_quantity: u32,
    pub has_durability: bool,
    pub max_durability: f32,
    pub tags: std::collections::HashMap<String, item_tag_value>,
    pub model: Option<String>,
    pub icon: Option<String>,
    pub model_scale: f32,
    pub fallback_hitbox_radius: f32,
}

#[allow(non_camel_case_types)]
#[derive(Debug, Clone, PartialEq)]
pub enum item_data_error {
    empty_category_name { index: usize },
    duplicate_category_id { id: u32 },
    empty_item_name { id: item_id },
    category_not_found { id: item_id },
    duplicate_item_id { id: item_id },
    invalid_max_quantity { id: item_id },
    invalid_max_durability { id: item_id },
    invalid_model_scale { id: item_id },
    invalid_hitbox_radius { id: item_id },
    invalid_asset_path { id: item_id, path: String },
    asset_not_found { id: item_id, path: String },
}

#[allow(non_camel_case_types)]
#[derive(Debug, Clone)]
pub struct item_database {
    pub categories: Vec<item_category>,
    pub items: Vec<item_definition>,
    pub assets: HashMap<item_id, item_asset_paths>,
}

#[allow(non_camel_case_types)]
#[derive(Debug)]
pub enum item_load_error {
    category_file_read(std::io::Error),
    category_file_parse(ron::error::SpannedError),
    category_validation(Vec<item_data_error>),
    items_directory_read(std::io::Error),
    item_file_read {
        path: PathBuf,
        error: std::io::Error,
    },
    item_file_parse {
        path: PathBuf,
        error: ron::error::SpannedError,
    },
    item_validation(Vec<item_data_error>),
    asset_validation(Vec<item_data_error>),
    invalid_data_directory(PathBuf),
    item_source_missing {
        id: item_id,
    },
}

#[allow(non_camel_case_types)]
#[derive(Debug, Clone)]
pub struct item_asset_paths {
    pub model: Option<PathBuf>,
    pub icon: Option<PathBuf>,
}

pub fn load_item_categories(_source: &str) -> Result<Vec<item_category>, ron::error::SpannedError> {
    ron::from_str(_source)
}

pub fn load_item(_source: &str) -> Result<item_definition, ron::error::SpannedError> {
    ron::from_str(_source)
}

pub fn validate_item_categories(_categories: &[item_category]) -> Result<(), Vec<item_data_error>> {
    let mut _errors = Vec::new();
    let mut _ids = std::collections::HashSet::new();

    for (_index, _category) in _categories.iter().enumerate() {
        if _category.name.trim().is_empty() {
            _errors.push(item_data_error::empty_category_name { index: _index });
        }

        if !_ids.insert(_category.id) {
            _errors.push(item_data_error::duplicate_category_id { id: _category.id });
        }
    }

    if _errors.is_empty() {
        Ok(())
    } else {
        Err(_errors)
    }
}

pub fn validate_items(
    _categories: &[item_category],
    _items: &[item_definition],
) -> Result<(), Vec<item_data_error>> {
    let mut _errors = Vec::new();
    let mut _category_ids = std::collections::HashSet::new();
    let mut _item_ids = std::collections::HashSet::new();

    for _category in _categories {
        _category_ids.insert(_category.id);
    }

    for _item in _items {
        if _item.name.trim().is_empty() {
            _errors.push(item_data_error::empty_item_name { id: _item.id });
        }

        if !_category_ids.contains(&_item.id.parent) {
            _errors.push(item_data_error::category_not_found { id: _item.id });
        }

        if !_item_ids.insert(_item.id) {
            _errors.push(item_data_error::duplicate_item_id { id: _item.id });
        }

        if _item.has_quantity && _item.max_quantity == 0 {
            _errors.push(item_data_error::invalid_max_quantity { id: _item.id });
        }

        if !_item.max_durability.is_finite()
            || (_item.has_durability && _item.max_durability <= 0.0)
            || _item.max_durability < 0.0
        {
            _errors.push(item_data_error::invalid_max_durability { id: _item.id });
        }

        if !_item.model_scale.is_finite() || _item.model_scale <= 0.0 {
            _errors.push(item_data_error::invalid_model_scale { id: _item.id });
        }

        if !_item.fallback_hitbox_radius.is_finite() || _item.fallback_hitbox_radius < 0.0 {
            _errors.push(item_data_error::invalid_hitbox_radius { id: _item.id });
        }
    }

    if _errors.is_empty() {
        Ok(())
    } else {
        Err(_errors)
    }
}

pub fn load_item_database(_path: &Path) -> Result<item_database, item_load_error> {
    load_item_database_from_paths(&[_path.to_path_buf()])
}

pub fn load_item_database_from_paths(_paths: &[PathBuf]) -> Result<item_database, item_load_error> {
    let mut _categories = Vec::new();
    let mut _items = Vec::new();
    let mut _item_asset_roots = HashMap::new();

    for _path in _paths {
        let _categories_path = _path.join("categories.ron");

        match fs::read_to_string(&_categories_path) {
            Ok(_source) => {
                let _loaded =
                    load_item_categories(&_source).map_err(item_load_error::category_file_parse)?;

                _categories.extend(_loaded);
            }
            Err(_error) if _error.kind() == std::io::ErrorKind::NotFound => {}
            Err(_error) => {
                return Err(item_load_error::category_file_read(_error));
            }
        }

        let _items_path = _path.join("items");

        let _entries = match fs::read_dir(&_items_path) {
            Ok(_entries) => _entries,
            Err(_error) if _error.kind() == std::io::ErrorKind::NotFound => continue,
            Err(_error) => {
                return Err(item_load_error::items_directory_read(_error));
            }
        };

        let _assets_root = _path
            .parent()
            .and_then(Path::parent)
            .ok_or_else(|| item_load_error::invalid_data_directory(_path.clone()))?
            .to_path_buf();

        let mut _item_paths = Vec::new();

        for _entry in _entries {
            let _entry = _entry.map_err(item_load_error::items_directory_read)?;
            let _file_path = _entry.path();

            if _file_path.is_file()
                && _file_path
                    .extension()
                    .and_then(|_extension| _extension.to_str())
                    == Some("ron")
            {
                _item_paths.push(_file_path);
            }
        }

        _item_paths.sort();

        for _file_path in _item_paths {
            let _source = fs::read_to_string(&_file_path).map_err(|_error| {
                item_load_error::item_file_read {
                    path: _file_path.clone(),
                    error: _error,
                }
            })?;

            let _item = load_item(&_source).map_err(|_error| item_load_error::item_file_parse {
                path: _file_path,
                error: _error,
            })?;

            _item_asset_roots.insert(_item.id, _assets_root.clone());
            _items.push(_item);
        }
    }

    validate_item_categories(&_categories).map_err(item_load_error::category_validation)?;

    validate_items(&_categories, &_items).map_err(item_load_error::item_validation)?;

    let mut _assets = HashMap::new();
    let mut _asset_errors = Vec::new();

    for _item in &_items {
        let Some(_assets_root) = _item_asset_roots.get(&_item.id) else {
            return Err(item_load_error::item_source_missing { id: _item.id });
        };

        let _model = match &_item.model {
            Some(_path) => match resolve_item_asset(_item.id, _assets_root, _path) {
                Ok(_resolved) => Some(_resolved),
                Err(_error) => {
                    _asset_errors.push(_error);
                    None
                }
            },
            None => None,
        };

        let _icon = match &_item.icon {
            Some(_path) => match resolve_item_asset(_item.id, _assets_root, _path) {
                Ok(_resolved) => Some(_resolved),
                Err(_error) => {
                    _asset_errors.push(_error);
                    None
                }
            },
            None => None,
        };

        _assets.insert(
            _item.id,
            item_asset_paths {
                model: _model,
                icon: _icon,
            },
        );
    }

    if !_asset_errors.is_empty() {
        return Err(item_load_error::asset_validation(_asset_errors));
    }

    Ok(item_database {
        categories: _categories,
        items: _items,
        assets: _assets,
    })
}

fn resolve_item_asset(
    _id: item_id,
    _assets_root: &Path,
    _relative_path: &str,
) -> Result<PathBuf, item_data_error> {
    let _relative = Path::new(_relative_path);

    if _relative.as_os_str().is_empty()
        || !_relative
            .components()
            .all(|_component| matches!(_component, Component::Normal(_)))
    {
        return Err(item_data_error::invalid_asset_path {
            id: _id,
            path: _relative_path.to_string(),
        });
    }

    let _root = fs::canonicalize(_assets_root).map_err(|_| item_data_error::asset_not_found {
        id: _id,
        path: _relative_path.to_string(),
    })?;

    let _resolved =
        fs::canonicalize(_root.join(_relative)).map_err(|_| item_data_error::asset_not_found {
            id: _id,
            path: _relative_path.to_string(),
        })?;

    if !_resolved.starts_with(&_root) || !_resolved.is_file() {
        return Err(item_data_error::invalid_asset_path {
            id: _id,
            path: _relative_path.to_string(),
        });
    }

    Ok(_resolved)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn load_categories_file() {
        let _source = include_str!("../../../industrialize/assets/data/items/categories.ron");
        let _categories = load_item_categories(_source).unwrap();

        assert_eq!(_categories.len(), 3);
        assert_eq!(_categories[0].name, "tool");
        assert_eq!(_categories[2].name, "material");
    }

    #[test]
    fn load_building_plan_file() {
        let _source =
            include_str!("../../../industrialize/assets/data/items/items/building_plan.ron");
        let _item = load_item(_source).unwrap();

        assert_eq!(_item.id.parent, 3);
        assert_eq!(_item.id.sub, 1);
        assert_eq!(_item.name, "building_plane");
    }

    #[test]
    fn load_base_mod_item_database() {
        let _path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../industrialize/assets/data/items");

        let _database = load_item_database(&_path).unwrap();

        assert_eq!(_database.categories.len(), 3);
        assert_eq!(_database.items.len(), 1);
        assert_eq!(_database.items[0].name, "building_plane");
    }
}
