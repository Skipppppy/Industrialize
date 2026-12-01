use bevy::input::keyboard::KeyboardInput;
use bevy::input::mouse::{MouseScrollUnit, MouseWheel};
use bevy::post_process::bloom::Bloom;
use bevy::prelude::*;
use bevy::ui::widget::TextShadow;
use std::collections::hash_map::RandomState;
use std::hash::{BuildHasher, Hasher};
use std::time::{SystemTime, UNIX_EPOCH};

use crate::AppState;
use crate::graphics::{bios_menu_state, terminal_shader_settings};

struct logo_style {
    _art: &'static str,
    _chance: u32,
}

const _logo_styles: &[logo_style] = &[
    logo_style {
        _chance: 99,
        _art: r#"
ooooo                   .o8                           .             o8o            oooo   o8o        prototype
`888'                  "888                         .o8             `"'            `888   `"'                       
 888  ooo. .oo.    .oooo888  oooo  oooo   .oooo.o .o888oo oooo d8b oooo   .oooo.    888  oooo    oooooooo  .ooooo.  
 888  `888P"Y88b  d88' `888  `888  `888  d88(  "8   888   `888""8P `888  `P  )88b   888  `888   d'""7d8P  d88' `88b 
 888   888   888  888   888   888   888  `"Y88b.    888    888      888   .oP"888   888   888     .d8P'   888ooo888 
 888   888   888  888   888   888   888  o.  )88b   888 .  888      888  d8(  888   888   888   .d8P'  .P 888    .o 
o888o o888o o888o `Y8bod88P"  `V88V"V8P' 8""888P'   "888" d888b    o888o `Y888""8o o888o o888o d8888888P  `Y8bod8P`
===================================================================================================================
"#,
    },
    logo_style {
        _chance: 1,
        _art: r#"
d888888b d8b   db d8888b. db    db .d8888. d888888b d8888b. d888888b  .d8b.  db      d888888b d88888D d88888b
  `88'   888o  88 88  `8D 88    88 88'  YP `~~88~~' 88  `8D   `88'   d8' `8b 88        `88'   YP  d8' 88'     
   88    88V8o 88 88   88 88    88 `8bo.      88    88oobY'    88    88ooo88 88         88       d8'  88ooooo 
   88    88 V8o88 88   88 88    88   `Y8b.    88    88`8b      88    88~~~88 88         88      d8'   88~~~~~ 
  .88.   88  V888 88  .8D 88b  d88 db   8D    88    88 `88.   .88.   88   88 88booo.   .88.    d8' db 88.     
Y888888P VP   V8P Y8888D' ~Y8888P' `8888Y'    YP    88   YD Y888888P YP   YP Y88888P Y888888P d88888P Y88888P 
============================================================================================================= 
"#,
    },
];

fn select_logo() -> String {
    let _total: u64 = _logo_styles
        .iter()
        .map(|_style| _style._chance as u64)
        .sum();

    if _total == 0 || _logo_styles.is_empty() {
        return String::new();
    }

    let _time = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|_duration| _duration.as_nanos())
        .unwrap_or(0);

    let mut _hasher = RandomState::new().build_hasher();
    _hasher.write_u128(_time);
    _hasher.write_u32(std::process::id());

    let mut _roll = _hasher.finish() % _total;
    let mut _selected = _logo_styles[0]._art;

    for _style in _logo_styles {
        if _roll < _style._chance as u64 {
            _selected = _style._art;
            break;
        }

        _roll -= _style._chance as u64;
    }

    let mut _lines: Vec<String> = _selected
        .trim_matches('\n')
        .lines()
        .map(String::from)
        .collect();

    if let Some(_first) = _lines.first_mut() {
        if !_first.trim_end().ends_with(" ") {
            _first.push_str(" ");
        }
    }

    _lines.join("\n")
}

const _disclaimer: &str = "DISCLAIMER: This game is in the prototype stage and may be unfinished. It is not suitable for people with epilepsy,\nmay not appeal to everyone, and contains scenes of violence, drug use, disturbing content, etc.";

