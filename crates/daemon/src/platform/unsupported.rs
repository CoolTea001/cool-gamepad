//! Placeholder backend for platforms whose injection layer is not written yet.

use cool_gamepad_core::keys::KeyCode;
use cool_gamepad_core::mapping::Output;
use std::io;

pub fn inject(_outputs: &[Output]) -> bool {
    false
}

pub fn injection_available() -> bool {
    false
}

pub fn is_key_supported(_key: KeyCode) -> bool {
    false
}

pub fn set_autostart(_enabled: bool) -> io::Result<()> {
    Err(io::Error::new(
        io::ErrorKind::Unsupported,
        "autostart is not implemented on this platform yet",
    ))
}

pub fn is_autostart_enabled() -> bool {
    false
}

pub fn begin_high_res_timer() {}

pub fn end_high_res_timer() {}
