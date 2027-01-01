#![allow(non_camel_case_types)]
use std::ffi::c_void;
use abi_stable::{
    StableAbi,
    std_types::{RResult, RString},
};

pub const _mod_error_initialization: u32 = 1;
pub const _mod_error_registration: u32 = 2;
pub const _mod_error_shutdown: u32 = 3;
pub const _mod_error_invalid_context: u32 = 4;
pub const _mod_error_internal: u32 = 5;
pub const _mod_error_update: u32 = 6;

#[repr(C)]
#[derive(StableAbi, Clone, Debug)]
pub struct mod_error {
    pub code: u32,
    pub message: RString,
}

impl mod_error {
    pub fn new(_code: u32, _message: &str) -> Self {
        Self {
            code: _code,
            message: RString::from(_message),
        }
    }
}

pub type mod_result = RResult<(), mod_error>;

#[repr(C)]
#[derive(StableAbi, Clone, Copy)]
pub struct mod_context {
    pub api_major: u16,
    pub api_minor: u16,
    pub abi_major: u16,
    pub abi_minor: u16,
}

impl mod_context {
    pub fn is_compatible(&self) -> bool {
        self.api_major == crate::_mod_api_major && self.abi_major == crate::_mod_abi_major
    }
}

#[repr(C)]
#[derive(StableAbi, Clone, Copy, Debug)]
pub struct mod_frame_context {
    pub delta_seconds: f64,
    pub elapsed_seconds: f64,
    pub frame_index: u64,
}

#[repr(C)]
#[derive(StableAbi, Clone, Copy)]
pub struct mod_functions {
    pub initialize: extern "C" fn(mod_context) -> mod_result,
    pub register: extern "C" fn(mod_context) -> mod_result,
    pub update: extern "C" fn(mod_context, mod_frame_context) -> mod_result,
    pub shutdown: extern "C" fn(mod_context) -> mod_result,
    pub register_app: extern "C" fn(mod_context, *mut c_void) -> mod_result,
}

use abi_stable::library::RootModule;
use abi_stable::sabi_types::VersionStrings;

#[repr(C)]
#[derive(StableAbi)]
#[sabi(kind(Prefix(prefix_ref = mod_module_ref)))]
#[sabi(missing_field(panic))]
pub struct mod_module {
    pub api_major: u16,
    pub api_minor: u16,
    pub abi_major: u16,
    pub abi_minor: u16,
    #[sabi(last_prefix_field)]
    pub functions: mod_functions,
}

impl RootModule for mod_module_ref {
    abi_stable::declare_root_module_statics! {mod_module_ref}

    const BASE_NAME: &'static str = "industrialize_mod";
    const NAME: &'static str = "industrialize_mod";
    const VERSION_STRINGS: VersionStrings = abi_stable::package_version_strings!();
}
