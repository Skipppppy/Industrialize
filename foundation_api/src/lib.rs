use abi_stable::{StableAbi,sabi_trait};
use abi_stable::library::RootModule;

#[repr(C)]
#[derive(StableAbi)]
pub struct foundation_version {
    pub _major: u32,
    pub _minor: u32,
}

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(StableAbi)]
#[sabi(kind(Prefix(prefix_ref = foundation_root_module_Ref)))]
pub struct foundation_root_module {
    #[sabi(last_prefix_field)]
    pub get_version: extern "C" fn() -> foundation_version,
}

#[allow(non_local_definitions)]
#[allow(non_camel_case_types)]
#[sabi_trait]
pub trait foundation_interface: Send + Sync {
    fn get_version(&self) -> foundation_version;
}

impl RootModule for foundation_root_module_Ref {
    abi_stable::declare_root_module_statics! {
        foundation_root_module_Ref
    }

    const BASE_NAME: &'static str = "foundation";
    const NAME: &'static str = "foundation";
    const VERSION_STRINGS: abi_stable::sabi_types::VersionStrings =
        abi_stable::package_version_strings!();
}