use super::id::item_id;
use super::tag::item_tags;
use serde::{Deserialize, Serialize};

fn default_model_scale() -> f32 {
    1.0
}
fn default_hitbox_radius() -> f32 {
    0.25
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum item_slot_type {
    #[default]
    hand,
    accessory,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct item_definition {
    #[serde(rename = "id")]
    pub _id: item_id,
    #[serde(rename = "name")]
    pub _name: String,
    #[serde(default, rename = "description")]
    pub _description: String,
    #[serde(rename = "has_quantity")]
    pub _has_quantity: bool,
    #[serde(rename = "max_quantity")]
    pub _max_quantity: u32,
    #[serde(rename = "has_durability")]
    pub _has_durability: bool,
    #[serde(rename = "max_durability")]
    pub _max_durability: f32,
    #[serde(default, rename = "tags")]
    pub _tags: item_tags,
    #[serde(default, rename = "model")]
    pub _model: Option<String>,
    #[serde(default, rename = "icon")]
    pub _icon: Option<String>,
    #[serde(default, rename = "slot_type")]
    pub _slot_type: item_slot_type,
    #[serde(default = "default_model_scale", rename = "model_scale")]
    pub _model_scale: f32,
    #[serde(default = "default_hitbox_radius", rename = "fallback_hitbox_radius")]
    pub _fallback_hitbox_radius: f32,
}
