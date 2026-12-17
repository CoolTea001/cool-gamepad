//! OS-specific pieces: input injection, autostart and small timing helpers.
//!
//! The daemon core is platform-neutral. Windows is fully implemented; the
//! other platforms currently have no injection backend yet, which the GUI
//! surfaces through the daemon's `error` field.

#[cfg(windows)]
mod windows;
#[cfg(not(windows))]
mod unsupported;

#[cfg(windows)]
pub use windows::*;
#[cfg(not(windows))]
pub use unsupported::*;

#[cfg(target_os = "windows")]
pub const NAME: &str = "windows";
#[cfg(target_os = "macos")]
pub const NAME: &str = "macos";
#[cfg(all(unix, not(target_os = "macos")))]
pub const NAME: &str = "linux";
