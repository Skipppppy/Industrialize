#![allow(non_camel_case_types)]
#![allow(non_upper_case_globals)]
use crate::command::_enter_key;
use crate::menu::_draw_main_menu;
use crate::settings::{
    _change_setting, _draw_settings_menu, _get_settings_count, _get_settings_rows, _move_selection,
    _settings_columns,
};
use crossterm::event;
use std::process::Child;
use std::time::{Duration, Instant};

mod command;
mod menu;
mod settings;
mod state;
mod updater;

pub enum MenuState {
    Main,
    Settings,
}

pub enum SettingsState {
    View,
    Edit,
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut _output = Vec::<String>::new();
    let mut _state = state::_load_state();
    let mut _graphics = _state.graphics.clone();
    let mut _menu_state = MenuState::Main;
    let mut _input = String::new();
    let mut _scroll: i32 = 0;
    let mut _settings_state = SettingsState::View;
    let mut _selected_option: usize = 0;
    let mut _game_process: Option<Child> = None;

    let (_tx, mut _rx) = tokio::sync::mpsc::unbounded_channel::<updater::updater_message>();

    let mut _pending_release: Option<updater::github_release> = None;
    let mut _updater_busy = true;

    updater::_start_release_check(_tx.clone());

    crossterm::execute!(std::io::stdout(), event::EnableMouseCapture)?;

    let _result = ratatui::run(|terminal| -> std::io::Result<()> {
        let mut _cursor_visible = true;
        let mut _last_blink = Instant::now();
        let _block = ratatui::widgets::Block::bordered();

        loop {
            while let Ok(_message) = _rx.try_recv() {
                match _message {
                    updater::updater_message::Release(Ok(_release)) => {
                        let _latest = &_release._tag_name;
                        let _current = env!("CARGO_PKG_VERSION");

                        if updater::_check_update(_current, _latest) {
                            _output.push("New update available!".to_string());
                            _output.push(format!("Name: {}", _release._name));
                            _output.push(format!("Version: {}", _latest));
                            _pending_release = Some(_release);
                        } else {
                            _output.push("You are using the latest version.".to_string());
                            _pending_release = None;
                        }

                        _updater_busy = false;
                    }
                    updater::updater_message::Release(Err(_error)) => {
                        _output.push(format!("Update check failed: {}", _error));
                        _pending_release = None;
                        _updater_busy = false;
                    }
                    updater::updater_message::Download(Ok(_bytes)) => {
                        let _path = std::env::temp_dir().join("industrialize-update.archive");

                        match std::fs::write(&_path, &_bytes) {
                            Ok(_) => {
                                _output.push(format!(
                                    "Archive downloaded and verified: {} bytes",
                                    _bytes.len()
                                ));
                                _output.push(format!("Saved to: {}", _path.display()));
                            }
                            Err(_error) => {
                                _output.push(format!("Failed to save archive: {}", _error));
                            }
                        }

                        _updater_busy = false;
                    }
                    updater::updater_message::Download(Err(_error)) => {
                        _output.push(format!("Download failed: {}", _error));
                        _updater_busy = false;
                    }
                }
            }

            let _process_status = match _game_process.as_mut() {
                Some(_child) => match _child.try_wait() {
                    Ok(Some(_status)) => Some(Ok(_status)),
                    Ok(None) => None,
                    Err(_error) => Some(Err(_error.to_string())),
                },
                None => None,
            };

            if let Some(_status) = _process_status {
                _game_process = None;

                match _status {
                    Ok(_) => _output.push("game stopped".to_string()),
                    Err(_error) => {
                        _output.push(format!("game process error: {}", _error));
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
                                                _get_settings_count(&_graphics),
                                                event::KeyCode::Up,
                                                _get_settings_rows(
                                                    _get_settings_count(&_graphics),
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
                                                _get_settings_count(&_graphics),
                                                event::KeyCode::Down,
                                                _get_settings_rows(
                                                    _get_settings_count(&_graphics),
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
                                            &mut _game_process,
                                            &mut _pending_release,
                                            &mut _updater_busy,
                                            &_tx,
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
                                        _change_setting(&mut _graphics, _selected_option, -1);
                                        _state.graphics = _graphics.clone();

                                        if let Err(_error) = state::_save_state(&_state) {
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
                                            _get_settings_count(&_graphics),
                                            event::KeyCode::Left,
                                            _get_settings_rows(
                                                _get_settings_count(&_graphics),
                                                _settings_columns,
                                            ),
                                        );
                                    }
                                }
                                event::KeyCode::Right => {
                                    if matches!(&_menu_state, MenuState::Settings)
                                        && matches!(&_settings_state, SettingsState::Edit)
                                    {
                                        _change_setting(&mut _graphics, _selected_option, 1);
                                        _state.graphics = _graphics.clone();

                                        if let Err(_error) = state::_save_state(&_state) {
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
                                            _get_settings_count(&_graphics),
                                            event::KeyCode::Right,
                                            _get_settings_rows(
                                                _get_settings_count(&_graphics),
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
                    _draw_settings_menu(frame, &_block, &_graphics, _selected_option);
                }
            })?;
        }
    });

    crossterm::execute!(std::io::stdout(), event::DisableMouseCapture)?;

    _result?;

    Ok(())
}
