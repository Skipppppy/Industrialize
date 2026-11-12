use std::collections::HashMap;
use std::fs;
use std::path::{Path,PathBuf};

use serde::{Deserialize,Serialize};

use super::definition::item_definition;
use super::id::item_id;
use super::instance::item_instance;

#[derive(Clone,Debug,Serialize,Deserialize)]
pub struct item_category{
    #[serde(rename="id")]
    pub _id:u16,
    #[serde(rename="name")]
    pub _name:String,
}

#[derive(Clone,Default)]
pub struct item_registry{
    pub _categories:HashMap<u16,item_category>,
    pub _items:HashMap<item_id,item_definition>,
}

impl item_registry{
    pub fn new()->Self{
        Self::default()
    }

    pub fn load_from_dir(
        _root:impl AsRef<Path>,
    )->Result<Self,String>{
        let _root=_root.as_ref();

        let _categories_path=_root.join("categories.ron");

        let _categories_source=fs::read_to_string(&_categories_path)
            .map_err(|_error|format!(
                "{}: {}",
                _categories_path.display(),
                _error
            ))?;

        let _categories:Vec<item_category>=ron::from_str(&_categories_source)
            .map_err(|_error|format!(
                "{}: {}",
                _categories_path.display(),
                _error
            ))?;

        let mut _registry=Self::new();

        for _category in _categories{
            let _id=_category._id;

            if _category._name.trim().is_empty(){
                return Err(format!("category {} has an empty name",_id));
            }

            if _registry._categories.insert(_id,_category).is_some(){
                return Err(format!("duplicate category ID {}",_id));
            }
        }

        let _items_dir=_root.join("items");

        let mut _files=Vec::new();

        Self::collect_ron_files(&_items_dir,&mut _files)?;

        _files.sort();

        if _files.is_empty(){
            return Err(format!(
                "no RON item definitions found in {}",
                _items_dir.display()
            ));
        }

        for _file in _files{
            let _source=fs::read_to_string(&_file)
                .map_err(|_error|format!(
                    "{}: {}",
                    _file.display(),
                    _error
                ))?;

            let _definition:item_definition=ron::from_str(&_source)
                .map_err(|_error|format!(
                    "{}: {}",
                    _file.display(),
                    _error
                ))?;

            _registry.register_item(_definition)
                .map_err(|_error|format!(
                    "{}: {}",
                    _file.display(),
                    _error
                ))?;
        }

        Ok(_registry)
    }

    fn collect_ron_files(
        _directory:&Path,
        _files:&mut Vec<PathBuf>,
    )->Result<(),String>{
        let _entries=fs::read_dir(_directory)
            .map_err(|_error|format!(
                "{}: {}",
                _directory.display(),
                _error
            ))?;

        for _entry in _entries{
            let _entry=_entry.map_err(|_error|_error.to_string())?;
            let _path=_entry.path();

            if _path.is_dir(){
                Self::collect_ron_files(&_path,_files)?;
                continue;
            }

            let _is_ron=_path.extension()
                .and_then(|_value|_value.to_str())
                .is_some_and(|_value|_value.eq_ignore_ascii_case("ron"));

            if _is_ron{
                _files.push(_path);
            }
        }

        Ok(())
    }

    pub fn register_item(
        &mut self,
        _definition:item_definition,
    )->Result<(),String>{
        let _id=_definition._id;

        if !self._categories.contains_key(&_id._parent){
            return Err(format!(
                "unknown parent category {}",
                _id._parent
            ));
        }

        if self._items.contains_key(&_id){
            return Err(format!(
                "duplicate item ID {}:{}",
                _id._parent,
                _id._sub
            ));
        }

        if _definition._name.trim().is_empty(){
            return Err(format!(
                "item {}:{} has an empty name",
                _id._parent,
                _id._sub
            ));
        }

        if _definition._has_quantity&&_definition._max_quantity==0{
            return Err(format!(
                "item {}:{} has invalid max_quantity",
                _id._parent,
                _id._sub
            ));
        }

        if _definition._has_durability&&(
            !_definition._max_durability.is_finite()||
            _definition._max_durability<=0.0
        ){
            return Err(format!(
                "item {}:{} has invalid max_durability",
                _id._parent,
                _id._sub
            ));
        }

        if !_definition._model_scale.is_finite()||
            _definition._model_scale<=0.0
        {
            return Err(format!(
                "item {}:{} has invalid model_scale",
                _id._parent,
                _id._sub
            ));
        }

        if !_definition._fallback_hitbox_radius.is_finite()||
            _definition._fallback_hitbox_radius<=0.0
        {
            return Err(format!(
                "item {}:{} has invalid fallback_hitbox_radius",
                _id._parent,
                _id._sub
            ));
        }

        if _definition._model.as_deref()
            .is_some_and(|_value|_value.trim().is_empty())
        {
            return Err(format!(
                "item {}:{} has an empty model path",
                _id._parent,
                _id._sub
            ));
        }

        self._items.insert(_id,_definition);

        Ok(())
    }

    pub fn get(&self,_id:item_id)->Option<&item_definition>{
        self._items.get(&_id)
    }

    pub fn get_category(&self,_id:u16)->Option<&item_category>{
        self._categories.get(&_id)
    }

    pub fn create_instance(
        &self,
        _id:item_id,
        _quantity:Option<u32>,
        _durability:Option<f32>,
    )->Result<item_instance,String>{
        let _definition=self.get(_id)
            .ok_or_else(||format!(
                "item {}:{} not found",
                _id._parent,
                _id._sub
            ))?;

        let _quantity=if _definition._has_quantity{
            let _value=_quantity.unwrap_or(1);

            if _value==0||_value>_definition._max_quantity{
                return Err(format!(
                    "quantity must be between 1 and {}",
                    _definition._max_quantity
                ));
            }

            Some(_value)
        }else{
            if _quantity.is_some(){
                return Err("item does not support quantity".to_string());
            }

            None
        };

        let _durability=if _definition._has_durability{
            let _value=_durability.unwrap_or(_definition._max_durability);

            if !_value.is_finite()||
                _value<0.0||
                _value>_definition._max_durability
            {
                return Err(format!(
                    "durability must be between 0 and {}",
                    _definition._max_durability
                ));
            }

            Some(_value)
        }else{
            if _durability.is_some(){
                return Err("item does not support durability".to_string());
            }

            None
        };

        Ok(item_instance{
            _id,
            _quantity,
            _durability,
            _tags:_definition._tags.clone(),
        })
    }
}