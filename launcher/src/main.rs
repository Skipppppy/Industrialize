
#![allow(non_camel_case_types)]
#![allow(non_upper_case_globals)]

use crate::command::_enter_key;
use crate::menu::_draw_main_menu;
use crate::settings::{
    _change_setting,_draw_settings_menu,_get_settings_count,_get_settings_rows,_move_selection,
    _settings_columns,
};
use crossterm::event;
use std::time::{Duration,Instant};

mod command;
mod installer;
mod menu;
mod settings;
mod foundation_loader;

pub enum MenuState {
    Main,
    Settings,
}

pub enum SettingsState {
    View,
    Edit,
}

fn main() -> Result<(),Box<dyn std::error::Error>> {
    let mut _output = Vec::<String>::new();

    let mut _foundation = foundation_loader::load_foundation()?;
    let mut _runtime_started = false;
    let mut _runtime_stopped = false;

    let _config_path = std::env::current_exe()?
        .parent()
        .ok_or("failed to locate launcher directory")?
        .join("config.toml");

    let mut _config = sim::config::load_config(&_config_path)?;

    if !_config_path.exists() {
        sim::config::save_config(&_config_path,&_config)?;
    }

    let mut _menu_state = MenuState::Main;
    let mut _input = String::new();
    let mut _scroll: i32 = 0;
    let mut _settings_state = SettingsState::View;
    let mut _selected_option: usize = 0;

    crossterm::execute!(std::io::stdout(),event::EnableMouseCapture)?;

    let _result = ratatui::run(|terminal| -> std::io::Result<()> {
        let mut _cursor_visible = true;
        let mut _last_blink = Instant::now();
        let _block = ratatui::widgets::Block::bordered();

        loop {
            if _runtime_started && !_runtime_stopped && _foundation.runtime.has_finished() {
                let _errors = _foundation.runtime.shutdown();
                _runtime_stopped = true;

                _output.push("game window closed".to_string());

                for _error in _errors.iter() {
                    _output.push(format!(
                        "mod {} shutdown failed with code {}",
                        _error._runtime_id,
                        _error._code
                    ));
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
                                            &mut _foundation.runtime,
                                            &mut _runtime_started,
                                            &mut _runtime_stopped,
                                        ) {
                                            break Ok(());
                                        }

                                        _scroll = i32::MAX;
                                    }
                                    MenuState::Settings => {
                                        if matches!(&_settings_state,SettingsState::View) {
                                            _settings_state = SettingsState::Edit;
                                        } else {
                                            _settings_state = SettingsState::View;
                                        }
                                    }
                                },
                                event::KeyCode::Esc => {
                                    if matches!(&_menu_state,MenuState::Settings) {
                                        if matches!(&_settings_state,SettingsState::Edit) {
                                            _settings_state = SettingsState::View;
                                        } else {
                                            _menu_state = MenuState::Main;
                                        }
                                    }
                                }
                                event::KeyCode::Left => {
                                    if matches!(&_menu_state,MenuState::Settings)
                                        && matches!(&_settings_state,SettingsState::Edit)
                                    {
                                        _change_setting(
                                            &mut _config.graphics,
                                            _selected_option,
                                            -1,
                                        );

                                        if let Err(_error) =
                                            sim::config::save_config(&_config_path,&_config)
                                        {
                                            _output.push(format!(
                                                "failed to save settings: {}",
                                                _error
                                            ));
                                        }
                                    } else if matches!(&_menu_state,MenuState::Settings)
                                        && matches!(&_settings_state,SettingsState::View)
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
                                    if matches!(&_menu_state,MenuState::Settings)
                                        && matches!(&_settings_state,SettingsState::Edit)
                                    {
                                        _change_setting(
                                            &mut _config.graphics,
                                            _selected_option,
                                            1,
                                        );

                                        if let Err(_error) =
                                            sim::config::save_config(&_config_path,&_config)
                                        {
                                            _output.push(format!(
                                                "failed to save settings: {}",
                                                _error
                                            ));
                                        }
                                    } else if matches!(&_menu_state,MenuState::Settings)
                                        && matches!(&_settings_state,SettingsState::View)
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

            _scroll = _scroll.clamp(0,_max_scroll as i32);

            terminal.draw(|frame| match &_menu_state {
                MenuState::Main => {
                    _draw_main_menu(
                        frame,
                        &_block,
                        &_output,
                        &_input,
                        _scroll,
                        _cursor_visible,
                    );
                }
                MenuState::Settings => {
                    _draw_settings_menu(
                        frame,
                        &_block,
                        &_config.graphics,
                        _selected_option,
                    );
                }
            })?;
        }
    });

    crossterm::execute!(std::io::stdout(),event::DisableMouseCapture)?;

    if _runtime_started && !_runtime_stopped {
        let _errors = _foundation.runtime.shutdown();

        for _error in _errors.iter() {
            eprintln!(
                "mod {} shutdown failed with code {}",
                _error._runtime_id,
                _error._code
            );
        }
    }

    _result?;

    Ok(())
}
