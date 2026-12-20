use serde::{Deserialize, Serialize};
#[derive(Serialize, Deserialize, Clone)]
pub struct GameConfig {
    pub graphics: GraphicsConfig,
}
#[derive(Serialize, Deserialize, Clone)]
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

pub fn load_config(_path: &std::path::Path) -> Result<GameConfig, Box<dyn std::error::Error>> {
    let _contents = match std::fs::read_to_string(_path) {
        Ok(_contents) => _contents,
        Err(_error) if _error.kind() == std::io::ErrorKind::NotFound => {
            return Ok(GameConfig::default());
        }
        Err(_error) => return Err(_error.into()),
    };
    let _config = toml::from_str(&_contents)?;
    Ok(_config)
}

pub fn save_config(
    _path: &std::path::Path,
    _config: &GameConfig,
) -> Result<(), Box<dyn std::error::Error>> {
    let _contents = toml::to_string_pretty(_config)?;
    if let Some(_parent) = _path.parent() {
        std::fs::create_dir_all(_parent)?;
    }
    std::fs::write(_path, _contents)?;
    Ok(())
}
