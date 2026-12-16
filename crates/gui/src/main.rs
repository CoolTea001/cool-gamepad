//! On-demand configuration window for the cool-gamepad daemon.
//!
//! This process never polls a controller and never injects input. It proxies
//! the few IPC commands to the daemon and exits as soon as its window closes,
//! so there is no Tauri/WebView footprint in the background.

#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

use cool_gamepad_core::keys::{self, KeyOption};
use cool_gamepad_core::protocol::{Request, Response, PROTOCOL_VERSION};
use std::process::{Command, Stdio};

#[tauri::command]
fn daemon_call(request: Request) -> Result<Response, String> {
    let response = cool_gamepad_ipc::call(&request).map_err(|error| error.to_string())?;
    if let Response::State { snapshot } = &response {
        if snapshot.protocol != PROTOCOL_VERSION {
            return Err(format!(
                "The daemon speaks protocol {} but this window expects {}. Restart or update both programs.",
                snapshot.protocol, PROTOCOL_VERSION
            ));
        }
    }
    Ok(response)
}

#[tauri::command]
fn key_catalog() -> Vec<KeyOption> {
    keys::catalog()
}

/// Starts the daemon if it is not already answering on the IPC socket.
/// Returns true when a new daemon process was spawned.
#[tauri::command]
fn ensure_daemon() -> Result<bool, String> {
    if cool_gamepad_ipc::call(&Request::Snapshot).is_ok() {
        return Ok(false);
    }

    let daemon = daemon_path()?;
    let mut command = Command::new(&daemon);
    command
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());

    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        command.creation_flags(CREATE_NO_WINDOW);
    }

    command
        .spawn()
        .map_err(|error| format!("Could not start {}: {error}", daemon.display()))?;
    Ok(true)
}

fn daemon_path() -> Result<std::path::PathBuf, String> {
    if let Some(path) = std::env::var_os("COOL_GAMEPAD_DAEMON") {
        let path = std::path::PathBuf::from(path);
        if path.is_file() {
            return Ok(path);
        }
        return Err(format!(
            "COOL_GAMEPAD_DAEMON points at a file that does not exist: {}",
            path.display()
        ));
    }

    let exe = std::env::current_exe()
        .map_err(|error| format!("Could not locate the GUI executable: {error}"))?;
    let name = if cfg!(windows) {
        "cool-gamepad-daemon.exe"
    } else {
        "cool-gamepad-daemon"
    };
    let candidate = exe.with_file_name(name);
    if candidate.is_file() {
        return Ok(candidate);
    }

    // Development convenience: `cargo run -p cool-gamepad` lives in
    // target/debug, next to the daemon binary built by the same command.
    for profile in ["debug", "release"] {
        if let Some(target_dir) = exe.parent().and_then(|parent| parent.parent()) {
            let candidate = target_dir
                .join(profile)
                .join(if cfg!(windows) {
                    "cool-gamepad-daemon.exe"
                } else {
                    "cool-gamepad-daemon"
                });
            if candidate.is_file() {
                return Ok(candidate);
            }
        }
    }

    Err(format!(
        "Could not find {name} next to {}. Build it with `cargo build -p cool-gamepad-daemon` or set COOL_GAMEPAD_DAEMON.",
        exe.display()
    ))
}

fn main() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            daemon_call,
            key_catalog,
            ensure_daemon
        ])
        .run(tauri::generate_context!())
        .expect("error while running Cool Gamepad");
}
