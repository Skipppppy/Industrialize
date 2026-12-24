use crate::runtime::session::{foundation_game_data, game_session, mod_registry_resource};
use bevy::app::AppExit;
use bevy::log::{Level, LogPlugin};
use bevy::prelude::{App, DefaultPlugins, MessageWriter, PluginGroup, Res, Resource, Update};
use std::io::Read;
use std::sync::Arc;
use std::sync::{
    Mutex,
    mpsc::{self, Receiver},
};

#[allow(non_camel_case_types)]
#[derive(Resource)]
struct app_stop_receiver(Mutex<Receiver<()>>);

#[allow(non_camel_case_types)]
#[derive(Resource)]
struct app_session_data {
    _session: Option<game_session>,
}

#[allow(non_camel_case_types)]
pub struct app_runtime;

impl app_runtime {
    pub fn run(_session: game_session) -> Vec<(u64, u32)> {
        let (_stop_sender, _stop_receiver) = mpsc::channel();

        std::thread::spawn(move || {
            let mut _stdin = std::io::stdin();
            let mut _signal = [0u8; 1];

            let _ = _stdin.read_exact(&mut _signal);
            let _ = _stop_sender.send(());
        });

        let mut _app = App::new();

        _app.add_plugins(DefaultPlugins.set(LogPlugin {
            level: Level::ERROR,
            filter: "error".to_string(),
            ..Default::default()
        }));

        _app.insert_resource(app_stop_receiver(Mutex::new(_stop_receiver)));

        _app.insert_resource(foundation_game_data {
            items: _session.item_database.clone(),
        });

        _app.insert_resource(mod_registry_resource {
            registry: Arc::clone(&_session.registry),
        });

        _app.insert_resource(app_session_data {
            _session: Some(_session),
        });

        _app.add_systems(Update, _check_stop);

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

fn _check_stop(_receiver: Res<app_stop_receiver>, mut _exit: MessageWriter<AppExit>) {
    let _received = _receiver
        .0
        .lock()
        .unwrap_or_else(|_poisoned| _poisoned.into_inner())
        .try_recv()
        .is_ok();

    if _received {
        _exit.write(AppExit::Success);
    }
}
