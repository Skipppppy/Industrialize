use crate::mods::discovery::{discover_mods, discovered_mod};
use crate::mods::instance::mod_instance_factory;
use crate::mods::loaded::loaded_mod;
use crate::mods::resolver::{mod_resolution_error_type, resolve_mods};
use crate::mods::runtime::mod_runtime_id;
use mod_api::compatibility::mod_compatibility;
use mod_api::conflicts::mod_conflict;
use mod_api::dependencies::mod_dependencies;
use mod_api::metadata::{mod_info, mod_metadata};
use mod_api::mod_type::mod_type;
use mod_api::version::version;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

static _NEXT_TEST_ID: AtomicU64 = AtomicU64::new(0);

fn _metadata(_id: &str) -> mod_metadata {
    mod_metadata {
        mod_info: mod_info {
            id: _id.to_string(),
            name: _id.to_string(),
            version: version::new(0, 0, 1),
            author: "test".to_string(),
            description: "test mod".to_string(),
            mod_type: mod_type::data,
            allow_multiple: false,
        },
        compatibility: mod_compatibility {
            foundation: ">=0.0.1".to_string(),
            api: version::new(1, 1, 0),
            abi: version::new(2, 0, 0),
        },
        dependencies: Vec::new(),
        optional_dependencies: Vec::new(),
        conflicts: Vec::new(),
        native: None,
    }
}

fn _discovered(_metadata: mod_metadata) -> discovered_mod {
    discovered_mod {
        path: PathBuf::from(&_metadata.mod_info.id),
        metadata: _metadata,
    }
}

fn _temp_directory() -> PathBuf {
    let _id = _NEXT_TEST_ID.fetch_add(1, Ordering::Relaxed);
    let _path = std::env::temp_dir().join(format!(
        "industrialize_tests_{}_{}",
        std::process::id(),
        _id
    ));

    std::fs::create_dir_all(&_path).unwrap();
    _path
}

#[test]
fn resolver_loads_dependencies_first() {
    let mut _addon = _metadata("addon");
    _addon.dependencies.push(mod_dependencies {
        id: "industrialize".to_string(),
        version: ">=0.0.1".to_string(),
    });

    let _mods = vec![
        _discovered(_addon),
        _discovered(_metadata("industrialize")),
    ];

    let _report = resolve_mods(&_mods);

    assert!(_report.errors.is_empty());
    assert_eq!(_report.load_order, vec![1, 0]);
}

#[test]
fn resolver_rejects_missing_required_dependency() {
    let mut _addon = _metadata("addon");
    _addon.dependencies.push(mod_dependencies {
        id: "missing".to_string(),
        version: "*".to_string(),
    });

    let _mods = vec![
        _discovered(_metadata("industrialize")),
        _discovered(_addon),
    ];

    let _report = resolve_mods(&_mods);

    assert_eq!(_report.load_order, vec![0]);
    assert!(_report.errors.iter().any(|_error| {
        matches!(
            &_error.error_type,
            mod_resolution_error_type::missing_dependency
        )
    }));
}

#[test]
fn resolver_allows_missing_optional_dependency() {
    let mut _addon = _metadata("addon");
    _addon.optional_dependencies.push(mod_dependencies {
        id: "missing".to_string(),
        version: "*".to_string(),
    });

    let _mods = vec![
        _discovered(_metadata("industrialize")),
        _discovered(_addon),
    ];

    let _report = resolve_mods(&_mods);

    assert!(_report.errors.is_empty());
    assert_eq!(_report.load_order.len(), 2);
}

#[test]
fn resolver_loads_installed_optional_dependency_first() {
    let mut _addon = _metadata("addon");
    _addon.optional_dependencies.push(mod_dependencies {
        id: "library".to_string(),
        version: "*".to_string(),
    });

    let _mods = vec![
        _discovered(_metadata("industrialize")),
        _discovered(_addon),
        _discovered(_metadata("library")),
    ];

    let _report = resolve_mods(&_mods);

    assert!(_report.errors.is_empty());
    assert_eq!(_report.load_order, vec![0, 2, 1]);
}

#[test]
fn resolver_rejects_duplicate_ids() {
    let _mods = vec![
        _discovered(_metadata("industrialize")),
        _discovered(_metadata("addon")),
        _discovered(_metadata("addon")),
    ];

    let _report = resolve_mods(&_mods);

    assert_eq!(_report.load_order, vec![0]);
    assert!(_report.errors.iter().any(|_error| {
        matches!(
            &_error.error_type,
            mod_resolution_error_type::duplicate_mod_id
        )
    }));
}

