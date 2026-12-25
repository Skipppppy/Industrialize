use crate::runtime::session::{
    foundation_game_data,
    game_session,
    mod_storage_resource,
};
use abi_stable::external_types::RMutex;
use abi_stable::std_types::RArc;
use bevy::app::AppExit;
use bevy::log::{Level, LogPlugin};
use bevy::prelude::{App, DefaultPlugins, MessageWriter, PluginGroup, Res, Resource, Update};
use std::sync::Arc;

#[allow(non_camel_case_types)]
#[derive(Resource)]
struct app_session_data {
    _session: Option<game_session>,
}

#[allow(non_camel_case_types)]
#[derive(Resource)]
struct app_stop_signal {
    _stop_requested: RArc<RMutex<bool>>,
}

#[allow(non_camel_case_types)]
pub struct app_runtime;

fn _check_stop_signal(
    _signal: Res<app_stop_signal>,
    mut _exit: MessageWriter<AppExit>,
) {
    if *_signal._stop_requested.lock() {
        _exit.write(AppExit::Success);
    }
}

impl app_runtime {
    pub fn run(
        _session: game_session,
        _stop_requested: RArc<RMutex<bool>>,
    ) -> Vec<(u64, u32)> {
        let mut _app = App::new();

        _app.add_plugins(DefaultPlugins.set(LogPlugin {
            level: Level::ERROR,
            filter: "error".to_string(),
            ..Default::default()
        }));

        _app.insert_resource(foundation_game_data {
            items: _session.item_database.clone(),
        });

        _app.insert_resource(mod_storage_resource {
            storage: Arc::clone(&_session.storage),
        });

        _app.insert_resource(app_session_data {
            _session: Some(_session),
        });

        _app.insert_resource(app_stop_signal {
            _stop_requested,
        });

        _app.add_systems(Update, _check_stop_signal);

        _app.run();

        let Some(mut _data) = _app.world_mut().remove_resource::<app_session_data>() else {
            return Vec::new();
        };

        let Some(mut _session) = _data._session.take() else {
            return Vec::new();
        };

        _session
            .shutdown()
            .into_iter()
            .map(|(_runtime_id, _error)| (_runtime_id.0, 1))
            .collect()
    }
}