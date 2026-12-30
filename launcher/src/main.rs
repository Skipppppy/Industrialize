#![allow(non_camel_case_types)]
#![allow(non_upper_case_globals)]

use crate::command::{_enter_key, game_process};
use crate::menu::_draw_main_menu;
use crate::settings::{
    _change_setting, _draw_settings_menu, _get_settings_count, _get_settings_rows, _move_selection,
    _settings_columns,
};
use abi_stable::external_types::RMutex;
use abi_stable::std_types::{RArc, RBox};
use crossterm::event;
use foundation_api::coordinator_interface_TO;
use ipc::message::{ipc_auth_token, ipc_command, ipc_error, ipc_game_status, ipc_response};
use ipc::transport::{authenticate_client, connect, receive_message, send_message};
use std::io::BufReader;
use std::sync::Arc;
use std::sync::atomic::{AtomicU8, Ordering};
use std::time::{Duration, Instant};

mod command;
mod foundation_loader;
mod menu;
mod settings;

pub enum MenuState {
    Main,
    Settings,
}

pub enum SettingsState {
    View,
    Edit,
}

const IPC_STARTING: u8 = 0;
const IPC_RUNNING: u8 = 1;
const IPC_STOPPING: u8 = 2;
const IPC_STOPPED: u8 = 3;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let _arguments = std::env::args().skip(1).collect::<Vec<_>>();

    if _arguments.first().is_some_and(|_arg| _arg == "--game") {
        let _mods_index = _arguments
            .iter()
            .position(|_arg| _arg == "--mods")
            .ok_or("missing --mods argument")?;

        let _mods_path = _arguments.get(_mods_index + 1).ok_or("missing mods path")?;

        let _ipc_index = _arguments
            .iter()
            .position(|_arg| _arg == "--ipc")
            .ok_or("missing --ipc argument")?;

        let _ipc_name = _arguments
            .get(_ipc_index + 1)
            .ok_or("missing IPC channel name")?;

        let _config_index = _arguments
            .iter()
            .position(|_arg| _arg == "--config")
            .ok_or("missing --config argument")?;

        let _config_path = _arguments
            .get(_config_index + 1)
            .ok_or("missing config path")?;

        return _run_game(
            std::path::Path::new(_mods_path),
            std::path::Path::new(_config_path),
            _ipc_name,
        );
    }

    let mut _output = Vec::<String>::new();
    let mut _child: Option<game_process> = None;

    let _exe_dir = std::env::current_exe()?
        .parent()
        .ok_or("failed to locate launcher directory")?
        .to_path_buf();

    let _installed_config = _exe_dir.join("config.toml");

    let _config_path = if _installed_config.is_file() {
        _installed_config
    } else if cfg!(debug_assertions) {
        std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .ok_or("failed to locate project directory")?
            .join("config.toml")
    } else {
        _installed_config
    };

    let mut _config = sim::config::load_config(&_config_path)?;

    let mut _menu_state = MenuState::Main;
    let mut _input = String::new();
    let mut _scroll: i32 = 0;
    let mut _settings_state = SettingsState::View;
    let mut _selected_option: usize = 0;

    crossterm::execute!(std::io::stdout(), event::EnableMouseCapture)?;

    let _result = ratatui::run(|terminal| -> std::io::Result<()> {
        let mut _cursor_visible = true;
        let mut _last_blink = Instant::now();
        let _block = ratatui::widgets::Block::bordered();

        loop {
            if let Some(_current_child) = _child.as_mut() {
                match _current_child._child.try_wait() {
                    Ok(Some(_status)) => {
                        _child = None;
                        _output.push("game process finished".to_string());
                        _scroll = i32::MAX;
                    }
                    Ok(None) => {}
                    Err(_error) => {
                        _output.push(format!("failed to check game process: {}", _error));
                        _child = None;
                    }
                }
            }

            if event::poll(Duration::from_millis(16))? {
                match event::read()? {
                    event::Event::Key(_key) => {
                        if _key.kind == event::KeyEventKind::Press {
                            match _key.code {
                                event::KeyCode::Char(_char) => {
                                    if _input.chars().count() < 205 {
                                        _input.push(_char);
                                    }
                                }
                                event::KeyCode::Backspace => {
                                    _input.pop();
                                }
                                event::KeyCode::Up => match &_menu_state {
                                    MenuState::Main => {}
                                    MenuState::Settings => match &_settings_state {
                                        SettingsState::View => {
                                            _selected_option = _move_selection(
                                                _selected_option,
                                                _get_settings_count(&_config.graphics),
                                                event::KeyCode::Up,
                                                _get_settings_rows(
                                                    _get_settings_count(&_config.graphics),
                                                    _settings_columns,
                                                ),
                                            );
                                        }
                                        SettingsState::Edit => {}
                                    },
                                },
                                event::KeyCode::Down => match &_menu_state {
                                    MenuState::Main => {
                                        _scroll = _scroll.saturating_sub(3);
                                    }
                                    MenuState::Settings => match &_settings_state {
                                        SettingsState::View => {
                                            _selected_option = _move_selection(
                                                _selected_option,
                                                _get_settings_count(&_config.graphics),
                                                event::KeyCode::Down,
                                                _get_settings_rows(
                                                    _get_settings_count(&_config.graphics),
                                                    _settings_columns,
                                                ),
                                            );
                                        }
                                        SettingsState::Edit => {}
                                    },
                                },
                                event::KeyCode::Enter => match &_menu_state {
                                    MenuState::Main => {
                                        if _enter_key(
                                            &mut _input,
                                            &mut _output,
                                            &mut _scroll,
                                            &mut _menu_state,
                                            &mut _child,
                                        ) {
                                            break Ok(());
                                        }

                                        _scroll = i32::MAX;
                                    }
                                    MenuState::Settings => {
                                        if matches!(&_settings_state, SettingsState::View) {
                                            _settings_state = SettingsState::Edit;
                                        } else {
                                            _settings_state = SettingsState::View;
                                        }
                                    }
                                },
                                event::KeyCode::Esc => {
                                    if matches!(&_menu_state, MenuState::Settings) {
                                        if matches!(&_settings_state, SettingsState::Edit) {
                                            _settings_state = SettingsState::View;
                                        } else {
                                            _menu_state = MenuState::Main;
                                        }
                                    }
                                }
                                event::KeyCode::Left => {
                                    if matches!(&_menu_state, MenuState::Settings)
                                        && matches!(&_settings_state, SettingsState::Edit)
                                    {
                                        _change_setting(
                                            &mut _config.graphics,
                                            _selected_option,
                                            -1,
                                        );

                                        if let Err(_error) =
                                            sim::config::save_config(&_config_path, &_config)
                                        {
                                            _output.push(format!(
                                                "failed to save settings: {}",
                                                _error
                                            ));
                                        }
                                    } else if matches!(&_menu_state, MenuState::Settings)
                                        && matches!(&_settings_state, SettingsState::View)
                                    {
                                        _selected_option = _move_selection(
                                            _selected_option,
                                            _get_settings_count(&_config.graphics),
                                            event::KeyCode::Left,
                                            _get_settings_rows(
                                                _get_settings_count(&_config.graphics),
                                                _settings_columns,
                                            ),
                                        );
                                    }
                                }
                                event::KeyCode::Right => {
                                    if matches!(&_menu_state, MenuState::Settings)
                                        && matches!(&_settings_state, SettingsState::Edit)
                                    {
                                        _change_setting(&mut _config.graphics, _selected_option, 1);

                                        if let Err(_error) =
                                            sim::config::save_config(&_config_path, &_config)
                                        {
                                            _output.push(format!(
                                                "failed to save settings: {}",
                                                _error
                                            ));
                                        }
                                    } else if matches!(&_menu_state, MenuState::Settings)
                                        && matches!(&_settings_state, SettingsState::View)
                                    {
                                        _selected_option = _move_selection(
                                            _selected_option,
                                            _get_settings_count(&_config.graphics),
                                            event::KeyCode::Right,
                                            _get_settings_rows(
                                                _get_settings_count(&_config.graphics),
                                                _settings_columns,
                                            ),
                                        );
                                    }
                                }
                                _ => {}
                            }
                        }
                    }
                    event::Event::Mouse(_mouse) => match _mouse.kind {
                        event::MouseEventKind::ScrollUp => {
                            _scroll = _scroll.saturating_add(3);
                        }
                        event::MouseEventKind::ScrollDown => {
                            _scroll = _scroll.saturating_sub(3);
                        }
                        _ => {}
                    },
                    _ => {}
                }
            }

            if _last_blink.elapsed() >= Duration::from_millis(500) {
                _cursor_visible = !_cursor_visible;
                _last_blink = Instant::now();
            }

            let _history_height = terminal.size()?.height.saturating_sub(11) as usize;
            let _max_scroll = _output.len().saturating_sub(_history_height);

            _scroll = _scroll.clamp(0, _max_scroll as i32);

            terminal.draw(|frame| match &_menu_state {
                MenuState::Main => {
                    _draw_main_menu(frame, &_block, &_output, &_input, _scroll, _cursor_visible);
                }
                MenuState::Settings => {
                    _draw_settings_menu(frame, &_block, &_config.graphics, _selected_option);
                }
            })?;
        }
    });

    let _stop_result = _stop_game(&mut _child);

    crossterm::execute!(std::io::stdout(), event::DisableMouseCapture)?;

    _result?;
    _stop_result?;

    Ok(())
}

