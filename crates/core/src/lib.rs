//! Platform-neutral pieces of cool-gamepad.
//!
//! The daemon owns OS input and the GUI talks to it over IPC. Everything in
//! this crate is deterministic and testable without a controller or a window.

pub mod capture;
pub mod input;
pub mod keys;
pub mod legacy;
pub mod mapping;
pub mod protocol;

pub use input::{FaceStyle, Pad};
pub use keys::KeyCode;
pub use mapping::{Binding, Config, Engine, MouseButton, Output, Source, Target, ToggleWatch};

/// Text report used by `cool-gamepad-daemon --selftest`.
pub fn selftest_report() -> String {
    let mut out = String::from("cool-gamepad :: core self test\n\n");
    out.push_str(&mapping::selftest_report());
    out.push_str(&capture::selftest_report());
    out.push_str(&legacy_selftest());
    out
}

fn legacy_selftest() -> String {
    let mut out = String::from("\n-- legacy config import --\n");
    let mut failures = 0;

    let legacy = "# cool-gamepad mappings (v1)\n\
                  enabled=1\n\
                  toggle=buttons:0030\n\
                  binding=buttons:1000;keys:20\n\
                  binding=buttons:0200;keys:11,4B\n\
                  binding=right_stick;mouse_move\n\
                  binding=lt;wheel_down\n\
                  binding=rt;wheel_up\n";
    let (config, warnings) = legacy::import_v1(legacy);
    let expected = config.enabled
        && config.toggle_combo == Some(input::BTN_START | input::BTN_BACK)
        && config.bindings.len() == 5
        && config.bindings.iter().any(|b| {
            b.source
                == Source::Buttons {
                    mask: input::BTN_A,
                }
                && b.target
                    == Target::Keys {
                        keys: vec![KeyCode::Space],
                    }
        })
        && config.bindings.iter().any(|b| {
            b.source
                == Source::Buttons {
                    mask: input::BTN_RIGHT_SHOULDER,
                }
                && b.target
                    == Target::Keys {
                        keys: vec![KeyCode::ControlLeft, KeyCode::KeyK],
                    }
        });
    if expected && warnings.is_empty() {
        out.push_str("PASS  v1 config imports to canonical key codes\n");
    } else {
        failures += 1;
        out.push_str(&format!(
            "FAIL  v1 config import (warnings={warnings:?})\n"
        ));
    }

    out.push_str(&format!("1 legacy checks, {failures} failure(s)\n"));
    out
}
