//! Autostart entry for log-in launch.
//!
//! The plugin writes the platform-native entry (HKCU Run, LaunchAgent,
//! `~/.config/autostart/*.desktop`) and the app starts with `--hidden`, so
//! starting at log-in does not flash a window over the desktop.

use tauri::AppHandle;
use tauri_plugin_autostart::ManagerExt;

/// Passed on the autostart command line so no window is opened at log-in.
pub const HIDDEN_FLAG: &str = "--hidden";

/// True when the app was launched by the autostart entry.
pub fn launched_hidden() -> bool {
    std::env::args().any(|arg| arg == HIDDEN_FLAG)
}

pub fn is_enabled(app: &AppHandle) -> bool {
    app.autolaunch().is_enabled().unwrap_or(false)
}

pub fn set(app: &AppHandle, enabled: bool) -> Result<(), String> {
    let manager = app.autolaunch();
    if enabled {
        manager.enable().map_err(|error| error.to_string())
    } else {
        manager.disable().map_err(|error| error.to_string())
    }
}
