use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Serialize, Deserialize, Clone)]
#[serde(default)]
pub struct GameConfig {
    pub graphics: GraphicsConfig,
}

#[derive(Serialize, Deserialize, Clone)]
#[serde(default)]
pub struct GraphicsConfig {
    pub width: u32,
    pub height: u32,
    pub fullscreen: bool,
    pub fps_limit: usize,
    pub brightness: u8,
    pub antialiasing: usize,
}

impl Default for GraphicsConfig {
    fn default() -> Self {
        Self {
            width: 1280,
            height: 720,
            fullscreen: false,
            fps_limit: 0,
            brightness: 100,
            antialiasing: 2,
        }
    }
}

impl Default for GameConfig {
    fn default() -> Self {
        Self {
            graphics: GraphicsConfig::default(),
        }
    }
}

impl GameConfig {
    pub fn validate(&mut self) {
        self.graphics.validate();
    }
}

impl GraphicsConfig {
    pub fn validate(&mut self) {
        let _resolutions = [
            (800, 600),
            (1024, 768),
            (1280, 720),
            (1920, 1080),
            (2560, 1440),
        ];

        if !_resolutions.contains(&(self.width, self.height)) {
            self.width = 1280;
            self.height = 720;
        }

        if self.fps_limit >= 7 {
            self.fps_limit = 0;
        }

        if self.antialiasing >= 4 {
            self.antialiasing = 2;
        }

        if ![50, 75, 100, 125, 150].contains(&self.brightness) {
            self.brightness = 100;
        }
    }
}

pub fn load_config(_path: &Path) -> Result<GameConfig, Box<dyn std::error::Error>> {
    let mut _config = match std::fs::read_to_string(_path) {
        Ok(_contents) => toml::from_str::<GameConfig>(&_contents)?,
        Err(_error) if _error.kind() == std::io::ErrorKind::NotFound => {
            let _config = GameConfig::default();
            save_config(_path, &_config)?;
            return Ok(_config);
        }
        Err(_error) => return Err(_error.into()),
    };

    _config.validate();

    Ok(_config)
}

pub fn save_config(_path: &Path, _config: &GameConfig) -> Result<(), Box<dyn std::error::Error>> {
    let _contents = toml::to_string_pretty(_config)?;

    if let Some(_parent) = _path.parent() {
        std::fs::create_dir_all(_parent)?;
    }

    std::fs::write(_path, _contents)?;

    Ok(())
}
