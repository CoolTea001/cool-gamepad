//! Login-item integration.
//!
//! The Tauri build used `tauri-plugin-autostart`. The Rune build uses Rune's
//! own `login_item` API. Windows and Linux accept the extra `--hidden`
//! argument, so a login launch goes straight to the tray. macOS'
//! `SMAppService` accepts no launch arguments; a bundled LaunchAgent plist is
//! required for the same no-window behaviour there.

pub const HIDDEN_FLAG: &str = "--hidden";
pub const APP_ID: &str = "com.coolgamepad.app";

pub fn launched_hidden() -> bool {
    std::env::args().any(|arg| arg == HIDDEN_FLAG)
}

fn options() -> rune::LoginItemOptions {
    let mut options = rune::LoginItemOptions::new()
        .app_id(APP_ID)
        .display_name("Cool Gamepad");
    // `LoginItemOptions::arg` is documented as ignored on macOS.
    options = options.arg(HIDDEN_FLAG);
    options
}

pub fn is_enabled() -> bool {
    rune::login_item::status_with(&options()).is_enabled()
}

pub fn set(enabled: bool) -> Result<(), String> {
    let options = options();
    let result = if enabled {
        rune::login_item::enable_with(&options)
    } else {
        rune::login_item::disable_with(&options)
    };
    result.map(|_| ()).map_err(|error| error.to_string())
}
