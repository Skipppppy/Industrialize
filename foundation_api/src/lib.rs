use abi_stable::external_types::RMutex;
use abi_stable::library::RootModule;
use abi_stable::std_types::{RArc, RBox, RResult, RString, RVec};
use abi_stable::{StableAbi, sabi_trait};

pub mod platform;

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(StableAbi)]
pub struct foundation_version {
    pub _major: u32,
    pub _minor: u32,
}

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(StableAbi)]
pub struct registry_error {
    pub _code: u32,
    pub _message: RString,
}

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(StableAbi)]
pub struct registry_entry {
    pub _runtime_id: u64,
    pub _manifest_id: RString,
    pub _namespace: RString,
}

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(StableAbi)]
pub struct runtime_error {
    pub _code: u32,
    pub _message: RString,
}

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(StableAbi)]
pub struct runtime_shutdown_error {
    pub _runtime_id: u64,
    pub _code: u32,
}

#[allow(non_local_definitions)]
#[allow(non_camel_case_types)]
#[sabi_trait]
pub trait foundation_interface: Send + Sync {
    fn get_version(&self) -> foundation_version;
}

#[allow(non_local_definitions)]
#[allow(non_camel_case_types)]
#[sabi_trait]
pub trait coordinator_interface: Send + Sync {
    fn initialize(
        &mut self,
        _mods_path: RString,
        _config_path: RString,
        _stop_requested: RArc<RMutex<bool>>,
    ) -> RResult<(), runtime_error>;

    fn run(&mut self) -> RResult<(), runtime_error>;

    fn is_running(&self) -> bool;

    fn has_finished(&self) -> bool;

    fn shutdown(&mut self) -> RVec<runtime_shutdown_error>;
}

#[allow(non_local_definitions)]
#[allow(non_camel_case_types)]
#[sabi_trait]
pub trait runtime_interface: Send + Sync {
    fn initialize(
        &mut self,
        _mods_path: RString,
        _config_path: RString,
        _stop_requested: RArc<RMutex<bool>>,
        _registry: registry_interface_TO<'static, RBox<()>>,
    ) -> RResult<(), runtime_error>;

    fn run(&mut self) -> RResult<(), runtime_error>;

    fn is_running(&self) -> bool;

    fn has_finished(&self) -> bool;

    fn shutdown(&mut self) -> RVec<runtime_shutdown_error>;
}

#[allow(non_local_definitions)]
#[allow(non_camel_case_types)]
#[sabi_trait]
pub trait registry_interface: Send + Sync {
    fn register(
        &mut self,
        _runtime_id: u64,
        _manifest_id: RString,
        _namespace: RString,
    ) -> RResult<(), registry_error>;

    fn unregister(&mut self, _runtime_id: u64) -> RResult<(), registry_error>;

    fn contains_runtime_id(&self, _runtime_id: u64) -> bool;

    fn find_runtime_id_by_namespace(&self, _namespace: RString) -> RResult<u64, registry_error>;

    fn get_load_order(&self) -> RVec<u64>;

    fn get_entry(&self, _runtime_id: u64) -> RResult<registry_entry, registry_error>;

    fn get_count(&self) -> u64;
}

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(StableAbi)]
#[sabi(kind(Prefix(prefix_ref = foundation_root_module_Ref)))]
pub struct foundation_root_module {
    pub get_version: extern "C" fn() -> foundation_version,
    #[sabi(last_prefix_field)]
    pub create_runtime:
        extern "C" fn() -> RResult<coordinator_interface_TO<'static, RBox<()>>, runtime_error>,
}

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(StableAbi)]
#[sabi(kind(Prefix(prefix_ref = runtime_root_module_Ref)))]
pub struct runtime_root_module {
    #[sabi(last_prefix_field)]
    pub create_runtime: extern "C" fn() -> runtime_interface_TO<'static, RBox<()>>,
}

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(StableAbi)]
#[sabi(kind(Prefix(prefix_ref = registry_root_module_Ref)))]
pub struct registry_root_module {
    pub get_version: extern "C" fn() -> foundation_version,
    #[sabi(last_prefix_field)]
    pub create_registry: extern "C" fn() -> registry_interface_TO<'static, RBox<()>>,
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

impl RootModule for runtime_root_module_Ref {
    abi_stable::declare_root_module_statics! {
        runtime_root_module_Ref
    }

    const BASE_NAME: &'static str = "foundation_runtime";
    const NAME: &'static str = "foundation_runtime";
    const VERSION_STRINGS: abi_stable::sabi_types::VersionStrings =
        abi_stable::package_version_strings!();
}

impl RootModule for registry_root_module_Ref {
    abi_stable::declare_root_module_statics! {
        registry_root_module_Ref
    }

    const BASE_NAME: &'static str = "foundation_registry";
    const NAME: &'static str = "foundation_registry";
    const VERSION_STRINGS: abi_stable::sabi_types::VersionStrings =
        abi_stable::package_version_strings!();
}
