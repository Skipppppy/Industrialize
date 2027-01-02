use crate::mods::discovery::discovered_mod;
use semver::{Version, VersionReq};
use std::collections::{BTreeSet, HashMap};

#[allow(non_camel_case_types)]
#[derive(Debug)]
pub enum mod_resolution_error_type {
    invalid_installed_version,
    missing_dependency,
    duplicate_mod_id,
    incompatible_version,
    invalid_version_requirement,
    cyclic_dependency,
    conflicting_mod,
    base_mod_has_dependencies,
}

#[allow(non_camel_case_types)]
#[derive(Debug)]
pub struct mod_resolution_error {
    pub mod_id: String,
    pub dependency_id: Option<String>,
    pub error_type: mod_resolution_error_type,
    pub message: String,
}

#[allow(non_camel_case_types)]
pub struct mod_resolution_report {
    pub load_order: Vec<usize>,
    pub errors: Vec<mod_resolution_error>,
}

fn build_mod_table(_mods: &[discovered_mod]) -> HashMap<String, Vec<usize>> {
    let mut _table = HashMap::new();

    for (_index, _mod) in _mods.iter().enumerate() {
        let _id = _mod.metadata.mod_info.id.clone();
        _table.entry(_id).or_insert_with(Vec::new).push(_index);
    }

    _table
}

fn validate_dependencies(
    _mods: &[discovered_mod],
    _table: &HashMap<String, Vec<usize>>,
    _invalid: &mut [bool],
) -> Vec<mod_resolution_error> {
    let mut _errors = Vec::new();

    for (_index, _mod) in _mods.iter().enumerate() {
        let _mod_id = &_mod.metadata.mod_info.id;

        for (_dependencies, _optional) in [
            (&_mod.metadata.dependencies, false),
            (&_mod.metadata.optional_dependencies, true),
        ] {
            for _dependency in _dependencies {
                let _required_version = match VersionReq::parse(&_dependency.version) {
                    Ok(_version) => _version,
                    Err(_) => {
                        _invalid[_index] = true;
                        _errors.push(mod_resolution_error {
                            mod_id: _mod_id.clone(),
                            dependency_id: Some(_dependency.id.clone()),
                            error_type: mod_resolution_error_type::invalid_version_requirement,
                            message: format!(
                                "invalid version requirement: {}",
                                _dependency.version
                            ),
                        });
                        continue;
                    }
                };

                let Some(_indices) = _table.get(&_dependency.id) else {
                    if !_optional {
                        _invalid[_index] = true;
                        _errors.push(mod_resolution_error {
                            mod_id: _mod_id.clone(),
                            dependency_id: Some(_dependency.id.clone()),
                            error_type: mod_resolution_error_type::missing_dependency,
                            message: format!("missing dependency: {}", _dependency.id),
                        });
                    }
                    continue;
                };

                if _indices.len() > 1 {
                    _invalid[_index] = true;
                    _errors.push(mod_resolution_error {
                        mod_id: _mod_id.clone(),
                        dependency_id: Some(_dependency.id.clone()),
                        error_type: mod_resolution_error_type::duplicate_mod_id,
                        message: format!("ambiguous dependency: {}", _dependency.id),
                    });
                    continue;
                }

                let _dependency_mod = &_mods[_indices[0]];

                let _installed_version =
                    match Version::parse(&_dependency_mod.metadata.mod_info.version.to_string()) {
                        Ok(_version) => _version,
                        Err(_) => {
                            _invalid[_index] = true;
                            _errors.push(mod_resolution_error {
                                mod_id: _mod_id.clone(),
                                dependency_id: Some(_dependency.id.clone()),
                                error_type: mod_resolution_error_type::invalid_installed_version,
                                message: format!("invalid installed version: {}", _dependency.id),
                            });
                            continue;
                        }
                    };

                if !_required_version.matches(&_installed_version) {
                    _invalid[_index] = true;
                    _errors.push(mod_resolution_error {
                        mod_id: _mod_id.clone(),
                        dependency_id: Some(_dependency.id.clone()),
                        error_type: mod_resolution_error_type::incompatible_version,
                        message: format!("incompatible dependency version: {}", _dependency.id),
                    });
                }
            }
        }
    }

    _errors
}

