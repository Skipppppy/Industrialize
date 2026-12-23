use crate::mods::loader::{discover_and_load_mods, mod_loading_error};
use crate::mods::native::native_mod_error;
use crate::mods::registry::mod_registry;
use crate::mods::runtime::mod_runtime_id;
use bevy::app::AppExit;
use bevy::log::{Level, LogPlugin};
use bevy::prelude::{App, DefaultPlugins, MessageWriter, PluginGroup, Res, Resource, Update};
use bevy::window::{ExitCondition, WindowPlugin};
use bevy::winit::{WinitPlugin, WinitSettings};
use sim::data::items::{item_database, item_load_error, load_item_database_from_paths};
use std::path::Path;
use std::sync::{
    Arc, Mutex,
    atomic::{AtomicBool, Ordering},
};
use std::thread::JoinHandle;

#[allow(non_camel_case_types)]
#[derive(Resource)]
struct runtime_control {
    _stop_requested: Arc<AtomicBool>,
}

#[allow(non_camel_case_types)]
pub struct foundation_runtime {
    pub registry: Arc<Mutex<mod_registry>>,
    pub item_database: item_database,
    _stop_requested: Arc<AtomicBool>,
    _game_thread: Option<JoinHandle<()>>,
    _game_started: bool,
    _shutdown: bool,
}

#[allow(non_camel_case_types)]
pub enum foundation_runtime_error {
    mod_loading_failed(mod_loading_error),
    base_mod_instance_missing,
    item_data_loading_failed(item_load_error),
}

#[allow(non_camel_case_types)]
#[derive(Resource, Clone)]
pub struct foundation_game_data {
    pub items: item_database,
}

#[allow(non_camel_case_types)]
#[derive(Resource, Clone)]
pub struct mod_registry_resource {
    pub registry: Arc<Mutex<mod_registry>>,
}

impl foundation_runtime {
    pub fn initialize(_mods_path: &Path) -> Result<Self, foundation_runtime_error> {
        let _report = discover_and_load_mods(_mods_path)
            .map_err(foundation_runtime_error::mod_loading_failed)?;

        let _item_paths = _report
            .registry
            .iter_in_load_order()
            .map(|_mod| _mod.path.join("assets").join("data").join("items"))
            .collect::<Vec<_>>();

        let _item_database = load_item_database_from_paths(&_item_paths)
            .map_err(foundation_runtime_error::item_data_loading_failed)?;

        Ok(Self {
            registry: Arc::new(Mutex::new(_report.registry)),
            item_database: _item_database,
            _stop_requested: Arc::new(AtomicBool::new(false)),
            _game_thread: None,
            _game_started: false,
            _shutdown: false,
        })
    }

    pub fn run(&mut self) -> Result<(), std::io::Error> {
        let _item_database = self.item_database.clone();
        let _registry = Arc::clone(&self.registry);
        if self._game_started {
            return Err(std::io::Error::new(
                std::io::ErrorKind::AlreadyExists,
                "the game session has already been started",
            ));
        }

        let _stop_requested = Arc::clone(&self._stop_requested);

        let _thread = std::thread::Builder::new()
            .name("industrialize-game".to_string())
            .spawn(move || {
                let mut _app = App::new();

                _app.add_plugins(
                    DefaultPlugins
                        .set(WinitPlugin {
                            run_on_any_thread: true,
                            ..Default::default()
                        })
                        .set(LogPlugin {
                            level: Level::ERROR,
                            filter: "error".to_string(),
                            ..Default::default()
                        })
                        .set(WindowPlugin {
                            exit_condition: ExitCondition::OnPrimaryClosed,
                            close_when_requested: true,
                            ..Default::default()
                        }),
                );
                _app.insert_resource(foundation_game_data {
                    items: _item_database,
                });

                _app.insert_resource(mod_registry_resource {
                    registry: _registry,
                });

                _app.insert_resource(runtime_control { _stop_requested });

                _app.insert_resource(WinitSettings::continuous());
                _app.add_systems(Update, _check_stop);
                _app.run();
            })?;

        self._game_thread = Some(_thread);
        self._game_started = true;

        Ok(())
    }

    pub fn is_running(&self) -> bool {
        self._game_thread
            .as_ref()
            .is_some_and(|_thread| !_thread.is_finished())
    }

    pub fn has_finished(&self) -> bool {
        self._game_thread
            .as_ref()
            .is_some_and(|_thread| _thread.is_finished())
    }

    pub fn is_shutdown(&self) -> bool {
        self._shutdown
    }

    pub fn shutdown(&mut self) -> Vec<(mod_runtime_id, native_mod_error)> {
        if self._shutdown {
            return Vec::new();
        }

        self._stop_requested.store(true, Ordering::Release);

        if let Some(_thread) = self._game_thread.take() {
            let _ = _thread.join();
        }

        self._shutdown = true;
        self.registry
            .lock()
            .unwrap_or_else(|_poisoned| _poisoned.into_inner())
            .shutdown_all()
    }
}

fn _check_stop(_control: Res<runtime_control>, mut _app_exit: MessageWriter<AppExit>) {
    if _control._stop_requested.load(Ordering::Acquire) {
        _app_exit.write(AppExit::Success);
    }
}
