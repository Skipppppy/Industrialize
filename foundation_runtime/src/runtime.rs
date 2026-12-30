use abi_stable::external_types::RMutex;
use abi_stable::std_types::{RArc, RBox};
use app::app_runtime;
use foundation_api::registry_interface_TO;
use session::{foundation_runtime_error, game_session};
use sim::config::{GameConfig, load_config};
use std::path::Path;

pub mod app;
pub mod session;

#[allow(non_camel_case_types)]
pub struct foundation_runtime {
    _pending_session: Option<game_session>,
    _stop_requested: RArc<RMutex<bool>>,
    _running: bool,
    _finished: bool,
    _shutdown: bool,
    _shutdown_errors: Vec<(u64, u32)>,
    _config: Option<GameConfig>,
}

impl foundation_runtime {
    pub fn new() -> Self {
        Self {
            _pending_session: None,
            _stop_requested: RArc::new(RMutex::new(false)),
            _running: false,
            _finished: false,
            _shutdown: false,
            _shutdown_errors: Vec::new(),
            _config: None,
        }
    }

    pub fn initialize(
        &mut self,
        _mods_path: &Path,
        _config_path: &Path,
        _stop_requested: RArc<RMutex<bool>>,
        _registry: registry_interface_TO<'static, RBox<()>>,
    ) -> Result<(), foundation_runtime_error> {
        if self._shutdown {
            return Err(foundation_runtime_error::runtime_stopped);
        }

        if self._running {
            return Err(foundation_runtime_error::session_already_running);
        }

        if self._pending_session.is_some() {
            return Err(foundation_runtime_error::session_already_initialized);
        }

        let _config = load_config(_config_path).map_err(|_error| {
            foundation_runtime_error::config_loading_failed(_error.to_string())
        })?;

        self._stop_requested = _stop_requested;
        self._config = Some(_config);
        self._pending_session = Some(game_session::load(_mods_path, _registry)?);

        Ok(())
    }

    pub fn run(&mut self) -> Result<(), std::io::Error> {
        if self._shutdown {
            return Err(std::io::Error::new(
                std::io::ErrorKind::BrokenPipe,
                "runtime has been stopped",
            ));
        }

        if self._running {
            return Err(std::io::Error::new(
                std::io::ErrorKind::AlreadyExists,
                "game is already running",
            ));
        }

        let Some(_session) = self._pending_session.take() else {
            return Err(std::io::Error::new(
                std::io::ErrorKind::InvalidInput,
                "game session is not initialized",
            ));
        };

        self._running = true;
        self._finished = false;

        let Some(_config) = self._config.take() else {
            return Err(std::io::Error::new(
                std::io::ErrorKind::InvalidInput,
                "game config is not initialized",
            ));
        };

        self._shutdown_errors = app_runtime::run(_session, self._stop_requested.clone(), _config);

        self._running = false;
        self._finished = true;

        Ok(())
    }

    pub fn is_running(&self) -> bool {
        self._running
    }

    pub fn has_finished(&self) -> bool {
        self._finished
    }

    pub fn shutdown_session(&mut self) -> Vec<(u64, u32)> {
        let mut _errors = std::mem::take(&mut self._shutdown_errors);

        if let Some(mut _session) = self._pending_session.take() {
            _errors.extend(
                _session
                    .shutdown()
                    .into_iter()
                    .map(|(_runtime_id, _error)| (_runtime_id.0, 1)),
            );
        }

        _errors
    }

    pub fn shutdown_app(&mut self) {
        if self._shutdown {
            return;
        }

        self.shutdown_session();
        self._shutdown = true;
    }
}

impl Drop for foundation_runtime {
    fn drop(&mut self) {
        self.shutdown_app();
    }
}
