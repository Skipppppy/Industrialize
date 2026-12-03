use crossterm::event;
use std::time::{Duration, Instant};

const _logo: &str = r#"ooooo                   .o8                           .             o8o            oooo   o8o        prototype
`888'                  "888                         .o8             `"'            `888   `"'                       
 888  ooo. .oo.    .oooo888  oooo  oooo   .oooo.o .o888oo oooo d8b oooo   .oooo.    888  oooo    oooooooo  .ooooo.  
 888  `888P"Y88b  d88' `888  `888  `888  d88(  "8   888   `888""8P `888  `P  )88b   888  `888   d'""7d8P  d88' `88b 
 888   888   888  888   888   888   888  `"Y88b.    888    888      888   .oP"888   888   888     .d8P'   888ooo888 
 888   888   888  888   888   888   888  o.  )88b   888 .  888      888  d8(  888   888   888   .d8P'  .P 888    .o 
o888o o888o o888o `Y8bod88P"  `V88V"V8P' 8""888P'   "888" d888b    o888o `Y888""8o o888o o888o d8888888P  `Y8bod8P`
=================================================================================================================== "#;

enum Command {
    Exit,
    Continue,
    Settings,
    Info,
    Help,
}

enum MenuState {
    Main,
    Settings,
}

struct GraphicsOptions {
    _fps_limit: usize,
    _resolution: usize,
    _brightness: u8,
    _antialiasing: usize,
    _fullscreen: bool,
}
const _fps_options: [&str; 7] = ["VSYNC", "UNLIMITED", "30", "60", "120", "144", "240"];
const _resolution_options: [&str; 5] =
    ["800x600", "1024x768", "1280x720", "1920x1080", "2560x1440"];
const _antialiasing_options: [&str; 4] = ["OFF", "2x", "4x", "8x"];

impl Default for GraphicsOptions {
    fn default() -> Self {
        Self {
            _fps_limit: 0,
            _resolution: 0,
            _brightness: 100,
            _antialiasing: 2,
            _fullscreen: false,
        }
    }
}

enum SettingsState {
    View,
    Edit,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut _output = Vec::<String>::new();
    let mut _graphics = GraphicsOptions::default();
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
                                    MenuState::Main => {
                                        _scroll = _scroll.saturating_add(3);
                                    }
                                    MenuState::Settings => match &_settings_state {
                                        SettingsState::View => {
                                            _selected_option = _selected_option.saturating_sub(1);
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
                                            if _selected_option < 5 {
                                                _selected_option += 1;
                                            }
                                        }
                                        SettingsState::Edit => {}
                                    },
                                },
                                event::KeyCode::Enter => {
                                    if !_input.is_empty() {
                                        _enter_key(
                                            &mut _input,
                                            &mut _output,
                                            &mut _scroll,
                                            &mut _menu_state,
                                        );
                                    }
                                }
                                event::KeyCode::Esc => {
                                    if let MenuState::Settings = _menu_state {
                                        _menu_state = MenuState::Main;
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

fn _enter_key(
    _value: &mut String,
    _output: &mut Vec<String>,
    _scroll: &mut i32,
    _menu_state: &mut MenuState,
) {
    _output.push(format!("> {}", _value));
    if _output.len() > 100 {
        _output.remove(0);
    }
    let _command = _command_parse(_value);
    _command_execute(_command, _output, _value, _menu_state);
    _value.clear();
    *_scroll = i32::MAX;
}

fn _command_parse(_value: &str) -> Option<Command> {
    match _value {
        "exit" => Some(Command::Exit),
        "continue" => Some(Command::Continue),
        "settings" => Some(Command::Settings),
        "info" => Some(Command::Info),
        "help" => Some(Command::Help),
        _ => None,
    }
}

fn _command_execute(
    _command: Option<Command>,
    _output: &mut Vec<String>,
    _value: &str,
    _menu_state: &mut MenuState,
) {
    match _command {
        Some(Command::Exit) => {
            crossterm::execute!(std::io::stdout(), event::DisableMouseCapture).unwrap();
            std::process::exit(0);
        }
        Some(Command::Continue) => {}
        Some(Command::Settings) => {
            *_menu_state = MenuState::Settings;
        }
        Some(Command::Info) => {
            _output.push("game: Industrialize".to_string());
            _output.push("v.game: 0.0.1".to_string());
            _output.push("dev.game: kerchensky molochny zavod".to_string());
            _output.push("engine: Bevy (Rust)".to_string());
            _output.push("v.engine: 0.20.1".to_string());
        }
        Some(Command::Help) => {
            _output.push("available commands:".to_string());
            _output.push("├ exit - exit the application".to_string());
            _output.push("├ continue - continue to the next step".to_string());
            _output.push("├ settings - open the settings menu".to_string());
            _output.push("└ info - display information about the application".to_string());
        }
        None => {
            _output.push(format!(
                "Unknown command: \"{}\". Type \"help\" for a list of commands.",
                _value
            ));
        }
    }
}

fn _draw_settings_menu(
    _frame: &mut ratatui::Frame<'_>,
    _block: &ratatui::widgets::Block<'_>,
    _graphics: &GraphicsOptions,
    _selected_option: usize,
) {
    let _settings = [
        ("FPS LIMIT", _fps_options[_graphics._fps_limit].to_string()),
        (
            "RESOLUTION",
            _resolution_options[_graphics._resolution].to_string(),
        ),
        ("BRIGHTNESS", format!("{}%", _graphics._brightness)),
        (
            "ANTI-ALIASING",
            _antialiasing_options[_graphics._antialiasing].to_string(),
        ),
        (
            "FULLSCREEN",
            if _graphics._fullscreen { "ON" } else { "OFF" }.to_string(),
        ),
    ];

    let _column_width = _settings
        .iter()
        .map(|(_name, _value)| format!("{:<16} {}", _name, _value).len())
        .max()
        .unwrap_or(1) as u16;

    let _terminal = _frame.area();
    let _width = (_column_width * 3 + 4 + 2).min(_terminal.width);
    let _height = ((_settings.len() + 2) / 3 + 2) as u16;
    let _height = _height.min(_terminal.height);

    let _area = ratatui::layout::Rect {
        x: _terminal.x + _terminal.width.saturating_sub(_width) / 2,
        y: _terminal.y + _terminal.height.saturating_sub(_height) / 2,
        width: _width,
        height: _height,
    };

    let _inner = _block.inner(_area);

    _frame.render_widget(_block.clone(), _area);

    let _columns = ratatui::layout::Layout::horizontal([
        ratatui::layout::Constraint::Length(_column_width),
        ratatui::layout::Constraint::Length(_column_width),
        ratatui::layout::Constraint::Length(_column_width),
    ])
    .spacing(2)
    .flex(ratatui::layout::Flex::Center)
    .split(_inner);

    for _column in 0..3 {
        let _text = _settings
            .iter()
            .skip(_column * 2)
            .take(2)
            .map(|(_name, _value)| format!("{:<16} {}", _name, _value))
            .collect::<Vec<_>>()
            .join("\n");

        let _paragraph = ratatui::widgets::Paragraph::new(_text);

        _frame.render_widget(_paragraph, _columns[_column]);
    }
}

fn _draw_main_menu(
    _frame: &mut ratatui::Frame<'_>,
    _block: &ratatui::widgets::Block<'_>,
    _output: &[String],
    _input: &str,
    _scroll: i32,
    _cursor_visible: bool,
) {
    let _areas = ratatui::layout::Layout::vertical([ratatui::layout::Constraint::Min(0)])
        .split(_frame.area());

    let _inner = _block.inner(_areas[0]);

    let _content = ratatui::layout::Layout::vertical([
        ratatui::layout::Constraint::Length(8),
        ratatui::layout::Constraint::Min(0),
        ratatui::layout::Constraint::Length(1),
    ])
    .split(_inner);

    let _layout = ratatui::layout::Layout::horizontal([
        ratatui::layout::Constraint::Length(1),
        ratatui::layout::Constraint::Min(0),
    ])
    .split(_content[0]);

    _frame.render_widget(ratatui::widgets::Paragraph::new(_logo), _layout[1]);

    _frame.render_widget(
        ratatui::widgets::Paragraph::new(_output.join("\n")).scroll((_scroll as u16, 0)),
        _content[1].inner(ratatui::layout::Margin {
            vertical: 0,
            horizontal: 1,
        }),
    );

    _frame.render_widget(&*_block, _areas[0]);

    let _prompt = if _cursor_visible {
        format!("> {}_", _input)
    } else {
        format!("> {} ", _input)
    };

    let _input_layout = ratatui::layout::Layout::horizontal([
        ratatui::layout::Constraint::Length(1),
        ratatui::layout::Constraint::Min(0),
    ])
    .split(_content[2]);

    _frame.render_widget(ratatui::widgets::Paragraph::new(_prompt), _input_layout[1]);
}
