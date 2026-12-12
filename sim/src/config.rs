pub struct GameConfig {
    pub graphics: GraphicsConfig,
}

pub struct GraphicsConfig {
    pub width : u32,
    pub height : u32,
    pub fullscreen : bool,
}

impl Default for GraphicsConfig {
    fn default() -> Self {
        Self {
            width: 1280,
            height: 720,
            fullscreen: false,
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