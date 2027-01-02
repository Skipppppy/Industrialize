use crate::message::{ipc_auth_token, ipc_command, ipc_response};
use crate::transport::{
    accept, authenticate_client, authenticate_server, connect, create_listener, receive_message,
    send_message,
};
use std::io::BufReader;
use std::{process, thread};

#[test]
fn ipc_message_exchange() {
    let _name = format!("industrialize-ipc-test-{}", process::id());
    let _listener = create_listener(&_name).unwrap();

    let _server = thread::spawn(move || {
        let mut _stream = accept(&_listener).unwrap();
        let mut _reader = BufReader::new(_stream);

        let _command: ipc_command = receive_message(&mut _reader).unwrap();
        assert!(matches!(_command, ipc_command::ping));

        send_message(_reader.get_mut(), &ipc_response::pong).unwrap();
    });

    let mut _stream = connect(&_name).unwrap();

    send_message(&mut _stream, &ipc_command::ping).unwrap();

    let mut _reader = BufReader::new(_stream);
    let _response: ipc_response = receive_message(&mut _reader).unwrap();

    assert!(matches!(_response, ipc_response::pong));

    _server.join().unwrap();
}

#[test]
fn ipc_authentication_success() {
    let _name = format!("industrialize-ipc-auth-{}", process::id());
    let _token = ipc_auth_token::generate().unwrap();
    let _server_token = _token.clone();
    let _listener = create_listener(&_name).unwrap();

    let _server = thread::spawn(move || {
        let mut _stream = accept(&_listener).unwrap();
        authenticate_server(&mut _stream, &_server_token).unwrap();
    });

    let mut _stream = connect(&_name).unwrap();
    authenticate_client(&mut _stream, &_token).unwrap();

    _server.join().unwrap();
}

#[test]
fn ipc_authentication_rejected() {
    let _name = format!("industrialize-ipc-auth-reject-{}", process::id());
    let _server_token = ipc_auth_token::generate().unwrap();
    let _client_token = ipc_auth_token::generate().unwrap();
    let _listener = create_listener(&_name).unwrap();

    let _server = thread::spawn(move || {
        let mut _stream = accept(&_listener).unwrap();
        authenticate_server(&mut _stream, &_server_token)
    });

    let mut _stream = connect(&_name).unwrap();
    let _result = authenticate_client(&mut _stream, &_client_token);

    assert!(_result.is_err());
    assert_eq!(
        _server.join().unwrap().unwrap_err().kind(),
        std::io::ErrorKind::PermissionDenied
    );
}
