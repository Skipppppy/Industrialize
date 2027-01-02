use crate::character::character_plugin::character_plugin;
use bevy::app::{App, Plugin};

#[allow(non_camel_case_types)]
pub struct industrialize_plugin;

impl Plugin for industrialize_plugin {
    fn build(&self, _app: &mut App) {
        _app.add_plugins(character_plugin);
    }
}
