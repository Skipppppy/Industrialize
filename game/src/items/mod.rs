use std::path::PathBuf;
use bevy::prelude::*;
use sim::items::item_registry;
use crate::AppState;

mod spawn;

pub(crate) use spawn::{
    item_spawn_queue,
    world_item,
};

#[derive(Resource)]
pub(crate) struct item_registry_resource(pub(crate) item_registry);

pub(crate) struct item_plugin;

impl Plugin for item_plugin{
    fn build(&self,_app:&mut App){
        _app.init_resource::<item_spawn_queue>()
            .add_systems(
                Update,
                (
                    spawn::process_spawn_requests,
                    spawn::build_item_hitboxes,
                    spawn::update_item_physics,
                )
                    .chain()
                    .run_if(in_state(AppState::Planet)),
            );
    }
}

pub(crate) fn item_data_path()->PathBuf{
    if let Some(_path)=std::env::var_os("INDUSTRIALIZE_ITEMS_PATH"){
        let _path=PathBuf::from(_path);

        if _path.is_dir(){
            return _path;
        }
    }

    if let Ok(_executable)=std::env::current_exe(){
        if let Some(_directory)=_executable.parent(){
            let _path=_directory.join("assets/data/items");

            if _path.is_dir(){
                return _path;
            }
        }
    }

    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("assets/data/items")
}

pub(crate) fn load_item_registry()->Result<item_registry,String>{
    let _path=item_data_path();

    item_registry::load_from_dir(&_path)
        .map_err(|_error|format!(
            "ITEM DATABASE ERROR [{}]: {}",
            _path.display(),
            _error
        ))
}