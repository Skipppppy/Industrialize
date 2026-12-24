use crate::MenuState;
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

pub enum CommandType {
    Exit,
    Continue,
    Settings,
    Info,
    Help,
    Launch,
    Stop,
    Status,
}

#[derive(serde::Deserialize)]
struct root_config {
    #[serde(rename = "workspace")]
    _workspace: workspace_config,
}

#[derive(serde::Deserialize)]
struct workspace_config {
    #[serde(rename = "metadata")]
    _metadata: metadata_config,
}

#[derive(serde::Deserialize)]
struct metadata_config {
    #[serde(rename = "industrialize")]
    _industrialize: industrialize_info,
}

#[derive(serde::Deserialize)]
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
    _child: &mut Option<Child>,
) -> bool {
    _output.push(format!("> {}", _value));

    if _output.len() > 100 {
        _output.remove(0);
    }

    let _command = _command_parse(_value);

    let _should_exit = _command_execute(_command, _output, _value, _menu_state, _child);

    _value.clear();
    *_scroll = i32::MAX;

    _should_exit
}

pub fn _command_parse(_value: &str) -> Option<(CommandType, Vec<&str>)> {
    let mut _parts = _value.split_whitespace();
    let _command = _parts.next().unwrap_or("");
    let _arguments = _parts.collect::<Vec<&str>>();

    let _command = match _command {
        "exit" => Some(CommandType::Exit),
        "continue" => Some(CommandType::Continue),
        "settings" => Some(CommandType::Settings),
        "info" => Some(CommandType::Info),
        "help" => Some(CommandType::Help),
        "launch" => Some(CommandType::Launch),
        "stop" => Some(CommandType::Stop),
        "status" => Some(CommandType::Status),
        _ => None,
    };

    _command.map(|_command| (_command, _arguments))
}

pub fn _command_execute(
    _command: Option<(CommandType, Vec<&str>)>,
    _output: &mut Vec<String>,
    _value: &str,
    _menu_state: &mut MenuState,
    _child: &mut Option<Child>,
) -> bool {
    match _command {
        Some((CommandType::Exit, _)) => true,
        Some((CommandType::Continue, _)) => false,
        Some((CommandType::Settings, _)) => {
            *_menu_state = MenuState::Settings;
            false
        }
        Some((CommandType::Info, _)) => {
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
        Some((CommandType::Help, _)) => {
            _output.push("available commands:".to_string());
            _output.push("├ exit - exit the application".to_string());
            _output.push("├ continue - continue to the next step".to_string());
            _output.push("├ settings - open the settings menu".to_string());
            _output.push("├ info - display information about the application".to_string());
            _output.push("├ launch - start the game".to_string());
            _output.push("├ stop - stop the game process".to_string());
            _output.push("└ status - check the game status".to_string());
            false
        }
        Some((CommandType::Launch, _)) => {
            if let Some(_current_child) = _child.as_mut() {
                match _current_child.try_wait() {
                    Ok(None) => {
                        _output.push("game is already running".to_string());
                        return false;
                    }
                    Ok(Some(_status)) => {
                        *_child = None;
                    }
                    Err(_error) => {
                        _output.push(format!("failed to check game process: {}", _error));
                        *_child = None;
                    }
                }
            }

            let _exe_path = match std::env::current_exe() {
                Ok(_path) => _path,
                Err(_error) => {
                    _output.push(format!("failed to locate launcher: {}", _error));
                    return false;
                }
            };

            let _exe_dir = match _exe_path.parent() {
                Some(_directory) => _directory,
                None => {
                    _output.push("failed to locate launcher directory".to_string());
                    return false;
                }
            };

            let _installed_path = _exe_dir.join("modification");

            let _mods_path = if _installed_path.is_dir() {
                _installed_path
            } else if cfg!(debug_assertions) {
                match PathBuf::from(env!("CARGO_MANIFEST_DIR")).parent() {
                    Some(_parent) => _parent.join("modification"),
                    None => _installed_path,
                }
            } else {
                _installed_path
            };

            if !_mods_path.is_dir() {
                _output.push(format!(
                    "modification directory not found: {}",
                    _mods_path.display(),
                ));
                return false;
            }

            match Command::new(_exe_path)
                .arg("--game")
                .arg("--mods")
                .arg(&_mods_path)
                .stdin(Stdio::piped())
                .stdout(Stdio::inherit())
                .stderr(Stdio::inherit())
                .spawn()
            {
                Ok(_new_child) => {
                    *_child = Some(_new_child);
                    _output.push("game process started".to_string());
                }
                Err(_error) => {
                    _output.push(format!("failed to start game: {}", _error));
                }
            }

            false
        }
        Some((CommandType::Stop, _)) => {
            let Some(_current_child) = _child.as_mut() else {
                _output.push("no active game process".to_string());
                return false;
            };

            if let Some(_stdin) = _current_child.stdin.as_mut() {
                if let Err(_error) = std::io::Write::write_all(_stdin, &[1]) {
                    _output.push(format!("failed to send stop signal: {}", _error));
                    return false;
                }
            }

            let _deadline = Instant::now() + Duration::from_secs(10);

            loop {
                match _current_child.try_wait() {
                    Ok(Some(_status)) => {
                        *_child = None;
                        _output.push("game process stopped".to_string());
                        break;
                    }
                    Ok(None) => {
                        if Instant::now() >= _deadline {
                            match _current_child.kill() {
                                Ok(()) => {
                                    let _ = _current_child.wait();
                                    *_child = None;
                                    _output.push("game process forcefully stopped".to_string());
                                }
                                Err(_error) => {
                                    _output
                                        .push(format!("failed to stop game process: {}", _error));
                                }
                            }
                            break;
                        }

                        std::thread::sleep(Duration::from_millis(50));
                    }
                    Err(_error) => {
                        _output.push(format!("failed to check game process: {}", _error));
                        break;
                    }
                }
            }

            false
        }
        Some((CommandType::Status, _)) => {
            if let Some(_current_child) = _child.as_mut() {
                match _current_child.try_wait() {
                    Ok(None) => {
                        _output.push("game is currently running".to_string());
                    }
                    Ok(Some(_status)) => {
                        *_child = None;
                        _output.push("game process has finished".to_string());
                    }
                    Err(_error) => {
                        _output.push(format!("failed to check game process: {}", _error));
                    }
                }
            } else {
                _output.push("game is not running".to_string());
            }

            false
        }
        None => {
            _output.push(format!(
                "unknown command: \"{}\". Type \"help\" for a list of commands.",
                _value,
            ));
            false
        }
    }
}