#[test]
fn resolver_rejects_conflicting_mods() {
    let mut _first = _metadata("first");
    _first.conflicts.push(mod_conflict {
        id: "second".to_string(),
    });

    let _mods = vec![
        _discovered(_metadata("industrialize")),
        _discovered(_first),
        _discovered(_metadata("second")),
    ];

    let _report = resolve_mods(&_mods);

    assert_eq!(_report.load_order, vec![0]);
    assert!(_report.errors.iter().any(|_error| {
        matches!(
            &_error.error_type,
            mod_resolution_error_type::conflicting_mod
        )
    }));
}

#[test]
fn resolver_rejects_cyclic_dependencies() {
    let mut _first = _metadata("first");
    _first.dependencies.push(mod_dependencies {
        id: "second".to_string(),
        version: "*".to_string(),
    });

    let mut _second = _metadata("second");
    _second.dependencies.push(mod_dependencies {
        id: "first".to_string(),
        version: "*".to_string(),
    });

    let _mods = vec![
        _discovered(_metadata("industrialize")),
        _discovered(_first),
        _discovered(_second),
    ];

    let _report = resolve_mods(&_mods);

    assert_eq!(_report.load_order, vec![0]);
    assert!(_report.errors.iter().any(|_error| {
        matches!(
            &_error.error_type,
            mod_resolution_error_type::cyclic_dependency
        )
    }));
}

#[test]
fn resolver_keeps_base_mod_first() {
    let _mods = vec![
        _discovered(_metadata("addon")),
        _discovered(_metadata("industrialize")),
        _discovered(_metadata("library")),
    ];

    let _report = resolve_mods(&_mods);

    assert!(_report.errors.is_empty());
    assert_eq!(_report.load_order.first(), Some(&1));
}

#[test]
fn resolver_rejects_missing_base_mod() {
    let _mods = vec![
        _discovered(_metadata("addon")),
        _discovered(_metadata("library")),
    ];

    let _report = resolve_mods(&_mods);

    assert!(!_report.errors.is_empty());
    assert!(_report.load_order.is_empty());
}

#[test]
fn discovery_reads_mod_manifest() {
    let _root = _temp_directory();
    let _mod_path = _root.join("industrialize");

    std::fs::create_dir_all(&_mod_path).unwrap();

    let _content = toml::to_string(&_metadata("industrialize")).unwrap();
    std::fs::write(_mod_path.join("mod.toml"), _content).unwrap();

    let _report = discover_mods(&_root).unwrap();

    assert_eq!(_report.mods.len(), 1);
    assert!(_report.errors.is_empty());
    assert_eq!(_report.mods[0].metadata.mod_info.id, "industrialize");

    std::fs::remove_dir_all(_root).unwrap();
}

#[test]
fn discovery_skips_invalid_manifest() {
    let _root = _temp_directory();
    let _mod_path = _root.join("invalid");

    std::fs::create_dir_all(&_mod_path).unwrap();
    std::fs::write(_mod_path.join("mod.toml"), "invalid = [").unwrap();

    let _report = discover_mods(&_root).unwrap();

    assert!(_report.mods.is_empty());
    assert_eq!(_report.errors.len(), 1);

    std::fs::remove_dir_all(_root).unwrap();
}

#[test]
fn discovery_skips_directory_without_manifest() {
    let _root = _temp_directory();
    let _mod_path = _root.join("without_manifest");

    std::fs::create_dir_all(&_mod_path).unwrap();

    let _report = discover_mods(&_root).unwrap();

    assert!(_report.mods.is_empty());

    std::fs::remove_dir_all(_root).unwrap();
}

#[test]
fn instance_factory_reserves_runtime_id_zero_for_base() {
    let mut _factory = mod_instance_factory::new();
    let _base = _discovered(_metadata("industrialize"));
    let _addon = _discovered(_metadata("addon"));

    let _base_instance = _factory.create_base_instance(&_base).unwrap();
    let _addon_instance = _factory.create_instance(&_addon).unwrap();

    assert_eq!(_base_instance.runtime_id, mod_runtime_id(0));
    assert_eq!(_addon_instance.runtime_id, mod_runtime_id(1));
}

#[test]
fn instance_factory_assigns_unique_runtime_ids() {
    let mut _factory = mod_instance_factory::new();

    let _base = _discovered(_metadata("industrialize"));
    let _first = _discovered(_metadata("first"));
    let _second = _discovered(_metadata("second"));
    let _third = _discovered(_metadata("third"));

    let _base_instance = _factory.create_base_instance(&_base).unwrap();
    let _first_instance = _factory.create_instance(&_first).unwrap();
    let _second_instance = _factory.create_instance(&_second).unwrap();
    let _third_instance = _factory.create_instance(&_third).unwrap();

    assert_eq!(_base_instance.runtime_id, mod_runtime_id(0));
    assert_eq!(_first_instance.runtime_id, mod_runtime_id(1));
    assert_eq!(_second_instance.runtime_id, mod_runtime_id(2));
    assert_eq!(_third_instance.runtime_id, mod_runtime_id(3));
}