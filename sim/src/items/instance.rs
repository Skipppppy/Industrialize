use super::id::item_id;
use super::tag::{item_tag_value, item_tags};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct item_instance {
    pub _id: item_id,
    pub _quantity: Option<u32>,
    pub _durability: Option<f32>,
    pub _tags: item_tags,
}

impl item_instance {
    pub fn set_tag(&mut self, _key: impl Into<String>, _value: item_tag_value) {
        self._tags.insert(_key.into(), _value);
    }

    pub fn get_tag(&self, _key: &str) -> Option<&item_tag_value> {
        self._tags.get(_key)
    }

    pub fn remove_tag(&mut self, _key: &str) -> Option<item_tag_value> {
        self._tags.remove(_key)
    }
}
