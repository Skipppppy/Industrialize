
use crate::runtime::session::{foundation_game_data, game_session, mod_storage_resource};
use abi_stable::external_types::RMutex;
use abi_stable::std_types::RArc;
use bevy::app::AppExit;
use bevy::log::{Level, LogPlugin};
use bevy::prelude::{
    App, DefaultPlugins, MessageWriter, PluginGroup, Res, ResMut, Resource, Update,
};
use bevy::time::Time;
use bevy::window::{MonitorSelection, WindowMode, WindowPlugin};
use mod_api::lifecycle::mod_frame_context;
use sim::config::{GameConfig, GraphicsConfig};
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
#[derive(Resource, Clone)]
struct graphics_config_resource {
    _graphics: GraphicsConfig,
}

#[allow(non_camel_case_types)]
#[derive(Resource, Default)]
struct mod_update_state {
    _frame_index: u64,
}

#[allow(non_camel_case_types)]
pub struct app_runtime;

fn _check_stop_signal(_signal: Res<app_stop_signal>, mut _exit: MessageWriter<AppExit>) {
    if *_signal._stop_requested.lock() {
        _exit.write(AppExit::Success);
    }
}

fn _update_mods(
    _storage: Res<mod_storage_resource>,
    _time: Res<Time>,
    mut _state: ResMut<mod_update_state>,
) {
    let _frame = mod_frame_context {
        delta_seconds: _time.delta_secs_f64(),
        elapsed_seconds: _time.elapsed_secs_f64(),
        frame_index: _state._frame_index,
    };

    _state._frame_index = _state._frame_index.saturating_add(1);

    let mut _storage = _storage
        .storage
        .lock()
        .unwrap_or_else(|_poisoned| _poisoned.into_inner());

    let _runtime_ids = _storage.runtime_ids_in_load_order();

    for _runtime_id in _runtime_ids {
        if let Some(_mod) = _storage.get_mut(_runtime_id) {
            if let Some(_native) = _mod.native.as_mut() {
                if let Err(_error) = _native.update(_frame) {
                    bevy::log::error!(
                        "Native mod {} update failed: {:?}",
                        _mod.runtime_id.0,
                        _error
                    );
                }
            }
        }
    }
}

impl app_runtime {
    pub fn run(
        _session: game_session,
        _stop_requested: RArc<RMutex<bool>>,
        _config: GameConfig,
    ) -> Vec<(u64, u32)> {
        let mut _app = App::new();

        let _window_mode = if _config.graphics.fullscreen {
            WindowMode::BorderlessFullscreen(MonitorSelection::Current)
        } else {
            WindowMode::Windowed
        };

        _app.add_plugins(
            DefaultPlugins
                .set(WindowPlugin {
                    primary_window: Some(bevy::prelude::Window {
                        resolution: (
                            _config.graphics.width,
                            _config.graphics.height,
                        )
                            .into(),
                        mode: _window_mode,
                        ..Default::default()
                    }),
                    ..Default::default()
                })
                .set(LogPlugin {
                    level: Level::ERROR,
                    filter: "error".to_string(),
                    ..Default::default()
                }),
        );

        _app.insert_resource(graphics_config_resource {
            _graphics: _config.graphics.clone(),
        });

        _app.insert_resource(foundation_game_data {
            items: _session.item_database.clone(),
        });

        _app.insert_resource(mod_storage_resource {
            storage: Arc::clone(&_session.storage),
        });

        _app.insert_resource(app_session_data {
            _session: Some(_session),
        });

        _app.insert_resource(app_stop_signal { _stop_requested });
        _app.insert_resource(mod_update_state::default());

        _app.add_systems(Update, (_check_stop_signal, _update_mods));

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