const _green: Color = Color::LinearRgba(LinearRgba::new(0.25, 1.8, 0.35, 1.0));

#[derive(Resource)]
struct terminalstate {
    _history: Vec<String>,
    _input: String,
    _command_history: Vec<String>,
    _history_index: usize,
    _intro: Vec<char>,
    _shown_chars: usize,
    _animation_accumulator: f32,
    _animation_done: bool,
    _follow_bottom: bool,
    _active: bool,
    _caret_timer: f32,
    _caret_visible: bool,
}

impl Default for terminalstate {
    fn default() -> Self {
        Self {
            _history: Vec::new(),
            _input: String::new(),
            _command_history: Vec::new(),
            _history_index: 0,
            _intro: Vec::new(),
            _shown_chars: 0,
            _animation_accumulator: 0.0,
            _animation_done: false,
            _follow_bottom: true,
            _active: true,
            _caret_timer: 0.0,
            _caret_visible: true,
        }
    }
}

#[derive(Component)]
struct outputtext;

#[derive(Component)]
struct prompttext;

#[derive(Component)]
struct historyviewport;

#[derive(Component)]
pub(crate) struct terminalroot;

pub(crate) struct main_menu_plugin;

impl Plugin for main_menu_plugin {
    fn build(&self, _app: &mut App) {
        _app.init_resource::<terminalstate>()
            .add_systems(Startup, setup_terminal)
            .add_systems(
                Update,
                (terminal_keyboard, update_terminal, scroll_terminal).chain(),
            );
    }
}

fn setup_terminal(
    mut _commands: Commands,
    _asset_server: Res<AssetServer>,
    mut _state: ResMut<terminalstate>,
) {
    let _font: Handle<Font> = _asset_server.load("fonts/Terminus.ttf");

    let _logo = select_logo();

    _state._intro = format!(
        "{}\n{}\nType HELP to see available commands.\nType SETTINGS to open BIOS setup.\n",
        _logo, _disclaimer
    )
    .chars()
    .collect();

    _commands.spawn((
        Camera2d,
        terminal_shader_settings::default(),
        Bloom::OLD_SCHOOL,
        DespawnOnExit(AppState::Menu),
    ));

    _commands
        .spawn((
            Node {
                width: percent(100),
                height: percent(100),
                position_type: PositionType::Absolute,
                left: px(0),
                top: px(0),
                overflow: Overflow::clip(),
                ..default()
            },
            BackgroundColor(Color::srgb(0.005, 0.012, 0.006)),
            terminalroot,
            DespawnOnExit(AppState::Menu),
        ))
        .with_children(|_root| {
            _root
                .spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left: px(18),
                        right: px(18),
                        top: px(18),
                        bottom: px(56),
                        min_width: px(0),
                        min_height: px(0),
                        overflow: Overflow::scroll_y(),
                        flex_direction: FlexDirection::Column,
                        align_items: AlignItems::Stretch,
                        ..default()
                    },
                    ScrollPosition::default(),
                    BackgroundColor(Color::NONE),
                    historyviewport,
                ))
                .with_children(|_viewport| {
                    _viewport.spawn((
                        Node {
                            width: percent(100),
                            min_width: px(0),
                            flex_direction: FlexDirection::Column,
                            flex_shrink: 0.0,
                            align_items: AlignItems::Stretch,
                            ..default()
                        },
                        Text::new(""),
                        TextFont {
                            font: FontSource::Handle(_font.clone()),
                            font_size: FontSize::Px(13.0),
                            ..default()
                        },
                        TextColor(_green),
                        TextShadow {
                            offset: Vec2::new(1.0, 0.5),
                            color: Color::srgba(0.1, 1.0, 0.2, 0.7),
                        },
                        TextLayout::new(Justify::Left, LineBreak::WordBoundary),
                        Pickable::IGNORE,
                        outputtext,
                    ));
                });

            _root
                .spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left: px(18),
                        right: px(18),
                        bottom: px(18),
                        height: px(24),
                        min_height: px(24),
                        max_height: px(24),
                        overflow: Overflow::clip(),
                        align_items: AlignItems::Center,
                        ..default()
                    },
                    BackgroundColor(Color::NONE),
                ))
                .with_children(|_prompt| {
                    _prompt.spawn((
                        Node {
                            width: percent(100),
                            height: px(24),
                            min_width: px(0),
                            overflow: Overflow::clip(),
                            ..default()
                        },
                        Text::new("> _"),
                        TextFont {
                            font: FontSource::Handle(_font.clone()),
                            font_size: FontSize::Px(16.0),
                            ..default()
                        },
                        TextColor(_green),
                        TextShadow {
                            offset: Vec2::new(1.0, 0.5),
                            color: Color::srgba(0.1, 1.0, 0.2, 0.7),
                        },
                        TextLayout::no_wrap(),
                        Pickable::IGNORE,
                        prompttext,
                    ));
                });
        });
}

