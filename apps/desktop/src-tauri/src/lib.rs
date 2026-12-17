//! cool-gamepad: a gamepad-to-keyboard mapper that lives in the tray.
//!
//! One process, two surfaces:
//!
//! * a tray icon that owns the mapping loop's lifetime
//! * a configuration window, created on demand and destroyed when it closes,
//!   so no WebView stays resident while the app is only mapping
//!
//! Closing the window destroys its webview and the process keeps running:
//! mapping lives on the controller thread, not in the window. That is what
//! makes "tray only" cost tens of megabytes instead of a full WebView tree,
//! while still having a normal Tauri UI when it is open.

mod autostart;
mod config_store;
mod controller;
pub mod injector;
pub mod state;
mod tray;

use cool_gamepad_core::keys::{self, KeyOption};
use cool_gamepad_core::mapping::{Source, Target};
use cool_gamepad_core::sim::{SimKind, SimStick, SimTrigger};
use serde::Serialize;
use state::{AppState, CaptureKind, Shared, Snapshot};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Instant;
use tauri::{AppHandle, Manager, RunEvent, WebviewWindowBuilder, WindowEvent};

pub const PLATFORM: &str = platform_name();
pub const MAIN_WINDOW: &str = "main";

const fn platform_name() -> &'static str {
    #[cfg(target_os = "windows")]
    {
        "windows"
    }
    #[cfg(target_os = "macos")]
    {
        "macos"
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        "linux"
    }
}

/// Managed state shared by every command, the tray and the input thread.
pub struct App {
    shared: Shared,
    stop: Arc<AtomicBool>,
}

impl App {
    fn shared(&self) -> &Shared {
        &self.shared
    }
}

// ---------------------------------------------------------------- commands

#[derive(Serialize)]
#[serde(tag = "status", rename_all = "snake_case")]
pub enum Reply {
    // Boxed: a Snapshot is ~280 bytes and the error variant only 24, and this
    // crosses the command boundary often enough to matter.
    State { snapshot: Box<Snapshot> },
    Error { message: String },
}

/// Snapshot after a mutation, plus a tray refresh so the menu never shows a
/// stale "active"/"paused" label after a window edit.
fn apply(app: &AppHandle, f: impl FnOnce(&mut AppState, &injector::Injector) -> Result<(), String>) -> Reply {
    let shared = app.state::<App>().shared().clone();
    let reply = shared.with(|state, injector| match f(state, injector) {
        Ok(()) => Reply::State {
            snapshot: Box::new(state.snapshot(Instant::now(), injector)),
        },
        Err(message) => Reply::Error { message },
    });
    tray::refresh(app, &shared);
    reply
}

#[tauri::command]
fn snapshot(app: AppHandle) -> Snapshot {
    app.state::<App>()
        .shared()
        .snapshot(Instant::now())
}

#[tauri::command]
fn key_catalog() -> Vec<KeyOption> {
    keys::catalog()
}

#[tauri::command]
fn set_enabled(app: AppHandle, enabled: bool) -> Reply {
    apply(&app, |state, _| {
        state.set_enabled(enabled);
        Ok(())
    })
}

#[tauri::command]
fn set_binding(app: AppHandle, source: Source, target: Target) -> Reply {
    apply(&app, |state, _| state.set_binding(source, target))
}

#[tauri::command]
fn remove_binding(app: AppHandle, source: Source) -> Reply {
    apply(&app, |state, _| {
        state.remove_binding(source);
        Ok(())
    })
}

#[tauri::command]
fn clear_bindings(app: AppHandle) -> Reply {
    apply(&app, |state, _| {
        state.clear_bindings();
        Ok(())
    })
}

#[tauri::command]
fn set_toggle_combo(app: AppHandle, combo: Option<u16>) -> Reply {
    apply(&app, |state, _| {
        state.set_toggle_combo(combo);
        Ok(())
    })
}

#[tauri::command]
fn start_capture(app: AppHandle, kind: CaptureKind) -> Reply {
    apply(&app, |state, injector| state.start_capture(kind, injector))
}

#[tauri::command]
fn cancel_capture(app: AppHandle) -> Reply {
    apply(&app, |state, _| {
        state.cancel_capture();
        Ok(())
    })
}

#[tauri::command]
fn finish_binding(app: AppHandle, source: Source, target: Target) -> Reply {
    apply(&app, |state, _| state.finish_binding(source, target))
}