fn validate_conflicts(
    _mods: &[discovered_mod],
    _invalid: &mut [bool],
) -> Vec<mod_resolution_error> {
    let mut _errors = Vec::new();

    for (_index, _mod) in _mods.iter().enumerate() {
        for _conflict in &_mod.metadata.conflicts {
            for (_other_index, _other_mod) in _mods.iter().enumerate() {
                if _index == _other_index {
                    continue;
                }

                if _other_mod.metadata.mod_info.id == _conflict.id {
                    _invalid[_index] = true;
                    _invalid[_other_index] = true;

                    _errors.push(mod_resolution_error {
                        mod_id: _mod.metadata.mod_info.id.clone(),
                        dependency_id: Some(_conflict.id.clone()),
                        error_type: mod_resolution_error_type::conflicting_mod,
                        message: format!(
                            "mod {} conflicts with installed mod {}",
                            _mod.metadata.mod_info.id, _conflict.id
                        ),
                    });
                }
            }
        }
    }

    _errors
}

fn propagate_invalid_dependencies(
    _mods: &[discovered_mod],
    _table: &HashMap<String, Vec<usize>>,
    _invalid: &mut [bool],
) -> Vec<mod_resolution_error> {
    let mut _errors = Vec::new();

    loop {
        let mut _changed = false;

        for (_index, _mod) in _mods.iter().enumerate() {
            if _invalid[_index] {
                continue;
            }

            for _dependency in &_mod.metadata.dependencies {
                let Some(_indices) = _table.get(&_dependency.id) else {
                    continue;
                };

                if _indices.len() != 1 {
                    continue;
                }

                let _dependency_index = _indices[0];

                if _invalid[_dependency_index] {
                    _invalid[_index] = true;
                    _changed = true;

                    _errors.push(mod_resolution_error {
                        mod_id: _mod.metadata.mod_info.id.clone(),
                        dependency_id: Some(_dependency.id.clone()),
                        error_type: mod_resolution_error_type::missing_dependency,
                        message: format!("required dependency was skipped: {}", _dependency.id),
                    });

                    break;
                }
            }
        }

        if !_changed {
            break;
        }
    }

    _errors
}

fn build_dependency_graph(
    _mods: &[discovered_mod],
    _table: &HashMap<String, Vec<usize>>,
    _invalid: &[bool],
) -> (Vec<usize>, Vec<Vec<usize>>) {
    let mut _indegree = vec![0; _mods.len()];
    let mut _dependents = vec![Vec::new(); _mods.len()];

    for (_index, _mod) in _mods.iter().enumerate() {
        if _invalid[_index] {
            continue;
        }

        let mut _dependency_indices = BTreeSet::new();

        for _dependency in _mod
            .metadata
            .dependencies
            .iter()
            .chain(&_mod.metadata.optional_dependencies)
        {
            let Some(_indices) = _table.get(&_dependency.id) else {
                continue;
            };

            if _indices.len() != 1 {
                continue;
            }

            let _dependency_index = _indices[0];

            if _invalid[_dependency_index] {
                continue;
            }

            _dependency_indices.insert(_dependency_index);
        }

        for _dependency_index in _dependency_indices {
            _dependents[_dependency_index].push(_index);
            _indegree[_index] += 1;
        }
    }

    (_indegree, _dependents)
}