fn terminal_keyboard(
    mut _keyboard_events: MessageReader<KeyboardInput>,
    _keyboard: Res<ButtonInput<KeyCode>>,
    mut _state: ResMut<terminalstate>,
    mut _bios: ResMut<bios_menu_state>,
    mut _exit: MessageWriter<AppExit>,
    mut _terminal_query: Query<&mut Visibility, With<terminalroot>>,
    mut _next_state: ResMut<NextState<AppState>>,
) {
    if !_state._active || _bios._open {
        let _ = _keyboard_events.read().count();
        return;
    }

    for _event in _keyboard_events.read() {
        if !_event.state.is_pressed() {
            continue;
        }

        if let Some(_text) = &_event.text {
            if !_keyboard.pressed(KeyCode::ControlLeft)
                && !_keyboard.pressed(KeyCode::ControlRight)
                && !_keyboard.pressed(KeyCode::AltLeft)
                && !_keyboard.pressed(KeyCode::AltRight)
            {
                for _character in _text.chars() {
                    if _character.is_ascii() && !_character.is_control() {
                        _state._input.push(_character);
                    }
                }
            }
        }
    }

    if _keyboard.just_pressed(KeyCode::Backspace) {
        _state._input.pop();
    }

    if _keyboard.just_pressed(KeyCode::ArrowUp) {
        if !_state._command_history.is_empty() {
            if _state._history_index > 0 {
                _state._history_index -= 1;
            }

            _state._input = _state._command_history[_state._history_index].clone();
        }
    }

    if _keyboard.just_pressed(KeyCode::ArrowDown) {
        if _state._history_index < _state._command_history.len() {
            _state._history_index += 1;
        }

        if _state._history_index >= _state._command_history.len() {
            _state._input.clear();
        } else {
            _state._input = _state._command_history[_state._history_index].clone();
        }
    }

    if _keyboard.just_pressed(KeyCode::Enter) {
        let _command = _state._input.trim().to_string();

        if _command.is_empty() {
            _state._input.clear();
            return;
        }

        _state._command_history.push(_command.clone());
        _state._history_index = _state._command_history.len();

        if _command.eq_ignore_ascii_case("SETTINGS") {
            _state._history.push(format!("> {}", _command));
            _state._history.push("Opening BIOS setup...".to_string());
            _bios.open();
            _state._input.clear();
            _state._follow_bottom = true;
            return;
        } else if _command.eq_ignore_ascii_case("CLS") {
            _state._intro.clear();
            _state._shown_chars = 0;
            _state._animation_done = true;
            _state._history.clear();
        } else if _command.eq_ignore_ascii_case("CON") {
            _state._active = false;
            _state._input.clear();
            _next_state.set(AppState::Planet);

            if let Ok(mut _visibility) = _terminal_query.single_mut() {
                *_visibility = Visibility::Hidden;
            }

            return;
        } else {
            _state._history.push(format!("> {}", _command));

            let _response = execute_command(&_command);

            if !_response.is_empty() {
                for _line in _response.lines() {
                    _state._history.push(_line.to_string());
                }
            }
        }

        if _command.eq_ignore_ascii_case("EXIT") {
            _exit.write(AppExit::Success);
        }

        _state._follow_bottom = true;
        _state._input.clear();
    }
}

