use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub struct item_id {
    #[serde(rename = "parent")]
    pub _parent: u16,
    #[serde(rename = "sub")]
    pub _sub: u32,
}

impl item_id {
    pub const fn new(_parent: u16, _sub: u32) -> Self {
        Self { _parent, _sub }
    }
}
