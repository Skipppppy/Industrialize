#![allow(non_upper_case_globals)]

pub const _mod_api_major: u16 = 1;
pub const _mod_api_minor: u16 = 0;
pub const _mod_abi_major: u16 = 1;
pub const _mod_abi_minor: u16 = 0;

pub mod metadata;
pub mod version;
pub mod compatibility;
pub mod mod_type;
pub mod content;
pub mod dependencies;
pub mod conflicts;
pub mod lifecycle;