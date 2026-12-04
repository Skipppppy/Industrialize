use crate::MenuState;
use std::process::{Child, Command as ProcessCommand, Stdio};
pub enum Command {
    Exit,
    Continue,
    Settings,
    Info,
    Help,
    Launch,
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
            _output.push("game: Industrialize".to_string());
            _output.push("v.game: 0.0.1".to_string());
            _output.push("dev.game: kerchensky molochny zavod".to_string());
            _output.push("engine: Bevy (Rust)".to_string());
            _output.push("v.engine: 0.20.1".to_string());
            false
        }
        Some((Command::Help, _)) => {
            _output.push("available commands:".to_string());
            _output.push("├ exit - exit the application".to_string());
            _output.push("├ continue - continue to the next step".to_string());
            _output.push("├ settings - open the settings menu".to_string());
            _output.push("├ info - display information about the application".to_string());
            _output.push("└ launch - start the game".to_string());
            false
        }
        Some((Command::Launch, _arguments)) => {
            if _game_process.is_some() {
                _output.push("game is already running".to_string());
                return false;
            }

            let mut _process = ProcessCommand::new("cargo");
            _process.current_dir("C:/Users/1/Documents/Industrialize");
            _process.args(["run", "-p", "game", "--"]);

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
        None => {
            _output.push(format!(
                "Unknown command: \"{}\". Type \"help\" for a list of commands.",
                _value
            ));
            false
        }
    }
}
