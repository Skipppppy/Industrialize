use crate::settings::GraphicsOptions;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone)]
pub struct LauncherState {
    pub graphics: GraphicsOptions,
}

impl Default for LauncherState {
    fn default() -> Self {
        Self {
            graphics: GraphicsOptions::default(),
        }
    }
}

pub fn _save_state(_state: &LauncherState) -> Result<(), Box<dyn std::error::Error>> {
    let _toml = toml::to_string_pretty(_state)?;
    std::fs::write("launcher/state.toml", _toml)?;
    Ok(())
}

pub fn _load_state() -> LauncherState {
    let _contents = match std::fs::read_to_string("launcher/state.toml") {
        Ok(_contents) => _contents,
        Err(_) => return LauncherState::default(),
    };

    toml::from_str(&_contents).unwrap_or_default()
}