fn update_terminal(
    _time: Res<Time>,
    mut _state: ResMut<terminalstate>,
    mut _output_query: Query<&mut Text, (With<outputtext>, Without<prompttext>)>,
    mut _prompt_query: Query<&mut Text, (With<prompttext>, Without<outputtext>)>,
) {
    if !_state._active {
        return;
    }

    let _dt = _time.delta_secs();

    _state._caret_timer += _dt;

    if _state._caret_timer >= 0.5 {
        _state._caret_timer -= 0.5;
        _state._caret_visible = !_state._caret_visible;
    }

    if !_state._animation_done {
        _state._animation_accumulator += _dt * 420.0;

        let _new_chars = _state._animation_accumulator.floor() as usize;

        if _new_chars > 0 {
            _state._shown_chars = (_state._shown_chars + _new_chars).min(_state._intro.len());
            _state._animation_accumulator -= _new_chars as f32;

            if _state._shown_chars >= _state._intro.len() {
                _state._animation_done = true;
            }

            _state._follow_bottom = true;
        }
    }

    let mut _output: String = _state._intro.iter().take(_state._shown_chars).collect();

    if !_state._history.is_empty() {
        if !_output.is_empty() && !_output.ends_with('\n') {
            _output.push('\n');
        }

        _output.push_str(&_state._history.join("\n"));
    }

    if let Ok(mut _text) = _output_query.single_mut() {
        if _text.0 != _output {
            _text.0 = _output;
        }
    }

    if let Ok(mut _text) = _prompt_query.single_mut() {
        let _visible: String = _state
            ._input
            .chars()
            .rev()
            .take(100)
            .collect::<Vec<char>>()
            .into_iter()
            .rev()
            .collect();

        let _caret = if _state._caret_visible { "_" } else { " " };
        let _prompt = format!("> {}{}", _visible, _caret);

        if _text.0 != _prompt {
            _text.0 = _prompt;
        }
    }
}

fn scroll_terminal(
    mut _wheel_reader: MessageReader<MouseWheel>,
    mut _scroll_query: Query<(&mut ScrollPosition, &ComputedNode), With<historyviewport>>,
    mut _state: ResMut<terminalstate>,
) {
    if !_state._active {
        return;
    }

    let Ok((mut _position, _computed)) = _scroll_query.single_mut() else {
        return;
    };

    let _max = (_computed.content_size().y - _computed.size().y).max(0.0)
        * _computed.inverse_scale_factor();

    for _wheel in _wheel_reader.read() {
        let _delta = match _wheel.unit {
            MouseScrollUnit::Line => _wheel.y * 45.0,
            MouseScrollUnit::Pixel => _wheel.y,
        };

        _position.y = (_position.y - _delta).clamp(0.0, _max);
        _state._follow_bottom = false;
    }

    if _state._follow_bottom {
        _position.y = _max;
    }
}

fn execute_command(_command: &str) -> String {
    let _parts: Vec<&str> = _command.split_whitespace().collect();

    if _parts.is_empty() {
        return String::new();
    }

    match _parts[0].to_uppercase().as_str() {
        "HELP" => [
            "AVAILABLE COMMANDS:",
            "HELP - Show this list",
            "CLS - Clear terminal",
            "DEBUG - Show version and debug information",
            "SETTINGS - Open BIOS graphics settings",
            "CON - Start the planet test scene",
            "EXIT - Close the game",
        ]
        .join("\n"),
        "DEBUG" => {
            format!(
                "DEBUG INFORMATION:\nIndustrialize: {}\nEngine: Bevy 0.20.1\nBuild: Prototype",
                env!("CARGO_PKG_VERSION"),
            )
        }
        "EXIT" => "Closing Industrialize...".to_string(),
        _ => {
            format!("Unknown command: {}", _command)
        }
    }
}
