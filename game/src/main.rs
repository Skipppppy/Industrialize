#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![allow(non_camel_case_types)]
#![allow(non_upper_case_globals)]

use bevy::diagnostic::FrameTimeDiagnosticsPlugin;
use bevy::prelude::*;
use bevy::window::PresentMode;

mod console;
mod debug;
mod inventory;
mod items;
mod planet_mesh;
mod planet_view;
mod player_controller;
mod simulation;
mod sky;
mod ui_window;

use console::console_plugin;
use planet_view::planet_plugin;
use player_controller::player_controller_plugin;

#[derive(States, Debug, Clone, Copy, Eq, PartialEq, Hash, Default)]
pub(crate) enum AppState {
    Menu,
    #[default]
    Planet,
}

fn main() {
    let _item_registry = items::load_item_registry().unwrap_or_else(|_error| {
        panic!("{}", _error);
    });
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
        .add_plugins(FrameTimeDiagnosticsPlugin::default())
        .init_state::<AppState>()
        .add_plugins((
            planet_plugin,
            player_controller_plugin,
            console_plugin,
            items::item_plugin,
            inventory::inventory_plugin,
            debug::debug_plugin,
            sky::sky_plugin,
            simulation::simulation_plugin,
        ))
        .insert_resource(items::item_registry_resource(_item_registry))
        .run();
}