fn sort_mods(
    _mods: &[discovered_mod],
    _indegree: Vec<usize>,
    _dependents: Vec<Vec<usize>>,
    _invalid: &[bool],
) -> (Vec<usize>, Vec<usize>) {
    let mut _ready = BTreeSet::new();
    let mut _load_order = Vec::new();
    let mut _indegree = _indegree;

    for (_index, _count) in _indegree.iter().enumerate() {
        if !_invalid[_index] && *_count == 0 {
            let _is_base = _mods[_index].metadata.mod_info.id == "industrialize";
            _ready.insert((
                !_is_base,
                _mods[_index].metadata.mod_info.id.clone(),
                _index,
            ));
        }
    }

    while let Some((_is_base, _id, _index)) = _ready.pop_first() {
        _load_order.push(_index);

        for _dependent in &_dependents[_index] {
            _indegree[*_dependent] -= 1;

            if _indegree[*_dependent] == 0 {
                let _is_base = _mods[*_dependent].metadata.mod_info.id == "industrialize";

                _ready.insert((
                    !_is_base,
                    _mods[*_dependent].metadata.mod_info.id.clone(),
                    *_dependent,
                ));
            }
        }
    }

    let _blocked = _indegree
        .iter()
        .enumerate()
        .filter(|(_index, _count)| !_invalid[*_index] && **_count > 0)
        .map(|(_index, _)| _index)
        .collect();

    (_load_order, _blocked)
}

pub fn resolve_mods(_mods: &[discovered_mod]) -> mod_resolution_report {
    let _table = build_mod_table(_mods);
    let mut _invalid = vec![false; _mods.len()];
    let mut _errors = Vec::new();

    if !_table.contains_key("industrialize") {
        _errors.push(mod_resolution_error {
            mod_id: "industrialize".to_string(),
            dependency_id: None,
            error_type: mod_resolution_error_type::missing_dependency,
            message: "base mod is missing: industrialize".to_string(),
        });

        return mod_resolution_report {
            load_order: Vec::new(),
            errors: _errors,
        };
    }

    for (_id, _indices) in &_table {
        if _indices.len() > 1 {
            for _index in _indices {
                _invalid[*_index] = true;
            }

            _errors.push(mod_resolution_error {
                mod_id: _id.clone(),
                dependency_id: None,
                error_type: mod_resolution_error_type::duplicate_mod_id,
                message: format!("duplicate mod ID: {}", _id),
            });
        }
    }

    for (_index, _mod) in _mods.iter().enumerate() {
        if _mod.metadata.mod_info.id != "industrialize" {
            continue;
        }

        let _has_required_dependencies = !_mod.metadata.dependencies.is_empty();

        let _has_installed_optional_dependencies = _mod
            .metadata
            .optional_dependencies
            .iter()
            .any(|_dependency| _table.contains_key(&_dependency.id));

        if _has_required_dependencies || _has_installed_optional_dependencies {
            _invalid[_index] = true;

            _errors.push(mod_resolution_error {
                mod_id: "industrialize".to_string(),
                dependency_id: None,
                error_type: mod_resolution_error_type::base_mod_has_dependencies,
                message: "base mod must not depend on other mods".to_string(),
            });
        }
    }

    _errors.extend(validate_dependencies(_mods, &_table, &mut _invalid));
    _errors.extend(validate_conflicts(_mods, &mut _invalid));
    _errors.extend(propagate_invalid_dependencies(
        _mods,
        &_table,
        &mut _invalid,
    ));

    let (_indegree, _dependents) = build_dependency_graph(_mods, &_table, &_invalid);

    let (_load_order, _blocked) = sort_mods(_mods, _indegree, _dependents, &_invalid);

    for _index in _blocked {
        _invalid[_index] = true;

        _errors.push(mod_resolution_error {
            mod_id: _mods[_index].metadata.mod_info.id.clone(),
            dependency_id: None,
            error_type: mod_resolution_error_type::cyclic_dependency,
            message: format!(
                "cyclic or blocked dependency: {}",
                _mods[_index].metadata.mod_info.id
            ),
        });
    }

    mod_resolution_report {
        load_order: _load_order
            .into_iter()
            .filter(|_index| !_invalid[*_index])
            .collect(),
        errors: _errors,
    }
}