#[tauri::command]
fn finish_toggle(app: AppHandle, combo: u16) -> Reply {
    apply(&app, |state, _| state.finish_toggle(combo))
}

#[tauri::command]
fn set_autostart(app: AppHandle, enabled: bool) -> Reply {
    let handle = app.clone();
    apply(&app, |state, _| state.set_autostart(&handle, enabled))
}

// ------------------------------------------------------------- simulation
//
// The test page plays a virtual controller: these commands push state into the
// same engine hardware feeds, so the app reacts exactly as it would to a real
// pad, but the outputs are recorded instead of injected.

#[tauri::command]
fn sim_connect(app: AppHandle, kind: SimKind) -> Reply {
    apply(&app, |state, _| state.sim_connect(kind))
}

#[tauri::command]
fn sim_disconnect(app: AppHandle) -> Reply {
    apply(&app, |state, _| {
        state.sim_disconnect();
        Ok(())
    })
}

#[tauri::command]
fn sim_button(app: AppHandle, bit: u16, down: bool) -> Reply {
    apply(&app, |state, _| state.sim_button(bit, down, Instant::now()))
}

#[tauri::command]
fn sim_buttons(app: AppHandle, mask: u16) -> Reply {
    apply(&app, |state, _| state.sim_buttons(mask, Instant::now()))
}

#[tauri::command]
fn sim_trigger(app: AppHandle, trigger: SimTrigger, value: u8) -> Reply {
    apply(&app, |state, _| state.sim_trigger(trigger, value, Instant::now()))
}

#[tauri::command]
fn sim_stick(app: AppHandle, stick: SimStick, x: i16, y: i16) -> Reply {
    apply(&app, |state, _| state.sim_stick(stick, x, y, Instant::now()))
}

#[tauri::command]
fn sim_release_all(app: AppHandle) -> Reply {
    apply(&app, |state, _| state.sim_release_all(Instant::now()))
}

/// Destroys the window. Mapping keeps running; the next tray click recreates
/// the window from `tauri.conf.json`.
#[tauri::command]
fn close_window(window: tauri::WebviewWindow) {
    let _ = window.destroy();
}

/// Leaves for good: stops the input thread, releases held keys, exits.
#[tauri::command]
fn quit(app: AppHandle) {
    app.state::<App>().stop.store(true, Ordering::SeqCst);
    app.exit(0);
}

// ------------------------------------------------------------------ window

/// Shows the configuration window, creating it if the user closed it.
pub fn open_window(app: &AppHandle) {
    if let Some(window) = app.get_webview_window(MAIN_WINDOW) {
        let _ = window.unminimize();
        let _ = window.show();
        let _ = window.set_focus();
        return;
    }

    let Some(config) = app
        .config()
        .app
        .windows
        .iter()
        .find(|window| window.label == MAIN_WINDOW)
        .cloned()
    else {
        return;
    };

    match WebviewWindowBuilder::from_config(app, &config).and_then(|builder| builder.build()) {
        Ok(window) => {
            let _ = window.show();
            let _ = window.set_focus();
        }
        Err(error) => eprintln!("cool-gamepad: could not open the window: {error}"),
    }
}

// -------------------------------------------------------------- diagnostics

pub fn help_text() -> String {
    format!(
        "cool-gamepad {} - gamepad to keyboard mapper\n\n\
         The app starts in the system tray. Closing its window keeps mapping\n\
         running; use the tray menu to reopen it or to quit.\n\n\
         --hidden      start without opening the window (used at login)\n\
         --selftest    print a diagnostics report and exit\n\
         --version     print the version and exit\n\
         --help        print this help and exit\n",
        env!("CARGO_PKG_VERSION")
    )
}

/// Headless report: what platform this is, which keys can be injected, and
/// whether a controller is visible. Writes nothing to disk.
pub fn selftest_report() -> String {
    let mut out = String::new();
    out.push_str(&format!("cool-gamepad {} :: self test\n", env!("CARGO_PKG_VERSION")));
    out.push_str(&format!("platform : {PLATFORM}\n"));
    out.push_str(&format!(
        "exe      : {}\n",
        std::env::current_exe()
            .map(|path| path.display().to_string())
            .unwrap_or_default()
    ));
    out.push_str(&format!(
        "keys     : {} injectable on this platform\n",
        keys::catalog().len()
    ));

    let loaded = config_store::load();
    out.push_str(&format!("config   : {}\n", loaded.path.display()));
    out.push_str(&format!("bindings : {}\n", loaded.config.bindings.len()));
    if let Some(error) = &loaded.error {
        out.push_str(&format!("config error: {error}\n"));
    }
    for warning in &loaded.warnings {
        out.push_str(&format!("warning  : {warning}\n"));
    }
    out.push('\n');
    out.push_str(&controller::selftest_report());
    out.push('\n');
    out.push_str(&cool_gamepad_core::selftest_report());
    out
}

