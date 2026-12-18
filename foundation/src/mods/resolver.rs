use std::collections::{HashMap,VecDeque};
use mod_api::version::version;
use semver::{Version,VersionReq};
use crate::mods::discovery::discovered_mod;

#[allow(non_camel_case_types)]

pub enum mod_resolution_error_type {
    missing_dependency,
    duplicate_mod_id,
    incompatible_version,
    invalid_version_requirement,
    cyclic_dependency,
}

pub struct mod_resolution_error {
    pub mod_id: String,
    pub dependency_id: Option<String>,
    pub error_type: mod_resolution_error_type,
    pub message: String,
}

pub struct mod_resolution_report {
    pub load_order: Vec<usize>,
    pub errors: Vec<mod_resolution_error>,
}

fn build_mod_table(_mods: &[discovered_mod]) -> HashMap<String,Vec<usize>> {
    let mut _table = HashMap::new();

    for (_index,_mod) in _mods.iter().enumerate() {
        let _id = _mod.metadata.mod_info.id.clone();

        _table.entry(_id)
            .or_insert_with(Vec::new)
            .push(_index);
    }

    _table
}

fn find_duplicate_mods(
    _table: &HashMap<String,Vec<usize>>
) -> Vec<String> {
    _table.iter()
        .filter(|(_id,_indices)| _indices.len() > 1)
        .map(|(_id,_)| _id.clone())
        .collect()
}

fn validate_dependencies(
    _mods: &[discovered_mod],
    _table: &HashMap<String,Vec<usize>>
) -> Vec<mod_resolution_error> {
    let mut _errors = Vec::new();

    for _mod in _mods {
        let _mod_id = &_mod.metadata.mod_info.id;

        for _dependency in &_mod.metadata.dependencies {
            let Some(_indices) = _table.get(&_dependency.id) else {
                _errors.push(mod_resolution_error {
                    mod_id: _mod_id.clone(),
                    dependency_id: Some(_dependency.id.clone()),
                    error_type: mod_resolution_error_type::missing_dependency,
                    message: format!(
                        "missing dependency: {}",
                        _dependency.id
                    ),
                });

                continue;
            };

            if _indices.len() > 1 {
                continue;
            }

            let _dependency_mod = &_mods[_indices[0]];

            let _installed_version = Version::parse(
                &_dependency_mod.metadata.mod_info.version.to_string()
            );

            let _required_version = VersionReq::parse(&_dependency.version);

            match (_installed_version,_required_version) {
                (Ok(_installed),Ok(_required)) => {
                    if !_required.matches(&_installed) {
                        _errors.push(mod_resolution_error {
                            mod_id: _mod_id.clone(),
                            dependency_id: Some(_dependency.id.clone()),
                            error_type: mod_resolution_error_type::incompatible_version,
                            message: format!(
                                "incompatible dependency version: {}",
                                _dependency.id
                            ),
                        });
                    }
                }
                (_,Err(_)) => {
                    _errors.push(mod_resolution_error {
                        mod_id: _mod_id.clone(),
                        dependency_id: Some(_dependency.id.clone()),
                        error_type: mod_resolution_error_type::invalid_version_requirement,
                        message: format!(
                            "invalid version requirement: {}",
                            _dependency.version
                        ),
                    });
                }
                (Err(_),_) => {}
            }
        }
    }

    _errors
}

pub fn resolve_mods(_mods: &[discovered_mod]) -> mod_resolution_report {
    let _table = build_mod_table(_mods);
    let mut _errors = Vec::new();

    for _duplicate_id in find_duplicate_mods(&_table) {
        _errors.push(mod_resolution_error {
            mod_id: _duplicate_id.clone(),
            dependency_id: None,
            error_type: mod_resolution_error_type::duplicate_mod_id,
            message: format!("duplicate mod ID: {}",_duplicate_id),
        });
    }

    _errors.extend(validate_dependencies(_mods,&_table));

    mod_resolution_report {
        load_order: Vec::new(),
        errors: _errors,
    }
}

fn build_dependency_graph(
    _mods: &[discovered_mod],
    _table: &HashMap<String,Vec<usize>>
) -> (Vec<usize>,Vec<Vec<usize>>) {
    let mut _indegree = vec![0;_mods.len()];
    let mut _dependents = vec![Vec::new();_mods.len()];

    for (_index,_mod) in _mods.iter().enumerate() {
        for _dependency in &_mod.metadata.dependencies {
            let Some(_indices) = _table.get(&_dependency.id) else {
                continue;
            };

            if _indices.len() != 1 {
                continue;
            }

            let _dependency_index = _indices[0];

            _dependents[_dependency_index].push(_index);
            _indegree[_index] += 1;
        }
    }

    (_indegree,_dependents)
}

fn sort_mods(
    _indegree: Vec<usize>,
    _dependents: Vec<Vec<usize>>
) -> Result<Vec<usize>,Vec<usize>> {
    let mut _queue = VecDeque::new();
    let mut _load_order = Vec::new();
    let mut _indegree = _indegree;

    for (_index,_count) in _indegree.iter().enumerate() {
        if *_count == 0 {
            _queue.push_back(_index);
        }
    }

    while let Some(_index) = _queue.pop_front() {
        _load_order.push(_index);

        for _dependent in &_dependents[_index] {
            _indegree[*_dependent] -= 1;

            if _indegree[*_dependent] == 0 {
                _queue.push_back(*_dependent);
            }
        }
    }

    if _load_order.len() == _indegree.len() {
        Ok(_load_order)
    } else {
        let _cyclic_mods = _indegree.iter()
            .enumerate()
            .filter(|(_index,_count)| **_count > 0)
            .map(|(_index,_)| _index)
            .collect();

        Err(_cyclic_mods)
    }
}