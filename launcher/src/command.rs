use crate::MenuState;
use foundation::mods::loader::mod_loading_error;
use foundation::runtime::{foundation_runtime, foundation_runtime_error};
use serde::Deserialize;

pub enum Command {
    Exit,
    Continue,
    Settings,
    Info,
    Help,
    Launch,
    Stop,
    Status,
}

#[derive(Deserialize)]
struct root_config {
    #[serde(rename = "workspace")]
    _workspace: workspace_config,
}

#[derive(Deserialize)]
struct workspace_config {
    #[serde(rename = "metadata")]
    _metadata: metadata_config,
}

#[derive(Deserialize)]
struct metadata_config {
    #[serde(rename = "industrialize")]
    _industrialize: industrialize_info,
}

#[derive(Deserialize)]
struct industrialize_info {
    #[serde(rename = "display_name")]
    _display_name: String,
    #[serde(rename = "developer")]
    _developer: String,
    #[serde(rename = "engine")]
    _engine: String,
    #[serde(rename = "engine_version")]
    _engine_version: String,
}

pub fn _enter_key(
    _value: &mut String,
    _output: &mut Vec<String>,
    _scroll: &mut i32,
    _menu_state: &mut MenuState,
    _foundation_runtime: &mut Option<foundation_runtime>,
) -> bool {
    _output.push(format!("> {}", _value));

    if _output.len() > 100 {
        _output.remove(0);
    }

    let _command = _command_parse(_value);

    let _should_exit =
        _command_execute(_command, _output, _value, _menu_state, _foundation_runtime);

    _value.clear();
    *_scroll = i32::MAX;

    _should_exit
}

pub fn _command_parse(_value: &str) -> Option<(Command, Vec<&str>)> {
    let mut _parts = _value.split_whitespace();
    let _command = _parts.next().unwrap_or("");
    let _arguments = _parts.collect::<Vec<&str>>();

    let _command = match _command {
        "exit" => Some(Command::Exit),
        "continue" => Some(Command::Continue),
        "settings" => Some(Command::Settings),
        "info" => Some(Command::Info),
        "help" => Some(Command::Help),
        "launch" => Some(Command::Launch),
        "stop" => Some(Command::Stop),
        "status" => Some(Command::Status),
        _ => None,
    };

    _command.map(|_command| (_command, _arguments))
}