// -------------------------------------------------------------------- main

pub fn run() {
    let loaded = config_store::load();
    let mut startup_error = loaded.error.clone();
    let mut warnings = loaded.warnings.clone();
    let mut config_path = loaded.path.display().to_string();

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

    let mut state = AppState::new(loaded.config, config_path, false, startup_error);
    for warning in warnings {
        state.note("CONFIG", warning);
    }
    let shared = state::SharedState::new(state);
    let stop = Arc::new(AtomicBool::new(false));

    let app = tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            // A second launch almost always means "show me the window".
            open_window(app);
        }))
        .plugin(tauri_plugin_autostart::init(
            tauri_plugin_autostart::MacosLauncher::LaunchAgent,
            Some(vec![autostart::HIDDEN_FLAG]),
        ))
        .manage(App {
            shared: Arc::clone(&shared),
            stop: Arc::clone(&stop),
        })
        .invoke_handler(tauri::generate_handler![
            snapshot,
            key_catalog,
            set_enabled,
            set_binding,
            remove_binding,
            clear_bindings,
            set_toggle_combo,
            start_capture,
            cancel_capture,
            finish_binding,
            finish_toggle,
            set_autostart,
            sim_connect,
            sim_disconnect,
            sim_button,
            sim_buttons,
            sim_trigger,
            sim_stick,
            sim_release_all,
            close_window,
            quit,
        ])
        .setup({
            let shared = Arc::clone(&shared);
            let stop = Arc::clone(&stop);
            move |app| {
                let handle = app.handle().clone();

                // A tray app should not hold a Dock tile or a place in the app
                // switcher. `Accessory` still allows windows, it only hides the
                // application itself from those surfaces.
                #[cfg(target_os = "macos")]
                let _ = handle.set_activation_policy(tauri::ActivationPolicy::Accessory);

                let autostart_on = autostart::is_enabled(&handle);
                shared.with(|state, _| state.set_autostart_state(autostart_on));
                tray::install(&handle, &shared)?;

                let thread_shared = Arc::clone(&shared);
                let thread_stop = Arc::clone(&stop);
                std::thread::Builder::new()
                    .name("gamepad-input".to_string())
                    .spawn(move || controller::run(thread_shared, thread_stop))
                    .expect("failed to spawn the controller thread");

                if !autostart::launched_hidden() {
                    open_window(&handle);
                }
                Ok(())
            }
        })
        .on_window_event(|window, event| match event {
            WindowEvent::CloseRequested { api, .. } => {
                // Destroy the webview instead of merely hiding the window: a
                // hidden window keeps the whole WebView2/WKWebView process
                // tree resident. The process stays because mapping does not
                // live in the window.
                api.prevent_close();
                let _ = window.destroy();
            }
            WindowEvent::Destroyed => {
                // While the capture wizard is open the engine is held in a
                // released state, waiting for the window to confirm a chord.
                // That window is gone now, so the capture has to end — other-
                // wise mapping would stay suspended with no way to resume it.
                if let Some(app) = window.try_state::<App>() {
                    app.shared().with(|state, _| {
                        state.cancel_capture();
                        // A virtual pad only makes sense while the page that
                        // drives it is open; leaving it connected would hide
                        // real hardware with nothing to click.
                        state.sim_disconnect();
                    });
                }
            }
            _ => {}
        })
        .build(tauri::generate_context!())
        .expect("error while building Cool Gamepad");

    app.run(|app, event| match event {
        // `code` is Some only for a programmatic exit (`app.exit`), which is
        // the tray's Quit item. Every other exit — closing the last window
        // included — must keep the mapper alive in the tray.
        RunEvent::ExitRequested { api, code, .. } if code.is_none() => {
            api.prevent_exit();
        }
        RunEvent::Exit => {
            app.state::<App>()
                .shared()
                .with(|state, injector| state.shutdown(injector));
        }
        _ => {}
    });
}
