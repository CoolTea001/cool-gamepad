//! cool-gamepad on Rune — native UI entry point.
//!
//! The Tauri implementation loaded `lib.rs` in the binary and kept most of the
//! desktop glue inside it. This entry point is intentionally small: command-
//! line diagnostics run before the event loop (like the Tauri app did), then
//! the Rune host takes over with the ported shared state and controller thread.

use std::sync::atomic::AtomicBool;
use std::sync::Arc;

use cool_gamepad_rune::state::{AppState, SharedState};
use cool_gamepad_rune::ui::Cool;
use cool_gamepad_rune::{autostart, config_store, controller, ui, PLATFORM};
use rune::{App, AppSpec};

fn help_text() -> String {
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

fn selftest_report() -> String {
    let mut out = String::new();
    out.push_str(&format!(
        "cool-gamepad {} :: self test\n",
        env!("CARGO_PKG_VERSION")
    ));
    out.push_str(&format!("platform : {PLATFORM}\n"));
    out.push_str(&format!(
        "exe      : {}\n",
        std::env::current_exe()
            .map(|path| path.display().to_string())
            .unwrap_or_default()
    ));
    out.push_str(&format!(
        "keys     : {} injectable on this platform\n",
        cool_gamepad_core::keys::catalog().len()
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

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let has = |name: &str| args.iter().any(|arg| arg == name);

    if has("--help") || has("-h") {
        println!("{}", help_text());
        return;
    }
    if has("--version") {
        println!("cool-gamepad {}", env!("CARGO_PKG_VERSION"));
        return;
    }
    if has("--selftest") {
        print!("{}", selftest_report());
        return;
    }

    let headless = rune::is_headless();
    if !headless && !rune::single_instance("com.coolgamepad.app") {
        return;
    }
    rune::set_app_id("com.coolgamepad.app");

    // Read and, if necessary, migrate the same mappings.json the Tauri build
    // uses. Both apps share the config location on purpose.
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

    let autostart_on = if headless {
        false
    } else {
        autostart::is_enabled()
    };
    let mut state = AppState::new(loaded.config, config_path, autostart_on, startup_error);
    for warning in warnings {
        state.note("CONFIG", warning);
    }
    let shared = SharedState::new(state);

    if !headless {
        let thread_shared = shared.clone();
        let stop = Arc::new(AtomicBool::new(false));
        std::thread::Builder::new()
            .name("gamepad-input".to_string())
            .spawn(move || controller::run(thread_shared, stop))
            .expect("failed to spawn the controller thread");
    }

    let spec = AppSpec::<Cool> {
        scenes: ui::SCENES,
        min_size: Some((900.0, 560.0)),
        setup: Some(ui::setup),
        poll: Some(ui::poll),
        ..AppSpec::without_init("Cool Gamepad", (1060.0, 640.0), ui::view)
    };

    let init_shared = shared.clone();
    let app = App::new(spec)
        .keep_running()
        .release_gpu_when_closed()
        .on_close(ui::on_close)
        .on_quit(ui::on_quit)
        .modifier_keys()
        .on_key_capture(ui::on_key_capture)
        .on_key_up_capture(ui::on_key_up_capture);

    let init_handle = app.handle();
    let app = app.init(move || {
        let mut state = Cool::new(init_shared.clone());
        state.app_handle = Some(init_handle.clone());
        state
    });

    let app = if autostart::launched_hidden() {
        app.windowless()
    } else {
        app
    };
    app.run();
}
