//! cool-gamepad on Rune: the native-UI rewrite.
//!
//! The platform-neutral mapping engine stays in `cool-gamepad-core`. This
//! crate owns the desktop shell (window, tray, login item, single instance)
//! and the views. `state`, `controller`, `injector` and `config_store` are
//! ported almost verbatim from the Tauri build.

pub mod autostart;
pub mod config_store;
pub mod controller;
pub mod icons;
pub mod injector;
pub mod shell;
pub mod state;
pub mod ui;

pub const PLATFORM: &str = platform_name();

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
