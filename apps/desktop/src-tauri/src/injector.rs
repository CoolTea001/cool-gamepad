//! Keyboard and mouse injection.
//!
//! All three platforms go through `enigo`, which posts events through the
//! OS-native path (SendInput, CGEventPost, XTest). Two things still need
//! per-platform handling:
//!
//! * macOS requires the accessibility permission, which is granted to the app
//!   bundle rather than to the user, so the status is surfaced in the UI
//!   instead of failing silently.
//! * A key that does not exist on the platform (PrintScreen on a Mac) is
//!   rejected when the binding is created, so this module only ever sees keys
//!   it can actually send.

use cool_gamepad_core::keys::KeyCode;
use cool_gamepad_core::mapping::{MouseButton, Output};
use enigo::{
    Axis, Button, Coordinate, Direction, Enigo, Key, Keyboard, Mouse, Settings,
};
use std::sync::Mutex;

/// Wraps `Enigo` behind a mutex: the input thread injects at up to 250 Hz and
/// the UI thread may ask for a permission check at any time.
pub struct Injector {
    enigo: Mutex<Option<Enigo>>,
    /// Last failure, surfaced in the UI as the "injection blocked" banner.
    last_error: Mutex<Option<String>>,
}

impl Injector {
    pub fn new() -> Self {
        Self {
            enigo: Mutex::new(Self::connect(true)),
            last_error: Mutex::new(None),
        }
    }

    /// `prompt` opens the macOS accessibility dialog when the permission is
    /// missing. It is true on first launch and false for background checks, so
    /// a mapper that starts at login does not pop a dialog over the desktop.
    fn connect(prompt: bool) -> Option<Enigo> {
        let settings = Settings {
            open_prompt_to_get_permissions: prompt,
            // Keep repeats working: enigo otherwise holds a key down and our
            // own release would race with its internal bookkeeping.
            release_keys_when_dropped: true,
            ..Settings::default()
        };
        match Enigo::new(&settings) {
            Ok(enigo) => Some(enigo),
            Err(error) => {
                eprintln!("cool-gamepad: input injection unavailable: {error}");
                None
            }
        }
    }

    /// True when the OS lets this process synthesize input.
    pub fn available(&self) -> bool {
        self.enigo.lock().map(|guard| guard.is_some()).unwrap_or(false)
    }

    /// Re-checks the permission and returns the current availability. Called
    /// when the window is shown, because the user may have just granted it in
    /// System Settings.
    pub fn refresh(&self, prompt: bool) -> bool {
        let Ok(mut guard) = self.enigo.lock() else {
            return false;
        };
        if guard.is_none() {
            *guard = Self::connect(prompt);
        }
        guard.is_some()
    }

    pub fn last_error(&self) -> Option<String> {
        self.last_error.lock().ok().and_then(|guard| guard.clone())
    }

    /// Sends one batch. Returns false when the OS refused any event, which on
    /// Windows means UIPI: the foreground app runs elevated and we do not.
    pub fn inject(&self, outputs: &[Output]) -> bool {
        if outputs.is_empty() {
            return true;
        }
        let Ok(mut guard) = self.enigo.lock() else {
            return false;
        };
        let Some(enigo) = guard.as_mut() else {
            self.record_error("Input injection needs the accessibility permission.");
            return false;
        };

        for output in outputs {
            let result = match *output {
                Output::Key { key, down } => key_action(enigo, key, down),
                Output::MouseButton { button, down } => {
                    let button = match button {
                        MouseButton::Left => Button::Left,
                        MouseButton::Right => Button::Right,
                        MouseButton::Middle => Button::Middle,
                    };
                    let direction = if down {
                        Direction::Press
                    } else {
                        Direction::Release
                    };
                    enigo.button(button, direction)
                }
                Output::MouseMove { dx, dy } => {
                    enigo.move_mouse(dx, dy, Coordinate::Rel)
                }
                Output::Wheel { delta } => {
                    // The engine speaks Windows wheel units (120 per notch);
                    // enigo counts notches, and positive scrolls up.
                    let notches = delta / cool_gamepad_core::mapping::WHEEL_DELTA;
                    if notches == 0 {
                        Ok(())
                    } else {
                        enigo.scroll(notches, Axis::Vertical)
                    }
                }
            };

            if let Err(error) = result {
                self.record_error(&error.to_string());
                return false;
            }
        }

        self.clear_error();
        true
    }

    fn record_error(&self, message: &str) {
        if let Ok(mut guard) = self.last_error.lock() {
            *guard = Some(message.to_string());
        }
    }

    fn clear_error(&self) {
        if let Ok(mut guard) = self.last_error.lock() {
            guard.take();
        }
    }
}

impl Default for Injector {
    fn default() -> Self {
        Self::new()
    }
}

/// `KeyCode` -> enigo's `Key`. Only executable when both the host platform and
/// the key have a native code, which `Config` validation already guarantees.
fn key_action(enigo: &mut Enigo, key: KeyCode, down: bool) -> enigo::InputResult<()> {
    let direction = if down {
        Direction::Press
    } else {
        Direction::Release
    };
    match platform_key(key) {
        Some(native) => enigo.key(native, direction),
        None => Ok(()),
    }
}

#[cfg(target_os = "windows")]
fn platform_key(key: KeyCode) -> Option<Key> {
    Some(Key::Other(u32::from(key.windows_vk()?)))
}

#[cfg(target_os = "macos")]
fn platform_key(key: KeyCode) -> Option<Key> {
    Some(Key::Other(u32::from(key.macos_keycode()?)))
}

#[cfg(all(unix, not(target_os = "macos")))]
fn platform_key(key: KeyCode) -> Option<Key> {
    Some(Key::Other(key.x11_keysym()?))
}
