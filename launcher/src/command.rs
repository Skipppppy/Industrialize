
use crate::MenuState;
use serde::Deserialize;
use std::process::{Child, Command as ProcessCommand, Stdio};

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
    _game_process: &mut Option<Child>,
) -> bool {
    _output.push(format!("> {}", _value));

    if _output.len() > 100 {
        _output.remove(0);
    }

    let _command = _command_parse(_value);

    let _should_exit = _command_execute(
        _command,
        _output,
        _value,
        _menu_state,
        _game_process,
    );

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
    _game_process: &mut Option<Child>,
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
            _output.push("├ stop - stop the running game".to_string());
            _output.push("├ status - check the status of the game".to_string());
            _output.push("└ launch - start the game".to_string());
            false
        }
        Some((Command::Launch, _arguments)) => {
            if _game_process.is_some() {
                _output.push("game is already running".to_string());
                return false;
            }

            let _directory = match std::env::current_exe()
                .ok()
                .and_then(|_path| _path.parent().map(|_parent| _parent.to_path_buf()))
            {
                Some(_directory) => _directory,
                None => {
                    _output.push("failed to locate launcher directory".to_string());
                    return false;
                }
            };

            let _game_path = _directory.join("game.exe");

            if !_game_path.is_file() {
                _output.push("game.exe not found. Game is not installed.".to_string());
                return false;
            }

            let mut _process = ProcessCommand::new(_game_path);
            _process.current_dir(&_directory);

            for _argument in _arguments {
                _process.arg(_argument);
            }

            _process.stdout(Stdio::null());
            _process.stderr(Stdio::null());

            match _process.spawn() {
                Ok(_child) => {
                    *_game_process = Some(_child);
                    _output.push("game started".to_string());
                }
                Err(_error) => {
                    _output.push(format!("game launch failed: {}", _error));
                }
            }

            false
        }
        Some((Command::Stop, _)) => {
            if let Some(_child) = _game_process {
                match _child.kill() {
                    Ok(_) => match _child.wait() {
                        Ok(_) => {
                            _output.push("game stopped".to_string());
                            *_game_process = None;
                        }
                        Err(_error) => {
                            _output.push(format!("failed to wait for game: {}", _error));
                        }
                    },
                    Err(_error) => {
                        _output.push(format!("failed to stop game: {}", _error));
                    }
                }
            } else {
                _output.push("no game is currently running".to_string());
            }

            false
        }
        Some((Command::Status, _)) => {
            if let Some(_child) = _game_process {
                match _child.try_wait() {
                    Ok(Some(_status)) => {
                        _output.push(format!("game exited with status: {}", _status));
                        *_game_process = None;
                    }
                    Ok(None) => {
                        _output.push("game is currently running".to_string());
                    }
                    Err(_error) => {
                        _output.push(format!("failed to check game status: {}", _error));
                    }
                }
            } else {
                _output.push("no game is currently running".to_string());
            }

            false
        }
        None => {
            _output.push(format!(
                "Unknown command: \"{}\". Type \"help\" for a list of commands.",
                _value
            ));
            false
        }
    }
}
