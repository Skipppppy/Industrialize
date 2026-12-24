
use crate::mods::discovery::{discover_mods, discovered_mod};
use crate::mods::instance::mod_instance_factory;
use crate::mods::loaded::loaded_mod;
use crate::mods::loader::{load_mods, mod_loading_error};
use crate::mods::registry::{mod_registry, mod_registry_error};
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
fn registry_registers_and_finds_mods() {
    let _metadata = _metadata("industrialize");

    let _loaded = loaded_mod {
        runtime_id: mod_runtime_id(0),
        path: PathBuf::from("industrialize"),
        metadata: _metadata,
        command_namespace: "industrialize".to_string(),
        native: None,
    };

    let mut _registry = mod_registry::new();

    assert!(_registry.register(_loaded).is_ok());
    assert_eq!(_registry.len(), 1);
    assert!(_registry.get_by_namespace("industrialize").is_some());
    assert!(_registry.get_by_runtime_id(mod_runtime_id(0)).is_some());
}

#[test]
fn registry_rejects_duplicate_runtime_id() {
    let mut _registry = mod_registry::new();

    let _first = loaded_mod {
        runtime_id: mod_runtime_id(1),
        path: PathBuf::from("first"),
        metadata: _metadata("first"),
        command_namespace: "first".to_string(),
        native: None,
    };

    let _second = loaded_mod {
        runtime_id: mod_runtime_id(1),
        path: PathBuf::from("second"),
        metadata: _metadata("second"),
        command_namespace: "second".to_string(),
        native: None,
    };

    assert!(_registry.register(_first).is_ok());
    assert!(matches!(
        _registry.register(_second),
        Err(mod_registry_error::duplicate_runtime_id)
    ));
}

#[test]
fn registry_shutdown_order_is_reversed() {
    let mut _registry = mod_registry::new();

    for _id in 0..3 {
        let _loaded = loaded_mod {
            runtime_id: mod_runtime_id(_id),
            path: PathBuf::from(format!("mod_{}", _id)),
            metadata: _metadata(&format!("mod_{}", _id)),
            command_namespace: format!("mod_{}", _id),
            native: None,
        };

        _registry.register(_loaded).unwrap();
    }

    assert_eq!(
        _registry.shutdown_order(),
        vec![mod_runtime_id(2), mod_runtime_id(1), mod_runtime_id(0)]
    );
}

#[test]
fn registry_unregister_removes_mod() {
    let mut _registry = mod_registry::new();

    _registry
        .register(loaded_mod {
            runtime_id: mod_runtime_id(1),
            path: PathBuf::from("addon"),
            metadata: _metadata("addon"),
            command_namespace: "addon".to_string(),
            native: None,
        })
        .unwrap();

    let _removed = _registry.unregister(mod_runtime_id(1));

    assert!(_removed.is_some());
    assert!(_registry.is_empty());
    assert!(_registry.get_by_namespace("addon").is_none());
}

#[test]
fn loader_requires_base_mod() {
    let _mods = vec![_discovered(_metadata("addon"))];

    assert!(matches!(
        load_mods(&_mods),
        Err(mod_loading_error::base_mod_missing)
    ));
}

#[test]
fn loader_loads_base_mod() {
    let _mods = vec![_discovered(_metadata("industrialize"))];

    let _registry = load_mods(&_mods).unwrap();

    assert_eq!(_registry.len(), 1);
    assert!(_registry.get_by_runtime_id(mod_runtime_id(0)).is_some());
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
fn instance_factory_reserves_runtime_id_zero_for_base() {
    let mut _factory = mod_instance_factory::new();
    let _base = _discovered(_metadata("industrialize"));
    let _addon = _discovered(_metadata("addon"));

    let _base_instance = _factory.create_base_instance(&_base).unwrap();
    let _addon_instance = _factory.create_instance(&_addon).unwrap();

    assert_eq!(_base_instance.runtime_id, mod_runtime_id(0));
    assert_eq!(_addon_instance.runtime_id, mod_runtime_id(1));
}
