use std::collections::HashMap;
use serde::{Deserialize,Serialize};

#[derive(Clone,Debug,PartialEq,Serialize,Deserialize)]
pub enum item_tag_value{
    Bool(bool),
    Int(i64),
    Float(f64),
    String(String),
    List(Vec<item_tag_value>),
    Compound(HashMap<String,item_tag_value>),
}

pub type item_tags=HashMap<String,item_tag_value>;