pub fn _command_execute(
    _command: Option<(Command, Vec<&str>)>,
    _output: &mut Vec<String>,
    _value: &str,
    _menu_state: &mut MenuState,
    _foundation_runtime: &mut Option<foundation_runtime>,
) -> bool {
    match _command {
        Some((Command::Exit, _)) => true,
        Some((Command::Continue, _)) => false,
        Some((Command::Settings, _)) => {
            *_menu_state = MenuState::Settings;
            false
        }
        Some((Command::Info, _)) => {
            let _info_text = include_str!("../../Cargo.toml");

            match toml::from_str::<root_config>(_info_text) {
                Ok(_config) => {
                    let _info = &_config._workspace._metadata._industrialize;

                    _output.push(format!("game: {}", _info._display_name));
                    _output.push(format!("v.game: {}", env!("CARGO_PKG_VERSION")));
                    _output.push(format!("dev.game: {}", _info._developer));
                    _output.push(format!("engine: {}", _info._engine));
                    _output.push(format!("v.engine: {}", _info._engine_version));
                }
                Err(_error) => {
                    _output.push(format!("failed to read game info: {}", _error));
                }
            }

            false
        }
        Some((Command::Help, _)) => {
            _output.push("available commands:".to_string());
            _output.push("├ exit - exit the application".to_string());
            _output.push("├ continue - continue to the next step".to_string());
            _output.push("├ settings - open the settings menu".to_string());
            _output.push("├ info - display information about the application".to_string());
            _output.push("├ launch - start the game".to_string());
            _output.push("├ stop - stop the running game".to_string());
            _output.push("└ status - check the game status".to_string());
            false
        }
        Some((Command::Launch, _)) => {
            if let Some(_runtime) = _foundation_runtime.as_ref() {
                if _runtime.is_shutdown() {
                    _output.push(
                        "game session has ended; restart launcher to launch again".to_string(),
                    );
                } else {
                    _output.push("game is already initialized".to_string());
                }

                return false;
            }

            let _executable_dir = match std::env::current_exe()
                .ok()
                .and_then(|_path| _path.parent().map(|_parent| _parent.to_path_buf()))
            {
                Some(_directory) => _directory,
                None => {
                    _output.push("failed to locate launcher directory".to_string());
                    return false;
                }
            };

            let _installed_path = _executable_dir.join("modification");

            let _mods_path = if _installed_path.is_dir() {
                _installed_path
            } else if cfg!(debug_assertions) {
                std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                    .parent()
                    .unwrap()
                    .join("modification")
            } else {
                _installed_path
            };

            if !_mods_path.is_dir() {
                _output.push(format!(
                    "modification directory not found: {}",
                    _mods_path.display()
                ));
                return false;
            }

            match foundation_runtime::initialize(&_mods_path) {
                Ok(mut _runtime) => match _runtime.run() {
                    Ok(()) => {
                        *_foundation_runtime = Some(_runtime);
                        _output.push("game started".to_string());
                    }
                    Err(_error) => {
                        let _errors = _runtime.shutdown();
                        _output.push(format!("game launch failed: {}", _error));

                        for (_runtime_id, _shutdown_error) in _errors {
                            _output.push(format!(
                                "mod {:?} shutdown failed: {:?}",
                                _runtime_id, _shutdown_error
                            ));
                        }
                    }
                },
                Err(_error) => {
                    let _message = match _error {
                        foundation_runtime_error::mod_loading_failed(_error) => match _error {
                            mod_loading_error::base_mod_missing => {
                                "Base Mod industrialize not found".to_string()
                            }
                            mod_loading_error::resolution_failed(_errors) => {
                                format!("mod resolution failed: {} error(s)", _errors.len())
                            }
                            mod_loading_error::instance_creation_failed(_) => {
                                "mod instance creation failed".to_string()
                            }
                            mod_loading_error::registration_failed(_) => {
                                "mod registration failed".to_string()
                            }
                            mod_loading_error::discovery_failed(_error) => {
                                format!("mod discovery failed: {}", _error)
                            }
                            mod_loading_error::native_failed(_error) => {
                                format!("native mod loading failed: {:?}", _error)
                            }
                        },
                        foundation_runtime_error::base_mod_instance_missing => {
                            "base Mod instance not found in registry".to_string()
                        }
                        foundation_runtime_error::item_data_loading_failed(_error) => {
                            format!("item data loading failed: {:?}", _error)
                        }
                    };

                    _output.push(_message);
                }
            }

            false
        }
        Some((Command::Stop, _)) => {
            if let Some(_runtime) = _foundation_runtime.as_mut() {
                if _runtime.is_shutdown() {
                    _output.push("game is already stopped".to_string());
                } else {
                    let _errors = _runtime.shutdown();

                    for (_runtime_id, _error) in _errors {
                        _output.push(format!(
                            "mod {:?} shutdown failed: {:?}",
                            _runtime_id, _error
                        ));
                    }

                    _output.push("game stopped".to_string());
                }
            } else {
                _output.push("no game is currently running".to_string());
            }

            false
        }
        Some((Command::Status, _)) => {
            match _foundation_runtime.as_ref() {
                Some(_runtime) if _runtime.is_running() => {
                    _output.push("game is currently running".to_string());
                }
                Some(_runtime) if _runtime.is_shutdown() => {
                    _output.push("game is stopped".to_string());
                }
                Some(_) => {
                    _output.push("game window has closed".to_string());
                }
                None => {
                    _output.push("no game is currently running".to_string());
                }
            }

            false
        }
        None => {
            _output.push(format!(
                "unknown command: \"{}\". Type \"help\" for a list of commands.",
                _value
            ));
            false
        }
    }
}