fn _run_game(
    _mods_path: &std::path::Path,
    _config_path: &std::path::Path,
    _ipc_name: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    let mut _stdin = BufReader::new(std::io::stdin());

    let _token: ipc_auth_token = receive_message(&mut _stdin)?;

    let mut _stream = connect(_ipc_name)?;
    authenticate_client(&mut _stream, &_token)?;

    let _stop_requested = RArc::new(RMutex::new(false));
    let _ipc_state = Arc::new(AtomicU8::new(IPC_STARTING));

    let _thread_stop = _stop_requested.clone();
    let _thread_state = Arc::clone(&_ipc_state);

    std::thread::Builder::new()
        .name("industrialize-ipc".to_string())
        .spawn(move || {
            let mut _reader = BufReader::new(_stream);

            loop {
                let _command: ipc_command = match receive_message(&mut _reader) {
                    Ok(_command) => _command,
                    Err(_) => {
                        let _state = _thread_state.load(Ordering::Acquire);

                        if _state != IPC_STOPPING && _state != IPC_STOPPED {
                            *_thread_stop.lock() = true;
                            _thread_state.store(IPC_STOPPING, Ordering::Release);
                        }

                        break;
                    }
                };

                let _response = match _command {
                    ipc_command::ping => ipc_response::pong,
                    ipc_command::status => {
                        let _status = match _thread_state.load(Ordering::Acquire) {
                            IPC_STARTING => ipc_game_status::starting,
                            IPC_RUNNING => ipc_game_status::running,
                            IPC_STOPPING => ipc_game_status::stopping,
                            _ => ipc_game_status::stopped,
                        };

                        ipc_response::status(_status)
                    }
                    ipc_command::stop | ipc_command::shutdown => {
                        let _state = _thread_state.load(Ordering::Acquire);

                        if _state == IPC_STOPPING || _state == IPC_STOPPED {
                            ipc_response::rejected(ipc_error::already_stopping)
                        } else {
                            *_thread_stop.lock() = true;
                            _thread_state.store(IPC_STOPPING, Ordering::Release);
                            ipc_response::accepted
                        }
                    }
                };

                if send_message(_reader.get_mut(), &_response).is_err() {
                    break;
                }
            }
        })?;

    let _foundation = foundation_loader::load_foundation()?;
    let _new_runtime = _foundation.create_runtime()?;

    let mut _runtime: Option<coordinator_interface_TO<'static, RBox<()>>> = Some(_new_runtime);

    let _mods_path = abi_stable::std_types::RString::from(_mods_path.to_string_lossy().to_string());

    let _config_path =
        abi_stable::std_types::RString::from(_config_path.to_string_lossy().to_string());

    let Some(_runtime) = _runtime.as_mut() else {
        return Err("runtime is unavailable".into());
    };

    match _runtime.initialize(_mods_path, _config_path, _stop_requested.clone()) {
        abi_stable::std_types::RResult::ROk(()) => {}
        abi_stable::std_types::RResult::RErr(_error) => {
            _ipc_state.store(IPC_STOPPED, Ordering::Release);

            return Err(format!(
                "game initialization failed [{}]: {}",
                _error._code, _error._message,
            )
            .into());
        }
    }

    _ipc_state
        .compare_exchange(
            IPC_STARTING,
            IPC_RUNNING,
            Ordering::AcqRel,
            Ordering::Acquire,
        )
        .ok();

    let _run_result = match _runtime.run() {
        abi_stable::std_types::RResult::ROk(()) => Ok(()),
        abi_stable::std_types::RResult::RErr(_error) => Err(format!(
            "game runtime failed [{}]: {}",
            _error._code, _error._message,
        )),
    };

    _ipc_state.store(IPC_STOPPING, Ordering::Release);

    let _shutdown_errors = _runtime.shutdown();

    for _error in _shutdown_errors.iter() {
        eprintln!(
            "mod {} shutdown failed with code {}",
            _error._runtime_id, _error._code,
        );
    }

    _ipc_state.store(IPC_STOPPED, Ordering::Release);

    _run_result?;

    Ok(())
}

fn _stop_game(_child: &mut Option<game_process>) -> Result<(), Box<dyn std::error::Error>> {
    let Some(_current_child) = _child.as_mut() else {
        return Ok(());
    };

    let _stop_request = send_message(&mut _current_child._stream, &ipc_command::stop);

    if _stop_request.is_ok() {
        let mut _reader = BufReader::new(&mut _current_child._stream);
        let _response: std::io::Result<ipc_response> = receive_message(&mut _reader);

        if let Ok(ipc_response::accepted) = _response {}
    }

    let _deadline = Instant::now() + Duration::from_secs(10);

    loop {
        match _current_child._child.try_wait() {
            Ok(Some(_status)) => {
                *_child = None;
                return Ok(());
            }
            Ok(None) => {
                if Instant::now() >= _deadline {
                    _current_child._child.kill()?;
                    _current_child._child.wait()?;
                    *_child = None;
                    return Ok(());
                }

                std::thread::sleep(Duration::from_millis(50));
            }
            Err(_error) => {
                return Err(_error.into());
            }
        }
    }
}
