//! User-scoped IPC between the headless daemon and the configuration GUI.
//!
//! * Windows: a named pipe (`\\.\pipe\cool-gamepad-daemon`)
//! * Linux: an abstract local socket
//! * macOS / other Unix: a Unix domain socket in the user's runtime directory
//!
//! Each call opens a short-lived connection and exchanges one JSON line. That
//! keeps the protocol simple and makes a GUI crash harmless: the daemon simply
//! stops seeing snapshots and releases any capture lease.

use cool_gamepad_core::protocol::{Request, Response};
use interprocess::local_socket::{
    prelude::*, GenericFilePath, GenericNamespaced, ListenerOptions, Name, Stream,
};
use std::io::{self, BufRead, BufReader, Write};
use std::sync::Arc;
use std::thread;

const SOCKET_NAME: &str = "cool-gamepad-daemon";

fn socket_name() -> io::Result<Name<'static>> {
    if GenericNamespaced::is_supported() {
        Ok(SOCKET_NAME
            .to_ns_name::<GenericNamespaced>()?
            .into_owned())
    } else {
        let base = std::env::var_os("XDG_RUNTIME_DIR")
            .map(std::path::PathBuf::from)
            .unwrap_or_else(std::env::temp_dir);
        std::fs::create_dir_all(&base)?;
        let path = base.join("cool-gamepad.sock");
        Ok(path.to_fs_name::<GenericFilePath>()?.into_owned())
    }
}

/// Sends one request and waits for the daemon's reply.
///
/// Windows named pipes do not support I/O timeouts (the interprocess crate
/// returns `Unsupported`), so the transport is deliberately blocking. The GUI
/// exposes a short connection failure as offline state; a stalled daemon is a
/// process-level bug rather than something the socket layer can recover from.
pub fn call(request: &Request) -> io::Result<Response> {
    let mut conn = BufReader::new(Stream::connect(socket_name()?)?);

    let mut payload = serde_json::to_string(request).map_err(io::Error::other)?;
    payload.push('\n');
    conn.get_mut().write_all(payload.as_bytes())?;
    conn.get_mut().flush()?;

    let mut line = String::new();
    conn.read_line(&mut line)?;
    if line.trim().is_empty() {
        return Err(io::Error::new(
            io::ErrorKind::UnexpectedEof,
            "daemon closed the connection without replying",
        ));
    }
    serde_json::from_str(&line)
        .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e.to_string()))
}

/// Binds the socket and starts the accept loop in a background thread.
///
/// Binding happens synchronously so the caller can detect an already-running
/// daemon (`AddrInUse`) before it starts polling a controller.
pub fn spawn_server<F>(handler: F) -> io::Result<thread::JoinHandle<()>>
where
    F: Fn(Request) -> Response + Send + Sync + 'static,
{
    let name = socket_name()?;
    let listener = ListenerOptions::new().name(name).create_sync()?;
    let handler = Arc::new(handler);

    thread::Builder::new()
        .name("gamepad-ipc".to_string())
        .spawn(move || {
            for incoming in listener.incoming() {
                let stream = match incoming {
                    Ok(stream) => stream,
                    Err(error) => {
                        eprintln!("cool-gamepad: IPC accept failed: {error}");
                        continue;
                    }
                };
                let handler = Arc::clone(&handler);
                let _ = thread::Builder::new()
                    .name("gamepad-ipc-conn".to_string())
                    .spawn(move || handle(stream, &*handler));
            }
        })
}

fn handle<F>(stream: Stream, handler: &F)
where
    F: Fn(Request) -> Response,
{
    let mut reader = BufReader::new(stream);

    let mut line = String::new();
    if reader.read_line(&mut line).is_err() {
        return;
    }
    let response = match serde_json::from_str::<Request>(line.trim()) {
        Ok(request) => handler(request),
        Err(error) => Response::error(format!("invalid request: {error}")),
    };
    write_response(reader.get_mut(), &response);
}

fn write_response(stream: &mut Stream, response: &Response) {
    let Ok(mut payload) = serde_json::to_string(response) else {
        return;
    };
    payload.push('\n');
    let _ = stream.write_all(payload.as_bytes());
    let _ = stream.flush();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[ignore = "uses the real daemon socket; run manually when no daemon is running"]
    fn server_and_client_exchange_one_message() {
        let server = spawn_server(|_request| Response::error("pong")).unwrap();
        let response = call(&Request::Snapshot).unwrap();
        match response {
            Response::Error { message } => assert_eq!(message, "pong"),
            Response::State { .. } => panic!("expected the test error response"),
        }
        drop(server);
    }
}
