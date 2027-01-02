use serde::{Deserialize, Serialize};
use subtle::ConstantTimeEq;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum ipc_command {
    ping,
    status,
    stop,
    shutdown,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum ipc_response {
    pong,
    status(ipc_game_status),
    accepted,
    rejected(ipc_error),
    authenticated,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum ipc_game_status {
    starting,
    running,
    stopping,
    stopped,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum ipc_error {
    already_stopping,
    not_running,
    internal_error,
    authentication_failed,
}

#[allow(non_camel_case_types)]
#[derive(Clone, serde::Serialize, serde::Deserialize)]
#[serde(transparent)]
pub struct ipc_auth_token {
    _bytes: [u8; 32],
}

impl ipc_auth_token {
    pub fn generate() -> Result<Self, getrandom::Error> {
        let mut _bytes = [0u8; 32];
        getrandom::fill(&mut _bytes)?;
        Ok(Self { _bytes })
    }

    pub fn verify(&self, _other: &Self) -> bool {
        bool::from(self._bytes.ct_eq(&_other._bytes))
    }
}

#[allow(non_camel_case_types)]
#[derive(serde::Serialize, serde::Deserialize)]
pub struct ipc_auth_request {
    pub _token: ipc_auth_token,
}
