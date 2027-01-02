use crate::message::{ipc_auth_request, ipc_auth_token, ipc_error, ipc_response};
use interprocess::local_socket::{
    GenericNamespaced, ListenerNonblockingMode, ListenerOptions, prelude::*,
};
use serde::{Serialize, de::DeserializeOwned};
use std::io::{self, BufRead, BufReader, Write};
use std::thread;
use std::time::{Duration, Instant};

pub type ipc_stream = LocalSocketStream;

pub fn create_listener(_name: &str) -> io::Result<LocalSocketListener> {
    let _name = _name.to_ns_name::<GenericNamespaced>()?;
    ListenerOptions::new().name(_name).create_sync()
}

pub fn accept(_listener: &LocalSocketListener) -> io::Result<LocalSocketStream> {
    _listener.accept()
}

pub fn accept_timeout(
    _listener: &LocalSocketListener,
    _timeout: Duration,
) -> io::Result<LocalSocketStream> {
    _listener.set_nonblocking(ListenerNonblockingMode::Accept)?;

    let _deadline = Instant::now() + _timeout;

    loop {
        match _listener.accept() {
            Ok(_stream) => return Ok(_stream),
            Err(_error) if _error.kind() == io::ErrorKind::WouldBlock => {
                if Instant::now() >= _deadline {
                    return Err(io::Error::new(
                        io::ErrorKind::TimedOut,
                        "IPC connection timeout",
                    ));
                }

                thread::sleep(Duration::from_millis(10));
            }
            Err(_error) => return Err(_error),
        }
    }
}

pub fn connect(_name: &str) -> io::Result<LocalSocketStream> {
    let _name = _name.to_ns_name::<GenericNamespaced>()?;
    LocalSocketStream::connect(_name)
}

pub fn send_message<T: Serialize>(_stream: &mut impl Write, _message: &T) -> io::Result<()> {
    serde_json::to_writer(&mut *_stream, _message)
        .map_err(|_error| io::Error::new(io::ErrorKind::InvalidData, _error))?;
    _stream.write_all(b"\n")?;
    _stream.flush()
}

pub fn receive_message<T: DeserializeOwned>(_stream: &mut impl BufRead) -> io::Result<T> {
    let mut _line = String::new();

    if _stream.read_line(&mut _line)? == 0 {
        return Err(io::Error::new(
            io::ErrorKind::UnexpectedEof,
            "connection closed",
        ));
    }

    serde_json::from_str(&_line)
        .map_err(|_error| io::Error::new(io::ErrorKind::InvalidData, _error))
}

pub fn authenticate_server(
    _stream: &mut LocalSocketStream,
    _token: &ipc_auth_token,
) -> io::Result<()> {
    let mut _reader = BufReader::new(_stream);
    let _request: ipc_auth_request = receive_message(&mut _reader)?;

    if !_token.verify(&_request._token) {
        send_message(
            _reader.get_mut(),
            &ipc_response::rejected(ipc_error::authentication_failed),
        )?;

        return Err(io::Error::new(
            io::ErrorKind::PermissionDenied,
            "authentication failed",
        ));
    }

    send_message(_reader.get_mut(), &ipc_response::authenticated)
}

pub fn authenticate_client(
    _stream: &mut LocalSocketStream,
    _token: &ipc_auth_token,
) -> io::Result<()> {
    send_message(
        _stream,
        &ipc_auth_request {
            _token: _token.clone(),
        },
    )?;

    let mut _reader = BufReader::new(_stream);
    let _response: ipc_response = receive_message(&mut _reader)?;

    match _response {
        ipc_response::authenticated => Ok(()),
        ipc_response::rejected(_) => Err(io::Error::new(
            io::ErrorKind::PermissionDenied,
            "authentication rejected",
        )),
        _ => Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "unexpected authentication response",
        )),
    }
}
