// Headless controller mapping daemon.
//
// Responsibilities:
//   * poll the controller through SDL3 without owning any window
//   * run the mapping engine and inject keyboard / mouse input
//   * own the config file and expose it over the local IPC socket
//   * install / remove login autostart for itself (the GUI is not autostarted)

#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod config_store;
mod demo;
mod dispatch;
mod platform;
mod sdl_input;
mod state;

use cool_gamepad_core::protocol::Request;
use state::{DaemonState, SharedState};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let has = |name: &str| args.iter().any(|arg| arg == name);

    if has("--help") || has("-h") {
        println!(
            "cool-gamepad-daemon - headless controller mapper\n\n\
             --demo                 use a synthetic controller instead of SDL\n\
             --selftest             write diagnostics to the temp directory\n\
             --install-autostart    start the daemon at login\n\
             --remove-autostart     stop starting the daemon at login\n\
             --quit                 ask the running daemon to exit\n\
             --status               print the running daemon's state as JSON\n\
             --version              print the daemon version\n\n\
             The configuration window is the separate cool-gamepad executable."
        );
        return;
    }
    if has("--version") {
        println!("cool-gamepad-daemon {}", env!("CARGO_PKG_VERSION"));
        return;
    }
    if has("--selftest") {
        selftest();
        return;
    }
    if has("--install-autostart") {
        match platform::set_autostart(true) {
            Ok(()) => println!("cool-gamepad-daemon will start at login"),
            Err(error) => eprintln!("autostart install failed: {error}"),
        }
        return;
    }
    if has("--remove-autostart") {
        match platform::set_autostart(false) {
            Ok(()) => println!("cool-gamepad-daemon will no longer start at login"),
            Err(error) => eprintln!("autostart removal failed: {error}"),
        }
        return;
    }
    if has("--quit") {
        let _ = cool_gamepad_ipc::call(&Request::Shutdown);
        return;
    }
    if has("--status") {
        match cool_gamepad_ipc::call(&Request::Snapshot) {
            Ok(response) => {
                println!(
                    "{}",
                    serde_json::to_string_pretty(&response).unwrap_or_default()
                );
            }
            Err(error) => eprintln!("daemon is not running: {error}"),
        }
        return;
    }

    // A second daemon would shadow the first one's socket and fight over the
    // controller; if the socket already answers, assume we are the duplicate.
    if cool_gamepad_ipc::call(&Request::Snapshot).is_ok() {
        eprintln!("cool-gamepad-daemon is already running");
        return;
    }

    let loaded = config_store::load();
    let mut startup_error = loaded.error.clone();
    let mut warnings = loaded.warnings.clone();
    let mut config_path = loaded.path.display().to_string();

    if !platform::injection_available() {
        let message = "Input injection is not implemented on this platform yet; mapping will not work.";
        startup_error = Some(match startup_error {
            Some(existing) => format!("{existing}\n{message}"),
            None => message.to_string(),
        });
    }

    if loaded.needs_save {
        match config_store::save(&loaded.config) {
            Ok(path) => {
                config_path = path.display().to_string();
                warnings.push(format!(
                    "v1 mappings imported; saved as v2 at {}",
                    path.display()
                ));
            }
            Err(error) => {
                let message = format!("Could not migrate the v1 mappings: {error}");
                startup_error = Some(match startup_error {
                    Some(existing) => format!("{existing}\n{message}"),
                    None => message,
                });
            }
        }
    }

    let autostart = platform::is_autostart_enabled();
    let state = DaemonState::new(loaded.config, config_path, autostart, startup_error);
    let shared: SharedState = Arc::new(Mutex::new(state));
    if !warnings.is_empty() {
        let mut state = shared.lock().unwrap();
        for warning in warnings {
            state.note("CONFIG", warning);
        }
    }

    let stop = Arc::new(AtomicBool::new(false));
    let shared_for_ipc = Arc::clone(&shared);
    let stop_for_ipc = Arc::clone(&stop);
    let server = match cool_gamepad_ipc::spawn_server(move |request: Request| {
        dispatch::dispatch(request, &shared_for_ipc, &stop_for_ipc)
    }) {
        Ok(handle) => handle,
        Err(error) => {
            eprintln!("could not start the IPC server: {error}");
            return;
        }
    };
    let _ = server;

    let use_demo = has("--demo");
    let result = if use_demo {
        demo::run(Arc::clone(&shared), Arc::clone(&stop))
    } else {
        sdl_input::run(Arc::clone(&shared), Arc::clone(&stop))
    };

    if let Err(error) = result {
        if let Ok(mut state) = shared.lock() {
            state.set_error(Some(error));
            state.note("SYSTEM", "controller backend failed to start");
        }
        // Keep the IPC server alive so the GUI can show the error and let the
        // user edit mappings. Exit via `--quit` or Shutdown.
        while !stop.load(Ordering::Relaxed) {
            std::thread::sleep(Duration::from_millis(200));
        }
        if let Ok(mut state) = shared.lock() {
            state.shutdown();
        }
    }
}

fn selftest() {
    let mut out = String::new();
    out.push_str("cool-gamepad-daemon :: self test\n");
    out.push_str(&format!("version : {}\n", env!("CARGO_PKG_VERSION")));
    out.push_str(&format!("platform: {}\n", platform::NAME));
    out.push_str(&format!(
        "exe     : {}\n",
        std::env::current_exe()
            .map(|path| path.display().to_string())
            .unwrap_or_default()
    ));
    out.push_str(&format!(
        "autostart: {}\n\n",
        platform::is_autostart_enabled()
    ));
    out.push_str(&sdl_input::selftest_report());
    out.push('\n');
    out.push_str(&cool_gamepad_core::selftest_report());

    let temp_path = std::env::temp_dir().join("cool-gamepad-daemon-selftest.txt");
    if std::fs::write(&temp_path, &out).is_err() {
        if let Ok(exe) = std::env::current_exe() {
            let _ = std::fs::write(exe.with_file_name("cool-gamepad-daemon-selftest.txt"), &out);
        }
    }
    println!("{out}");
}
