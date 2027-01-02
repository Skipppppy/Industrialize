use crate::runtime::session::{foundation_game_data, game_session, mod_storage_resource};
use abi_stable::external_types::RMutex;
use abi_stable::std_types::RArc;
use bevy::app::AppExit;
use bevy::log::{Level, LogPlugin};
use bevy::prelude::{
    Added, App, Camera3d, Commands, DefaultPlugins, MessageWriter, PluginGroup, Query, Res, ResMut,
    Resource, Update,
};
use bevy::render::view::{ColorGrading, ColorGradingGlobal, Msaa};
use bevy::time::Time;
use bevy::window::{MonitorSelection, PresentMode, WindowMode, WindowPlugin};
use bevy_framepace::{FramepacePlugin, FramepaceSettings, Limiter};
use mod_api::lifecycle::mod_frame_context;
use sim::config::{GameConfig, GraphicsConfig};
use std::ffi::c_void;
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

    let _callbacks = {
        let _storage = _storage
            .storage
            .lock()
            .unwrap_or_else(|_poisoned| _poisoned.into_inner());

        _storage
            .runtime_ids_in_load_order()
            .into_iter()
            .filter_map(|_runtime_id| {
                let _mod = _storage.get(_runtime_id)?;
                let _native = _mod.native.as_ref()?;
                let (_context, _functions) = _native.callback_functions()?;

                Some((_runtime_id, _context, _functions))
            })
            .collect::<Vec<_>>()
    };

    for (_runtime_id, _context, _functions) in _callbacks {
        if let abi_stable::std_types::RResult::RErr(_error) = (_functions.update)(_context, _frame)
        {
            bevy::log::error!("Native mod {} update failed: {:?}", _runtime_id.0, _error);
        }
    }
}

fn _apply_camera_graphics_settings(
    mut _commands: Commands,
    _graphics: Res<graphics_config_resource>,
    mut _cameras: Query<(bevy::prelude::Entity, Option<&mut ColorGrading>), Added<Camera3d>>,
) {
    let _samples = match _graphics._graphics.antialiasing {
        1 => 2,
        2 => 4,
        3 => 8,
        _ => 1,
    };

    let _exposure = (_graphics._graphics.brightness as f32 / 100.0).log2();

    for (_entity, _color_grading) in &mut _cameras {
        _commands
            .entity(_entity)
            .insert(Msaa::from_samples(_samples));

        if let Some(mut _color_grading) = _color_grading {
            _color_grading.global.exposure = _exposure;
        } else {
            _commands.entity(_entity).insert(ColorGrading {
                global: ColorGradingGlobal {
                    exposure: _exposure,
                    ..Default::default()
                },
                ..Default::default()
            });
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

        let _storage = Arc::clone(&_session.storage);

        let _window_mode = if _config.graphics.fullscreen {
            WindowMode::BorderlessFullscreen(MonitorSelection::Current)
        } else {
            WindowMode::Windowed
        };

        let _present_mode = if _config.graphics.fps_limit == 1 {
            PresentMode::AutoNoVsync
        } else {
            PresentMode::AutoVsync
        };

        let _limiter = match _config.graphics.fps_limit {
            2 => Limiter::from_framerate(30.0),
            3 => Limiter::from_framerate(60.0),
            4 => Limiter::from_framerate(120.0),
            5 => Limiter::from_framerate(144.0),
            6 => Limiter::from_framerate(240.0),
            _ => Limiter::Off,
        };

        _app.add_plugins(
            DefaultPlugins
                .set(WindowPlugin {
                    primary_window: Some(bevy::prelude::Window {
                        resolution: (_config.graphics.width, _config.graphics.height).into(),
                        mode: _window_mode,
                        present_mode: _present_mode,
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

        _app.add_plugins(FramepacePlugin);

        _app.insert_resource(FramepaceSettings { limiter: _limiter });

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

        _app.add_systems(
            Update,
            (
                _check_stop_signal,
                _update_mods,
                _apply_camera_graphics_settings,
            ),
        );

        let _app_pointer = (&mut _app as *mut App).cast::<c_void>();

        let _callbacks = {
            let _storage = _storage
                .lock()
                .unwrap_or_else(|_poisoned| _poisoned.into_inner());

            _storage
                .runtime_ids_in_load_order()
                .into_iter()
                .filter_map(|_runtime_id| {
                    let _mod = _storage.get(_runtime_id)?;
                    let _native = _mod.native.as_ref()?;
                    let (_context, _functions) = _native.callback_functions()?;

                    Some((_runtime_id, _context, _functions))
                })
                .collect::<Vec<_>>()
        };

        for (_runtime_id, _context, _functions) in _callbacks {
            if let abi_stable::std_types::RResult::RErr(_error) =
                (_functions.register_app)(_context, _app_pointer)
            {
                bevy::log::error!(
                    "Native mod {} register_app failed: {:?}",
                    _runtime_id.0,
                    _error
                );
            }
        }

        drop(_storage);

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
