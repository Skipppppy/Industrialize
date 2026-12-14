#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![allow(non_camel_case_types)]
#![allow(non_upper_case_globals)]
use bevy::prelude::*;
use bevy::window::PresentMode;
use mod_api::{_mod_api_major,_mod_api_minor};

fn main() {
    let _config_path = std::env::current_exe()
    .expect("failed to locate game executable")
    .parent()
    .expect("failed to locate game directory")
    .join("config.toml");
    let _config = sim::config::load_config(&_config_path)
    .unwrap_or_else(|_error| panic!("failed to load config: {}", _error));
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "Industrialize".to_string(),
                resolution: (_config.graphics.width, _config.graphics.height).into(),
                resizable: true,
                present_mode: PresentMode::Mailbox,
                ..default()
            }),
            ..default()
        }))
        .run();
}