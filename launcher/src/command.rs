use crate::MenuState;
use ipc::message::{ipc_auth_token, ipc_command, ipc_response};
use ipc::transport::ipc_stream;
use ipc::transport::{
    accept_timeout, authenticate_server, create_listener, receive_message, send_message,
};
use std::io::BufReader;
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

#[allow(non_camel_case_types)]
pub struct game_process {
    pub _child: Child,
    pub _stream: ipc_stream,
}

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
    _child: &mut Option<game_process>,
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
    _child: &mut Option<game_process>,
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
                match _current_child._child.try_wait() {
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

            let _installed_config = _exe_dir.join("config.toml");

            let _config_path = if _installed_config.is_file() {
                _installed_config
            } else if cfg!(debug_assertions) {
                match PathBuf::from(env!("CARGO_MANIFEST_DIR")).parent() {
                    Some(_parent) => _parent.join("config.toml"),
                    None => _installed_config,
                }
            } else {
                _installed_config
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

            let _timestamp = match SystemTime::now().duration_since(UNIX_EPOCH) {
                Ok(_duration) => _duration.as_nanos(),
                Err(_error) => {
                    _output.push(format!("failed to generate IPC channel name: {}", _error));
                    return false;
                }
            };

            let _channel_name = format!("industrialize-{}-{}", std::process::id(), _timestamp);

            let _listener = match create_listener(&_channel_name) {
                Ok(_listener) => _listener,
                Err(_error) => {
                    _output.push(format!("failed to create IPC listener: {}", _error));
                    return false;
                }
            };

            let _token = match ipc_auth_token::generate() {
                Ok(_token) => _token,
                Err(_error) => {
                    _output.push(format!("failed to generate IPC token: {}", _error));
                    return false;
                }
            };

            match Command::new(_exe_path)
                .arg("--game")
                .arg("--mods")
                .arg(&_mods_path)
                .arg("--config")
                .arg(&_config_path)
                .arg("--ipc")
                .arg(&_channel_name)
                .stdin(Stdio::piped())
                .stdout(Stdio::inherit())
                .stderr(Stdio::inherit())
                .spawn()
            {
                Ok(mut _new_child) => {
                    let _token_result = match _new_child.stdin.take() {
                        Some(mut _stdin) => send_message(&mut _stdin, &_token),
                        None => Err(std::io::Error::other("game stdin is unavailable")),
                    };

                    if let Err(_error) = _token_result {
                        let _ = _new_child.kill();
                        let _ = _new_child.wait();
                        _output.push(format!("failed to transfer IPC token: {}", _error));
                        return false;
                    }

                    let mut _stream = match accept_timeout(&_listener, Duration::from_secs(10)) {
                        Ok(_stream) => _stream,
                        Err(_error) => {
                            let _ = _new_child.kill();
                            let _ = _new_child.wait();
                            _output.push(format!("game IPC connection failed: {}", _error));
                            return false;
                        }
                    };

                    if let Err(_error) = authenticate_server(&mut _stream, &_token) {
                        let _ = _new_child.kill();
                        let _ = _new_child.wait();
                        _output.push(format!("game IPC authentication failed: {}", _error));
                        return false;
                    }

                    *_child = Some(game_process {
                        _child: _new_child,
                        _stream,
                    });

                    _output.push("game process connected and authenticated".to_string());
                }
                Err(_error) => {
                    _output.push(format!("failed to start game: {}", _error));
                }
            }

            false
        }
        Some((CommandType::Stop, _)) => {
            let mut _finished = false;
            let mut _stop_error = None;

            {
                let Some(_current_child) = _child.as_mut() else {
                    _output.push("no active game process".to_string());
                    return false;
                };

                match send_message(&mut _current_child._stream, &ipc_command::stop) {
                    Ok(()) => {
                        let mut _reader = BufReader::new(&mut _current_child._stream);

                        match receive_message::<ipc_response>(&mut _reader) {
                            Ok(ipc_response::accepted) => {
                                _output.push("game shutdown accepted".to_string());
                            }
                            Ok(ipc_response::rejected(_)) => {
                                _output.push("game is already stopping or cannot stop".to_string());
                            }
                            Ok(_) => {
                                _output.push("unexpected response to stop command".to_string());
                            }
                            Err(_error) => {
                                _stop_error =
                                    Some(format!("failed to receive stop response: {}", _error));
                            }
                        }
                    }
                    Err(_error) => {
                        _stop_error = Some(format!("failed to send stop command: {}", _error));
                    }
                }

                let _deadline = Instant::now() + Duration::from_secs(10);

                loop {
                    match _current_child._child.try_wait() {
                        Ok(Some(_status)) => {
                            _finished = true;
                            break;
                        }
                        Ok(None) => {
                            if Instant::now() >= _deadline {
                                _output.push(
                                    "graceful shutdown timed out, forcing termination".to_string(),
                                );

                                match _current_child._child.kill() {
                                    Ok(()) => {
                                        if let Err(_error) = _current_child._child.wait() {
                                            _stop_error = Some(format!(
                                                "failed to wait for game process: {}",
                                                _error
                                            ));
                                        } else {
                                            _finished = true;
                                        }
                                    }
                                    Err(_error) => {
                                        _stop_error = Some(format!(
                                            "failed to terminate game process: {}",
                                            _error
                                        ));
                                    }
                                }

                                break;
                            }

                            std::thread::sleep(Duration::from_millis(50));
                        }
                        Err(_error) => {
                            _stop_error = Some(format!("failed to check game process: {}", _error));
                            break;
                        }
                    }
                }
            }

            if _finished {
                *_child = None;
                _output.push("game process stopped".to_string());
            }

            if let Some(_error) = _stop_error {
                _output.push(_error);
            }

            false
        }
        Some((CommandType::Status, _)) => {
            if let Some(_current_child) = _child.as_mut() {
                match _current_child._child.try_wait() {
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
