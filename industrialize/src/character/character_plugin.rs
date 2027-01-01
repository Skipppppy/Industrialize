use crate::character::flying_camera::{_move_flying_camera, _spawn_flying_camera, _update_cursor};
use bevy::app::{App, Plugin, Startup, Update};

#[allow(non_camel_case_types)]
pub struct character_plugin;

impl Plugin for character_plugin {
    fn build(&self, _app: &mut App) {
        _app.add_systems(Startup, _spawn_flying_camera);
        _app.add_systems(Update, (_update_cursor, _move_flying_camera));
    }
}
